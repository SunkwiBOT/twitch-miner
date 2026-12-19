"""Constants of the Twitch Miner integration."""

from __future__ import annotations

from datetime import timedelta
from typing import Final

DOMAIN: Final = "twitch_miner"

CONF_HIDDEN_ACCOUNTS: Final = "hidden_accounts"
CONF_CHANNEL_POINTS: Final = "channel_points"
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
