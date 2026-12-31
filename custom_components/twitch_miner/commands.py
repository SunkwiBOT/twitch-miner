"""The commands Home Assistant sends to an account."""

from __future__ import annotations

from datetime import datetime
from typing import Any

from homeassistant.exceptions import HomeAssistantError, ServiceValidationError
from homeassistant.util import dt as dt_util

from .api import (
    VAULT_LOCKED,
    TwitchMinerApiError,
    TwitchMinerAuthError,
    TwitchMinerError,
    TwitchMinerPermissionError,
)
from .const import DOMAIN
from .coordinator import TwitchMinerCoordinator
from .models import claimable_drops, drops_to_ask_for

ACCOUNTS_WRITE = "accounts:write"
DROPS_WRITE = "drops:write"


async def _send(
    coordinator: TwitchMinerCoordinator, command: dict[str, Any], permission: str
) -> None:
    try:
        await coordinator.client.command(command)
    except TwitchMinerPermissionError as err:
        raise HomeAssistantError(
            translation_domain=DOMAIN,
            translation_key="missing_permission",
            translation_placeholders={"permission": permission},
        ) from err
    except TwitchMinerAuthError as err:
        raise HomeAssistantError(translation_domain=DOMAIN, translation_key="invalid_auth") from err
    except TwitchMinerError as err:
        if isinstance(err, TwitchMinerApiError) and err.code == VAULT_LOCKED:
            raise HomeAssistantError(
                translation_domain=DOMAIN, translation_key="vault_locked"
            ) from err

        raise HomeAssistantError(
            translation_domain=DOMAIN,
            translation_key="command_failed",
            translation_placeholders={"error": str(err)},
        ) from err


async def async_pause(
    coordinator: TwitchMinerCoordinator, account_id: str, until: datetime | None
) -> None:
    """Pause until resumed (the dashboard's switch), or until a time."""
    if until is None:
        await _set_enabled(coordinator, account_id, enabled=False)
        return

    await _send(
        coordinator,
        {
            "command": "PAUSE_ACCOUNT",
            "account_id": account_id,
            "until": dt_util.as_utc(until).isoformat().replace("+00:00", "Z"),
        },
        ACCOUNTS_WRITE,
    )


async def async_resume(coordinator: TwitchMinerCoordinator, account_id: str) -> None:
    """Lift whichever pause holds the account, as the dashboard's resume does."""
    settings = coordinator.data.accounts[account_id]["settings"]

    if not settings.get("enabled", True):
        await _set_enabled(coordinator, account_id, enabled=True)

    if settings.get("paused_until"):
        await _send(
            coordinator, {"command": "PAUSE_ACCOUNT", "account_id": account_id}, ACCOUNTS_WRITE
        )


async def _set_enabled(
    coordinator: TwitchMinerCoordinator, account_id: str, *, enabled: bool
) -> None:
    await _send(
        coordinator,
        {"command": "SET_ACCOUNT_MINING_ENABLED", "account_id": account_id, "enabled": enabled},
        ACCOUNTS_WRITE,
    )


async def async_refresh(coordinator: TwitchMinerCoordinator, account_id: str) -> None:
    """Read the account's state from Twitch again."""
    await _send(
        coordinator, {"command": "REFRESH_ACCOUNT", "account_id": account_id}, ACCOUNTS_WRITE
    )


async def async_claim(
    coordinator: TwitchMinerCoordinator, account_id: str, drop_id: str | None
) -> None:
    """Claim one waiting Drop, or every one when no Drop is named."""
    account = coordinator.data.accounts[account_id]
    waiting = (
        claimable_drops(coordinator.data, account)
        if drop_id is None
        else drops_to_ask_for(coordinator.data, account, drop_id)
    )

    if not waiting:
        raise ServiceValidationError(
            translation_domain=DOMAIN,
            translation_key="nothing_to_claim",
            translation_placeholders={"account": account["login"]},
        )

    for drop in waiting:
        await _send(
            coordinator,
            {
                "command": "CLAIM_DROP",
                "account_id": account_id,
                "drop_instance_id": drop["instance_id"],
            },
            DROPS_WRITE,
        )
