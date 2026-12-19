"""Keeps the miner's state, live from its event stream."""

from __future__ import annotations

import asyncio
import logging
from typing import Any

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant, callback
from homeassistant.exceptions import ConfigEntryAuthFailed
from homeassistant.helpers import device_registry as dr, issue_registry as ir
from homeassistant.helpers.dispatcher import async_dispatcher_send
from homeassistant.helpers.update_coordinator import DataUpdateCoordinator, UpdateFailed

from .api import (
    SNAPSHOT_EVENT,
    TwitchMinerApiDisabledError,
    TwitchMinerAuthError,
    TwitchMinerClient,
    TwitchMinerError,
    TwitchMinerPermissionError,
)
from .const import (
    CONF_HIDDEN_ACCOUNTS,
    DOMAIN,
    EVENT_TYPE,
    LOCAL_API_DISABLED,
    MINER_MANUFACTURER,
    MINER_MODEL,
    RECONCILE_INTERVAL,
    STREAM_BACKOFF_MAX,
    STREAM_BACKOFF_MIN,
    account_event_signal,
)
from .models import MinerData, MinerEvent, event_type

_LOGGER = logging.getLogger(__name__)

type TwitchMinerConfigEntry = ConfigEntry[TwitchMinerCoordinator]


def miner_identifier(entry: ConfigEntry) -> tuple[str, str]:
    return (DOMAIN, entry.entry_id)


def account_identifier(entry: ConfigEntry, account_id: str) -> tuple[str, str]:
    return (DOMAIN, f"{entry.entry_id}_{account_id}")


class TwitchMinerCoordinator(DataUpdateCoordinator[MinerData]):
    """The snapshot and catalogue of one miner."""

    config_entry: TwitchMinerConfigEntry

    def __init__(
        self, hass: HomeAssistant, entry: TwitchMinerConfigEntry, client: TwitchMinerClient
    ) -> None:
        super().__init__(
            hass,
            _LOGGER,
            config_entry=entry,
            name=DOMAIN,
            update_interval=RECONCILE_INTERVAL,
        )
        self.client = client
        self.can_write = False
        self.miner_device_id = ""
        self._device_version: str | None = None
        self._catalog_readable = True
        self._catalog_version: str | None = None
        self._campaigns: dict[str, Any] = {}

    @property
    def hidden_accounts(self) -> set[str]:
        return set(self.config_entry.options.get(CONF_HIDDEN_ACCOUNTS, []))

    @property
    def _api_disabled_issue_id(self) -> str:
        return f"{LOCAL_API_DISABLED}_{self.config_entry.entry_id}"

    # ! A repair names the switch to turn back on; it clears itself once the miner answers.
    def _api_disabled(self) -> UpdateFailed:
        ir.async_create_issue(
            self.hass,
            DOMAIN,
            self._api_disabled_issue_id,
            is_fixable=False,
            severity=ir.IssueSeverity.ERROR,
            translation_key=LOCAL_API_DISABLED,
        )

        return UpdateFailed(translation_domain=DOMAIN, translation_key=LOCAL_API_DISABLED)

    async def _async_setup(self) -> None:
        try:
            self.can_write = await self.client.can_write()
        except TwitchMinerAuthError as err:
            raise ConfigEntryAuthFailed from err
        except TwitchMinerApiDisabledError as err:
            raise self._api_disabled() from err
        except TwitchMinerError as err:
            raise UpdateFailed(f"Could not reach the miner: {err}") from err

    async def _async_update_data(self) -> MinerData:
        try:
            data = await self._data_from(await self.client.snapshot())
        except TwitchMinerAuthError as err:
            raise ConfigEntryAuthFailed from err
        except TwitchMinerApiDisabledError as err:
            raise self._api_disabled() from err
        except TwitchMinerError as err:
            raise UpdateFailed(f"Could not read the miner: {err}") from err

        ir.async_delete_issue(self.hass, DOMAIN, self._api_disabled_issue_id)

        return data

    async def _data_from(self, snapshot: dict[str, Any]) -> MinerData:
        version = (snapshot.get("catalog") or {}).get("updated_at")

        if self._catalog_readable and version != self._catalog_version:
            try:
                self._campaigns = {
                    campaign["id"]: campaign for campaign in await self.client.catalog()
                }
                self._catalog_version = version
            except TwitchMinerPermissionError:
                _LOGGER.info(
                    "The token cannot read the Drops catalogue (drops:read): "
                    "Drop campaigns are shown by id"
                )
                self._catalog_readable = False

        self._sync_miner_device(snapshot)

        return MinerData(snapshot=snapshot, campaigns=self._campaigns)

    @callback
    def _sync_miner_device(self, snapshot: dict[str, Any]) -> None:
        version = snapshot.get("version")

        if self.miner_device_id and version == self._device_version:
            return

        device = dr.async_get(self.hass).async_get_or_create(
            config_entry_id=self.config_entry.entry_id,
            identifiers={miner_identifier(self.config_entry)},
            manufacturer=MINER_MANUFACTURER,
            model=MINER_MODEL,
            name=self.config_entry.title,
            sw_version=version,
            configuration_url=self.client.url,
        )
        self.miner_device_id = device.id
        self._device_version = version

    async def async_stream(self) -> None:
        """Follow the live event stream for as long as the entry is loaded."""
        backoff = STREAM_BACKOFF_MIN

        while True:
            received = False

            try:
                async for message in self.client.events():
                    received = True
                    backoff = STREAM_BACKOFF_MIN

                    if message.event == SNAPSHOT_EVENT:
                        snapshot = (message.data or {}).get("snapshot")

                        if snapshot is not None:
                            self.async_set_updated_data(await self._data_from(snapshot))
                    elif isinstance(message.data, dict):
                        self._fire(message.data)

                # ! A clean end (the server closed the stream on purpose: an
                # idle limit, a graceful restart) is not a failure: reconnect
                # with no error shown, instead of flapping every entity to
                # unavailable. At once after a stream that carried messages;
                # after a growing delay when it closed before any, so a proxy
                # that answers and hangs up is not hammered.
                _LOGGER.debug("Event stream ended cleanly, reconnecting")

                if not received:
                    await asyncio.sleep(backoff)
                    backoff = min(backoff * 2, STREAM_BACKOFF_MAX)
            except TwitchMinerAuthError:
                self.config_entry.async_start_reauth(self.hass)
                return
            except TwitchMinerError as err:
                _LOGGER.debug("Event stream lost (%s), reconnecting in %s s", err, backoff)
                self.async_set_update_error(err)
                await asyncio.sleep(backoff)
                backoff = min(backoff * 2, STREAM_BACKOFF_MAX)

    @callback
    def _fire(self, event: MinerEvent) -> None:
        kind = event_type(event)
        account_id = event.get("account_id", "")

        if kind is None or account_id in self.hidden_accounts:
            return

        device = dr.async_get(self.hass).async_get_device_by_identifier(
            account_identifier(self.config_entry, account_id), self.config_entry.entry_id
        )

        data = {
            **(event.get("context") or {}),
            "type": kind,
            "device_id": device.id if device else None,
            "account_id": account_id,
            "account_login": event.get("account_login"),
            "title": event.get("title"),
            "detail": event.get("detail"),
            "at": event.get("at"),
        }

        self.hass.bus.async_fire(EVENT_TYPE, data)
        async_dispatcher_send(
            self.hass,
            account_event_signal(self.config_entry.entry_id, account_id),
            kind,
            {
                key: value
                for key, value in data.items()
                if key not in ("type", "device_id", "account_id", "account_login")
            },
        )
