"""Each account's refresh button."""

from __future__ import annotations

from homeassistant.components.button import ButtonEntity
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .commands import async_refresh
from .coordinator import TwitchMinerConfigEntry
from .entity import TwitchMinerAccountEntity, async_track_accounts

PARALLEL_UPDATES = 1


async def async_setup_entry(
    hass: HomeAssistant,
    entry: TwitchMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up the buttons when the token may send commands."""
    coordinator = entry.runtime_data

    if not coordinator.can_write:
        return

    async_track_accounts(
        coordinator,
        async_add_entities,
        lambda account_id: [RefreshButton(coordinator, account_id, "refresh")],
    )


class RefreshButton(TwitchMinerAccountEntity, ButtonEntity):
    """Read the account's state from Twitch again."""

    _attr_translation_key = "refresh"

    async def async_press(self) -> None:
        await async_refresh(self.coordinator, self.account_id)
