"""The miner's update entity: tells a new version, installed by its own means."""

from __future__ import annotations

from typing import Any

from homeassistant.components.update import UpdateEntity, UpdateEntityFeature
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .const import INSTALL_KIND_HOME_ASSISTANT, REPOSITORY_URL
from .coordinator import TwitchMinerConfigEntry
from .entity import TwitchMinerEntity

PARALLEL_UPDATES = 0

SUMMARY_MAX_LENGTH = 255


async def async_setup_entry(
    hass: HomeAssistant,
    entry: TwitchMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up the update entity, unless Home Assistant updates the miner as its app."""
    coordinator = entry.runtime_data

    # ! The Supervisor already shows and installs the app's updates.
    if coordinator.data.snapshot.get("install_kind") == INSTALL_KIND_HOME_ASSISTANT:
        return

    async_add_entities([MinerUpdate(coordinator, "update")])


class MinerUpdate(TwitchMinerEntity, UpdateEntity):
    """Installed and latest versions; the miner installs updates by itself, or by hand."""

    _attr_translation_key = "update"
    _attr_title = "Twitch Miner"
    _attr_supported_features = UpdateEntityFeature.RELEASE_NOTES

    @property
    def _available_update(self) -> dict[str, Any] | None:
        return self.coordinator.data.snapshot.get("update_available")

    @property
    def installed_version(self) -> str | None:
        return self.coordinator.data.snapshot.get("version")

    @property
    def latest_version(self) -> str | None:
        update = self._available_update

        return update["version"] if update else self.installed_version

    @property
    def release_url(self) -> str | None:
        return f"{REPOSITORY_URL}/releases/tag/v{self.latest_version}"

    @property
    def release_summary(self) -> str | None:
        update = self._available_update

        if not update or not update.get("notes"):
            return None

        return update["notes"][0]["notes"][:SUMMARY_MAX_LENGTH]

    async def async_release_notes(self) -> str | None:
        update = self._available_update

        if not update:
            return None

        return "\n\n".join(
            f"## {notes['version']}\n\n{notes['notes']}" for notes in update["notes"]
        )
