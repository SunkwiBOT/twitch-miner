"""Each account's journal events, as an `event` entity."""

from __future__ import annotations

from typing import Any

from homeassistant.components.event import EventEntity
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers.dispatcher import async_dispatcher_connect
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .const import account_event_signal
from .coordinator import TwitchMinerConfigEntry, TwitchMinerCoordinator
from .entity import TwitchMinerAccountEntity, async_track_accounts
from .models import EVENT_TYPES

PARALLEL_UPDATES = 0


async def async_setup_entry(
    hass: HomeAssistant,
    entry: TwitchMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up one events entity per account."""
    coordinator = entry.runtime_data

    async_track_accounts(
        coordinator,
        async_add_entities,
        lambda account_id: [AccountEventEntity(coordinator, account_id)],
    )


class AccountEventEntity(TwitchMinerAccountEntity, EventEntity):
    """The account's journal entries, one state change per entry."""

    _attr_translation_key = "events"

    def __init__(self, coordinator: TwitchMinerCoordinator, account_id: str) -> None:
        super().__init__(coordinator, account_id, "events")
        self._attr_event_types = list(EVENT_TYPES)

    async def async_added_to_hass(self) -> None:
        await super().async_added_to_hass()
        self.async_on_remove(
            async_dispatcher_connect(
                self.hass,
                account_event_signal(self.coordinator.config_entry.entry_id, self.account_id),
                self._handle_journal_event,
            )
        )

    @callback
    def _handle_journal_event(self, event_type: str, attributes: dict[str, Any]) -> None:
        self._trigger_event(event_type, attributes)
        self.async_write_ha_state()
