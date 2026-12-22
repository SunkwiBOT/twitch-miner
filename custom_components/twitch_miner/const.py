"""Constants of the Twitch Miner integration."""

from __future__ import annotations

from collections.abc import Mapping
from datetime import timedelta
from typing import Any, Final

from homeassistant.config_entries import SOURCE_HASSIO
from homeassistant.const import CONF_API_TOKEN

DOMAIN: Final = "twitch_miner"

CONF_HIDDEN_ACCOUNTS: Final = "hidden_accounts"
CONF_CHANNEL_POINTS: Final = "channel_points"
# ! The token the app's discovery gave this entry: the entry follows a new one only while it still
# uses that token, never once the user typed another through reconfigure or reauthentication.
CONF_DISCOVERY_TOKEN: Final = "discovery_token"
DEFAULT_CHANNEL_POINTS: Final = 5
MAX_CHANNEL_POINTS: Final = 25

EVENT_TYPE: Final = f"{DOMAIN}_event"

READ_ONLY_TOKEN_ISSUE: Final = "read_only_token"
LOCAL_API_DISABLED: Final = "local_api_disabled"
# ! The account whose Twitch session the miner could not renew: distinct
# from the integration's own token (`ConfigEntryAuthFailed`/reauth), this is
# surfaced as a per-account repair instead (`issues.login_required`).
LOGIN_REQUIRED_STATUS: Final = "LOGIN_REQUIRED"


def login_required_issue_id(entry_id: str, account_id: str) -> str:
    return f"login_required_{entry_id}_{account_id}"


def account_event_signal(entry_id: str, account_id: str) -> str:
    return f"{DOMAIN}_journal_{entry_id}_{account_id}"


# ! Live updates come over the event stream: this only catches what a dropped stream missed.
RECONCILE_INTERVAL: Final = timedelta(minutes=15)

STREAM_BACKOFF_MIN: Final = 1.0
STREAM_BACKOFF_MAX: Final = 300.0
# ! The miner sends a keep-alive comment every 15 seconds.
STREAM_READ_TIMEOUT: Final = 60.0

REPOSITORY_URL: Final = "https://github.com/SunkwiBOT/twitch-miner"

INSTALL_KIND_HOME_ASSISTANT: Final = "home-assistant"

MINER_MANUFACTURER: Final = "Sunkwi"
MINER_MODEL: Final = "Twitch Miner"
ACCOUNT_MANUFACTURER: Final = "Twitch"
ACCOUNT_MODEL: Final = "Twitch account"


def uses_discovery_token(data: Mapping[str, Any], source: str) -> bool:
    """Whether the entry still holds the token its discovery gave it."""
    if CONF_DISCOVERY_TOKEN in data:
        return bool(data[CONF_API_TOKEN] == data[CONF_DISCOVERY_TOKEN])

    # ! An entry from before the marker: the discovery's own entries followed it.
    return source == SOURCE_HASSIO
