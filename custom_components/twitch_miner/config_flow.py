"""Set up a Twitch Miner from its address and a local API token."""

from __future__ import annotations

from collections.abc import Mapping
import logging
from typing import Any

import probatio
from yarl import URL

from homeassistant.config_entries import (
    ConfigEntryState,
    ConfigFlow,
    ConfigFlowResult,
    OptionsFlowWithReload,
)
from homeassistant.const import CONF_API_TOKEN, CONF_HOST, CONF_PORT, CONF_TOKEN, CONF_URL
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.selector import (
    NumberSelector,
    NumberSelectorConfig,
    NumberSelectorMode,
    SelectOptionDict,
    SelectSelector,
    SelectSelectorConfig,
    TextSelector,
    TextSelectorConfig,
    TextSelectorType,
)
from homeassistant.helpers.service_info.hassio import HassioServiceInfo

from .api import (
    TwitchMinerApiDisabledError,
    TwitchMinerAuthError,
    TwitchMinerClient,
    TwitchMinerError,
    TwitchMinerHostNotAllowedError,
    TwitchMinerInvalidResponseError,
    TwitchMinerPermissionError,
)
from .const import (
    CONF_CHANNEL_POINTS,
    CONF_DISCOVERY_TOKEN,
    CONF_HIDDEN_ACCOUNTS,
    DEFAULT_CHANNEL_POINTS,
    DOMAIN,
    MAX_CHANNEL_POINTS,
    uses_discovery_token,
)
from .coordinator import TwitchMinerConfigEntry

_LOGGER = logging.getLogger(__name__)

CONF_ACCOUNTS = "accounts"

URL_SELECTOR = TextSelector(TextSelectorConfig(type=TextSelectorType.URL))
TOKEN_SELECTOR = TextSelector(TextSelectorConfig(type=TextSelectorType.PASSWORD))

# ! Only Twitch Miner's snapshot has badges; only Kick Miner's has a Kick sign-in.
TWITCH_ONLY_KEY = "badges"
KICK_ONLY_KEY = "kick_login"


class NotTwitchMinerError(Exception):
    """The address answers, but not as a Twitch Miner."""


class KickMinerError(NotTwitchMinerError):
    """The address is a Kick Miner."""


def _normalize(url: str) -> str:
    parsed = URL(url.strip())

    if parsed.scheme not in ("http", "https") or not parsed.host:
        raise ValueError(url)

    return str(parsed.with_query(None).with_fragment(None)).rstrip("/")


async def _validate(hass: HomeAssistant, url: str, token: str) -> dict[str, Any]:
    client = TwitchMinerClient(async_get_clientsession(hass), url, token)
    snapshot = await client.snapshot()

    if KICK_ONLY_KEY in snapshot:
        raise KickMinerError

    if TWITCH_ONLY_KEY not in snapshot:
        raise NotTwitchMinerError

    return snapshot


# ! Most specific first: a missing permission is also an API error, a Kick Miner a wrong miner.
FORM_ERRORS: tuple[tuple[type[Exception], str], ...] = (
    (TwitchMinerAuthError, "invalid_auth"),
    (TwitchMinerPermissionError, "missing_permission"),
    (TwitchMinerHostNotAllowedError, "host_not_allowed"),
    (TwitchMinerApiDisabledError, "local_api_disabled"),
    (KickMinerError, "kick_miner"),
    (NotTwitchMinerError, "not_twitch_miner"),
    (TwitchMinerInvalidResponseError, "not_twitch_miner"),
    (TwitchMinerError, "cannot_connect"),
)


async def _errors_for(
    hass: HomeAssistant, url: str, token: str
) -> tuple[dict[str, str], dict[str, Any] | None]:
    """Try the address and token: the form's errors, or the miner's snapshot."""
    try:
        return {}, await _validate(hass, url, token)
    except (TwitchMinerError, NotTwitchMinerError) as err:
        _LOGGER.debug("The miner check failed: %r", err)

        return {"base": next(key for kind, key in FORM_ERRORS if isinstance(err, kind))}, None


class TwitchMinerConfigFlow(ConfigFlow, domain=DOMAIN):
    """Add a Twitch Miner."""

    VERSION = 1

    _discovery_url: str
    _discovery_token: str

    async def async_step_user(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        errors: dict[str, str] = {}

        if user_input is not None:
            try:
                url = _normalize(user_input[CONF_URL])
            except ValueError:
                errors[CONF_URL] = "invalid_url"
            else:
                self._async_abort_entries_match({CONF_URL: url})
                token = user_input[CONF_API_TOKEN].strip()
                errors, snapshot = await _errors_for(self.hass, url, token)

                if snapshot is not None:
                    return self.async_create_entry(
                        title=f"Twitch Miner ({URL(url).host})",
                        data={CONF_URL: url, CONF_API_TOKEN: token},
                    )

        return self.async_show_form(
            step_id="user",
            data_schema=self.add_suggested_values_to_schema(
                probatio.Schema(
                    {
                        probatio.Required(CONF_URL): URL_SELECTOR,
                        probatio.Required(CONF_API_TOKEN): TOKEN_SELECTOR,
                    }
                ),
                user_input,
            ),
            errors=errors,
        )

    async def async_step_hassio(self, discovery_info: HassioServiceInfo) -> ConfigFlowResult:
        """Confirm an app's discovery message."""
        await self.async_set_unique_id(discovery_info.slug)

        config = discovery_info.config
        self._discovery_url = _normalize(f"http://{config[CONF_HOST]}:{config[CONF_PORT]}")
        self._discovery_token = config[CONF_TOKEN]

        # ! The app's own slug is a stable unique id: a later discovery
        # message (restart, update) updates this entry's address, and its
        # token while it still uses its discovery's, then reloads it instead
        # of asking for a hand-typed one. A token the user typed (through
        # `async_step_user`, reconfigure or reauthentication) is never replaced.
        entry = self.hass.config_entries.async_entry_for_domain_unique_id(
            DOMAIN, discovery_info.slug
        )
        follows = entry is not None and uses_discovery_token(entry.data, entry.source)
        self._abort_if_unique_id_configured(
            updates={
                CONF_URL: self._discovery_url,
                **(
                    {
                        CONF_API_TOKEN: self._discovery_token,
                        CONF_DISCOVERY_TOKEN: self._discovery_token,
                    }
                    if follows
                    else {}
                ),
            }
        )

        return await self.async_step_hassio_confirm()

    async def async_step_hassio_confirm(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        """Ask to add the discovered miner."""
        errors: dict[str, str] = {}

        if user_input is not None:
            errors, snapshot = await _errors_for(
                self.hass, self._discovery_url, self._discovery_token
            )

            if snapshot is not None:
                self._async_abort_entries_match({CONF_URL: self._discovery_url})

                return self.async_create_entry(
                    title=f"Twitch Miner ({URL(self._discovery_url).host})",
                    data={
                        CONF_URL: self._discovery_url,
                        CONF_API_TOKEN: self._discovery_token,
                        CONF_DISCOVERY_TOKEN: self._discovery_token,
                    },
                )

        return self.async_show_form(
            step_id="hassio_confirm",
            description_placeholders={CONF_URL: self._discovery_url},
            errors=errors,
        )

    async def async_step_reauth(self, entry_data: Mapping[str, Any]) -> ConfigFlowResult:
        return await self.async_step_reauth_confirm()

    async def async_step_reauth_confirm(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        entry = self._get_reauth_entry()
        errors: dict[str, str] = {}

        if user_input is not None:
            token = user_input[CONF_API_TOKEN].strip()
            errors, snapshot = await _errors_for(self.hass, entry.data[CONF_URL], token)

            if snapshot is not None:
                return self.async_update_reload_and_abort(
                    entry, data_updates={CONF_API_TOKEN: token}
                )

        return self.async_show_form(
            step_id="reauth_confirm",
            data_schema=probatio.Schema({probatio.Required(CONF_API_TOKEN): TOKEN_SELECTOR}),
            description_placeholders={CONF_URL: entry.data[CONF_URL]},
            errors=errors,
        )

    async def async_step_reconfigure(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        entry = self._get_reconfigure_entry()
        errors: dict[str, str] = {}

        if user_input is not None:
            try:
                url = _normalize(user_input[CONF_URL])
            except ValueError:
                errors[CONF_URL] = "invalid_url"
            else:
                token = user_input[CONF_API_TOKEN].strip()
                errors, snapshot = await _errors_for(self.hass, url, token)

                if snapshot is not None:
                    return self.async_update_reload_and_abort(
                        entry, data_updates={CONF_URL: url, CONF_API_TOKEN: token}
                    )

        return self.async_show_form(
            step_id="reconfigure",
            data_schema=self.add_suggested_values_to_schema(
                probatio.Schema(
                    {
                        probatio.Required(CONF_URL): URL_SELECTOR,
                        probatio.Required(CONF_API_TOKEN): TOKEN_SELECTOR,
                    }
                ),
                user_input or {CONF_URL: entry.data[CONF_URL]},
            ),
            errors=errors,
        )

    @staticmethod
    @callback
    def async_get_options_flow(config_entry: TwitchMinerConfigEntry) -> OptionsFlowWithReload:
        return TwitchMinerOptionsFlow()


class TwitchMinerOptionsFlow(OptionsFlowWithReload):
    """Pick the accounts to show and how many channels' points to follow."""

    async def async_step_init(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        entry: TwitchMinerConfigEntry = self.config_entry

        if entry.state is not ConfigEntryState.LOADED:
            return self.async_abort(reason="not_loaded")

        accounts = entry.runtime_data.data.accounts

        if user_input is not None:
            shown = set(user_input[CONF_ACCOUNTS])
            hidden = set(entry.options.get(CONF_HIDDEN_ACCOUNTS, []))

            # ! An account the miner does not show right now, locked by its password for example,
            # keeps its choice.
            return self.async_create_entry(
                data={
                    CONF_HIDDEN_ACCOUNTS: sorted((hidden | accounts.keys()) - shown),
                    CONF_CHANNEL_POINTS: int(user_input[CONF_CHANNEL_POINTS]),
                }
            )

        hidden = set(entry.options.get(CONF_HIDDEN_ACCOUNTS, []))
        schema = probatio.Schema(
            {
                probatio.Optional(
                    CONF_ACCOUNTS,
                    default=[account_id for account_id in accounts if account_id not in hidden],
                ): SelectSelector(
                    SelectSelectorConfig(
                        options=[
                            SelectOptionDict(
                                value=account_id,
                                label=account.get("display_name") or account["login"],
                            )
                            for account_id, account in accounts.items()
                        ],
                        multiple=True,
                    )
                ),
                probatio.Required(
                    CONF_CHANNEL_POINTS,
                    default=entry.options.get(CONF_CHANNEL_POINTS, DEFAULT_CHANNEL_POINTS),
                ): NumberSelector(
                    NumberSelectorConfig(
                        min=0, max=MAX_CHANNEL_POINTS, step=1, mode=NumberSelectorMode.BOX
                    )
                ),
            }
        )

        return self.async_show_form(step_id="init", data_schema=schema)
