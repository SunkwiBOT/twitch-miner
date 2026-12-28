"""Diagnostics: the entry and the miner's snapshot, without secrets or identities."""

from __future__ import annotations

from typing import Any

from homeassistant.components.diagnostics import REDACTED, async_redact_data
from homeassistant.const import CONF_API_TOKEN, CONF_URL
from homeassistant.core import HomeAssistant

from .const import CONF_DISCOVERY_TOKEN, CONF_HIDDEN_ACCOUNTS
from .coordinator import TwitchMinerConfigEntry

TO_REDACT = {
    CONF_API_TOKEN,
    CONF_DISCOVERY_TOKEN,
    CONF_URL,
    CONF_HIDDEN_ACCOUNTS,
    "account_id",
    "muted_accounts",
    "instance_id",
    "refused_claims",
    "login",
    "display_name",
    "avatar_url",
    "account_login",
    "account_name",
    "nickname",
    "account_nickname",
    "chosen_avatar",
    "account_chosen_avatar",
    "account_avatar",
    "proxy",
    "default_proxy",
    "account_proxy",
    "site_account",
    "webhook_url",
    "bot_token",
    "chat_id",
    "server",
    "topic",
    "token",
    "authorization",
    "chatter",
    "api_key",
    "steam_id",
    "steam_links",
    "steam_account",
    "persona_name",
}

# ! A journal line's sentences name the account, channels and chat text; its channel may be the
# account's own.
EVENT_TEXT = {"title", "detail", "channel", "channel_name", "avatar"}


async def async_get_config_entry_diagnostics(
    hass: HomeAssistant, entry: TwitchMinerConfigEntry
) -> dict[str, Any]:
    coordinator = entry.runtime_data
    snapshot = async_redact_data(coordinator.data.snapshot, TO_REDACT)
    snapshot["recent_events"] = [
        async_redact_data(event, EVENT_TEXT) for event in snapshot.get("recent_events", [])
    ]
    snapshot["accounts"] = [{**account, "id": REDACTED} for account in snapshot["accounts"]]

    return {
        "entry": async_redact_data(
            {"data": dict(entry.data), "options": dict(entry.options)}, TO_REDACT
        ),
        "can_write": coordinator.can_write,
        "campaigns_known": len(coordinator.data.campaigns),
        "snapshot": snapshot,
    }
