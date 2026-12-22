"""The Twitch Miner integration: a miner's accounts, live from its local API."""

from __future__ import annotations

from homeassistant.const import CONF_API_TOKEN, CONF_URL, Platform
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import (
    config_validation as cv,
    device_registry as dr,
    issue_registry as ir,
)
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.typing import ConfigType

from .api import TwitchMinerClient
from .const import (
    DOMAIN,
    LOCAL_API_DISABLED,
    LOGIN_REQUIRED_STATUS,
    READ_ONLY_TOKEN_ISSUE,
    login_required_issue_id,
    uses_discovery_token,
)
from .coordinator import (
    TwitchMinerConfigEntry,
    TwitchMinerCoordinator,
    account_identifier,
    miner_identifier,
)
from .services import async_setup_services
from .sidebar import async_setup_sidebar_icon

PLATFORMS = [
    Platform.BINARY_SENSOR,
    Platform.BUTTON,
    Platform.EVENT,
    Platform.SENSOR,
    Platform.SWITCH,
    Platform.UPDATE,
]

CONFIG_SCHEMA = cv.config_entry_only_config_schema(DOMAIN)


async def async_setup(hass: HomeAssistant, config: ConfigType) -> bool:
    """Register the actions and the sidebar icon."""
    async_setup_services(hass)
    await async_setup_sidebar_icon(hass)

    return True


async def async_setup_entry(hass: HomeAssistant, entry: TwitchMinerConfigEntry) -> bool:
    """Read the miner, then follow its event stream."""
    client = TwitchMinerClient(
        async_get_clientsession(hass), entry.data[CONF_URL], entry.data[CONF_API_TOKEN]
    )
    coordinator = TwitchMinerCoordinator(hass, entry, client)

    await coordinator.async_config_entry_first_refresh()
    entry.runtime_data = coordinator
    _remove_hidden_accounts(hass, entry)
    _sync_read_only_issue(hass, entry, coordinator)
    _sync_login_required_issues(hass, entry, coordinator)
    entry.async_on_unload(
        coordinator.async_add_listener(
            lambda: _sync_login_required_issues(hass, entry, coordinator)
        )
    )

    await hass.config_entries.async_forward_entry_setups(entry, PLATFORMS)
    entry.async_create_background_task(
        hass, coordinator.async_stream(), f"{DOMAIN} event stream {entry.title}"
    )

    return True


async def async_unload_entry(hass: HomeAssistant, entry: TwitchMinerConfigEntry) -> bool:
    """Stop following the miner."""
    return await hass.config_entries.async_unload_platforms(entry, PLATFORMS)


async def async_remove_entry(hass: HomeAssistant, entry: TwitchMinerConfigEntry) -> None:
    """Clear this entry's repairs."""
    # ! This pinned Home Assistant version's `async_create_issue` has no
    # `config_entry_id` to link an issue to its entry (added later, see
    # `contributors.home-assistant.io/blog/2026/10/28/issue-registry-refresh/`):
    # cleared by hand instead, so a removed entry's issues do not linger.
    registry = ir.async_get(hass)
    login_required_prefix = f"login_required_{entry.entry_id}_"
    own_issue_ids = {
        f"{READ_ONLY_TOKEN_ISSUE}_{entry.entry_id}",
        f"{LOCAL_API_DISABLED}_{entry.entry_id}",
    }

    for domain, issue_id in list(registry.issues):
        if domain == DOMAIN and (
            issue_id in own_issue_ids or issue_id.startswith(login_required_prefix)
        ):
            ir.async_delete_issue(hass, DOMAIN, issue_id)


def _sync_read_only_issue(
    hass: HomeAssistant, entry: TwitchMinerConfigEntry, coordinator: TwitchMinerCoordinator
) -> None:
    issue_id = f"{READ_ONLY_TOKEN_ISSUE}_{entry.entry_id}"

    # ! The discovery token is always read-only by design (the app mints
    # it with the read-only preset): only a token the user typed in by hand
    # warrants suggesting a wider one.
    if coordinator.can_write or uses_discovery_token(entry.data, entry.source):
        ir.async_delete_issue(hass, DOMAIN, issue_id)
        return

    ir.async_create_issue(
        hass,
        DOMAIN,
        issue_id,
        is_fixable=False,
        severity=ir.IssueSeverity.WARNING,
        translation_key=READ_ONLY_TOKEN_ISSUE,
        learn_more_url="https://github.com/SunkwiBOT/twitch-miner/blob/main/docs/HOME-ASSISTANT.md",
    )


@callback
def _sync_login_required_issues(
    hass: HomeAssistant, entry: TwitchMinerConfigEntry, coordinator: TwitchMinerCoordinator
) -> None:
    hidden = coordinator.hidden_accounts
    prefix = f"login_required_{entry.entry_id}_"
    current: set[str] = set()

    for account_id, account in coordinator.data.accounts.items():
        if account_id in hidden or account.get("status") != LOGIN_REQUIRED_STATUS:
            continue

        issue_id = login_required_issue_id(entry.entry_id, account_id)
        current.add(issue_id)
        ir.async_create_issue(
            hass,
            DOMAIN,
            issue_id,
            is_fixable=False,
            severity=ir.IssueSeverity.WARNING,
            translation_key="login_required",
            translation_placeholders={"account": account.get("display_name") or account["login"]},
        )

    registry = ir.async_get(hass)
    stale = [
        issue_id
        for (domain, issue_id) in registry.issues
        if domain == DOMAIN and issue_id.startswith(prefix) and issue_id not in current
    ]

    for issue_id in stale:
        ir.async_delete_issue(hass, DOMAIN, issue_id)


async def async_remove_config_entry_device(
    hass: HomeAssistant, entry: TwitchMinerConfigEntry, device: dr.DeviceEntry
) -> bool:
    """Let an account's device go once the miner no longer runs that account."""
    if miner_identifier(entry) in device.identifiers:
        return False

    return not any(
        account_identifier(entry, account_id) in device.identifiers
        for account_id in entry.runtime_data.data.accounts
    )


@callback
def _remove_hidden_accounts(hass: HomeAssistant, entry: TwitchMinerConfigEntry) -> None:
    registry = dr.async_get(hass)
    hidden = {
        account_identifier(entry, account_id) for account_id in entry.runtime_data.hidden_accounts
    }

    for device in dr.async_entries_for_config_entry(registry, entry.entry_id):
        if device.identifiers & hidden:
            registry.async_remove_device(device.id)
