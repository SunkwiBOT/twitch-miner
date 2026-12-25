"""Binary sensors of each account."""

from __future__ import annotations

from typing import Any

from homeassistant.components.binary_sensor import BinarySensorDeviceClass, BinarySensorEntity
from homeassistant.const import EntityCategory
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .coordinator import TwitchMinerConfigEntry
from .entity import TwitchMinerAccountEntity, async_track_accounts

PARALLEL_UPDATES = 0


async def async_setup_entry(
    hass: HomeAssistant,
    entry: TwitchMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up each account's problem sensor."""
    coordinator = entry.runtime_data

    async_track_accounts(
        coordinator,
        async_add_entities,
        lambda account_id: [ProblemSensor(coordinator, account_id, "problem")],
    )


class ProblemSensor(TwitchMinerAccountEntity, BinarySensorEntity):
    """On while the miner reports a problem for the account."""

    _attr_translation_key = "problem"
    _attr_device_class = BinarySensorDeviceClass.PROBLEM
    _attr_entity_category = EntityCategory.DIAGNOSTIC

    @property
    def is_on(self) -> bool:
        return bool(self.account.get("problem"))

    @property
    def extra_state_attributes(self) -> dict[str, Any]:
        problem = self.account.get("problem")

        failing = self.account.get("failing_read")

        return {
            "code": problem.lower() if problem else None,
            "reading": failing["read"].lower() if failing else None,
            "since": failing["since"] if failing else None,
            "last_try": failing["tried_at"] if failing else None,
            "next_try": failing["next_try_at"] if failing else None,
        }
