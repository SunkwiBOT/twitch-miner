"""Actions on the accounts a miner runs."""

from __future__ import annotations

from collections.abc import Callable, Coroutine
from datetime import timedelta
from typing import Any

import probatio

from homeassistant.config_entries import ConfigEntryState
from homeassistant.const import ATTR_DEVICE_ID
from homeassistant.core import HomeAssistant, ServiceCall, callback
from homeassistant.exceptions import ServiceValidationError
from homeassistant.helpers import config_validation as cv, device_registry as dr
from homeassistant.util import dt as dt_util

from .commands import async_claim, async_pause, async_refresh, async_resume
from .const import DOMAIN
from .coordinator import TwitchMinerConfigEntry, TwitchMinerCoordinator, account_identifier

ATTR_DURATION = "duration"
ATTR_DROP_ID = "drop_id"

SERVICE_PAUSE = "pause_account"
SERVICE_RESUME = "resume_account"
SERVICE_REFRESH = "refresh_account"
SERVICE_CLAIM = "claim_drop"

DEVICES_SCHEMA = {probatio.Required(ATTR_DEVICE_ID): probatio.All(cv.ensure_list, [cv.string])}

type AccountAction = Callable[[TwitchMinerCoordinator, str, ServiceCall], Coroutine[Any, Any, None]]


def _accounts(hass: HomeAssistant, call: ServiceCall) -> list[tuple[TwitchMinerCoordinator, str]]:
    """The miner and account id behind each device the action names."""
    devices = dr.async_get(hass)
    targets: list[tuple[TwitchMinerCoordinator, str]] = []

    for device_id in call.data[ATTR_DEVICE_ID]:
        device = devices.async_get(device_id)
        target = _account_of(hass, device) if isinstance(device, dr.DeviceEntry) else None

        if not target:
            raise ServiceValidationError(
                translation_domain=DOMAIN,
                translation_key="not_an_account",
                translation_placeholders={"device_id": device_id},
            )

        targets.append(target)

    return targets


def _account_of(
    hass: HomeAssistant, device: dr.DeviceEntry
) -> tuple[TwitchMinerCoordinator, str] | None:
    entry: TwitchMinerConfigEntry | None = hass.config_entries.async_get_entry(
        device.config_entry_id
    )

    if entry is None or entry.domain != DOMAIN or entry.state is not ConfigEntryState.LOADED:
        return None

    coordinator = entry.runtime_data

    for account_id in coordinator.data.accounts:
        if account_identifier(entry, account_id) in device.identifiers:
            return coordinator, account_id

    return None


async def _pause(coordinator: TwitchMinerCoordinator, account_id: str, call: ServiceCall) -> None:
    duration: timedelta | None = call.data.get(ATTR_DURATION)

    await async_pause(coordinator, account_id, dt_util.utcnow() + duration if duration else None)


async def _resume(coordinator: TwitchMinerCoordinator, account_id: str, _: ServiceCall) -> None:
    await async_resume(coordinator, account_id)


async def _refresh(coordinator: TwitchMinerCoordinator, account_id: str, _: ServiceCall) -> None:
    await async_refresh(coordinator, account_id)


async def _claim(coordinator: TwitchMinerCoordinator, account_id: str, call: ServiceCall) -> None:
    await async_claim(coordinator, account_id, call.data.get(ATTR_DROP_ID))


SERVICES: dict[str, tuple[probatio.Schema, AccountAction]] = {
    SERVICE_PAUSE: (
        probatio.Schema(
            {
                **DEVICES_SCHEMA,
                probatio.Optional(ATTR_DURATION): probatio.All(
                    cv.time_period, cv.positive_timedelta
                ),
            }
        ),
        _pause,
    ),
    SERVICE_RESUME: (probatio.Schema(DEVICES_SCHEMA), _resume),
    SERVICE_REFRESH: (probatio.Schema(DEVICES_SCHEMA), _refresh),
    SERVICE_CLAIM: (
        probatio.Schema({**DEVICES_SCHEMA, probatio.Optional(ATTR_DROP_ID): cv.string}),
        _claim,
    ),
}


@callback
def async_setup_services(hass: HomeAssistant) -> None:
    """Register the actions, once for every miner."""

    def handler(action: AccountAction) -> Callable[[ServiceCall], Coroutine[Any, Any, None]]:
        async def handle(call: ServiceCall) -> None:
            for coordinator, account_id in _accounts(hass, call):
                await action(coordinator, account_id, call)

        return handle

    for name, (schema, action) in SERVICES.items():
        hass.services.async_register(DOMAIN, name, handler(action), schema=schema)
