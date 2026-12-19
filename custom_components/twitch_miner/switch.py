"""Each account's mining switch: pause and resume."""

from __future__ import annotations

from typing import Any

from homeassistant.components.switch import SwitchEntity
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback
from homeassistant.util import dt as dt_util

from .commands import async_pause, async_resume
from .coordinator import TwitchMinerConfigEntry
from .entity import TwitchMinerAccountEntity, async_track_accounts
from .models import paused_by_user

PARALLEL_UPDATES = 1


async def async_setup_entry(
    hass: HomeAssistant,
    entry: TwitchMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up the switches when the token may send commands."""
    coordinator = entry.runtime_data

    if not coordinator.can_write:
        return

    async_track_accounts(
        coordinator,
        async_add_entities,
        lambda account_id: [MiningSwitch(coordinator, account_id, "mining")],
    )


class MiningSwitch(TwitchMinerAccountEntity, SwitchEntity):
    """On while the account is not paused from the dashboard or Home Assistant."""

    _attr_translation_key = "mining"

    @property
    def is_on(self) -> bool:
        return not paused_by_user(self.account, dt_util.utcnow())

    async def async_turn_on(self, **kwargs: Any) -> None:
        await async_resume(self.coordinator, self.account_id)

    async def async_turn_off(self, **kwargs: Any) -> None:
        await async_pause(self.coordinator, self.account_id, None)
