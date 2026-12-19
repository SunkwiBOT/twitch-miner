"""Base entities: the miner's own, and one account's."""

from __future__ import annotations

from collections.abc import Callable, Iterable

from homeassistant.core import callback
from homeassistant.helpers.device_registry import DeviceInfo
from homeassistant.helpers.entity import Entity
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback
from homeassistant.helpers.update_coordinator import CoordinatorEntity

from .const import ACCOUNT_MANUFACTURER, ACCOUNT_MODEL
from .coordinator import TwitchMinerCoordinator, account_identifier, miner_identifier
from .models import Account


@callback
def async_track_accounts(
    coordinator: TwitchMinerCoordinator,
    async_add_entities: AddConfigEntryEntitiesCallback,
    build: Callable[[str], Iterable[Entity]],
) -> None:
    """Add an account's entities once, for every shown account, including ones added later."""
    known: set[str] = set()

    @callback
    def add_new() -> None:
        hidden = coordinator.hidden_accounts
        new = [
            account_id
            for account_id in coordinator.data.accounts
            if account_id not in known and account_id not in hidden
        ]

        known.update(new)
        entities = [entity for account_id in new for entity in build(account_id)]

        if entities:
            async_add_entities(entities)

    add_new()
    coordinator.config_entry.async_on_unload(coordinator.async_add_listener(add_new))


class TwitchMinerEntity(CoordinatorEntity[TwitchMinerCoordinator]):
    """An entity of the miner itself."""

    _attr_has_entity_name = True

    def __init__(self, coordinator: TwitchMinerCoordinator, key: str) -> None:
        super().__init__(coordinator)
        entry = coordinator.config_entry
        self._attr_unique_id = f"{entry.entry_id}_{key}"
        self._attr_device_info = DeviceInfo(identifiers={miner_identifier(entry)})


class TwitchMinerAccountEntity(CoordinatorEntity[TwitchMinerCoordinator]):
    """An entity of one Twitch account the miner runs."""

    _attr_has_entity_name = True

    def __init__(self, coordinator: TwitchMinerCoordinator, account_id: str, key: str) -> None:
        super().__init__(coordinator)
        entry = coordinator.config_entry
        account = coordinator.data.accounts[account_id]
        self.account_id = account_id
        self._attr_unique_id = f"{entry.entry_id}_{account_id}_{key}"
        self._attr_device_info = DeviceInfo(
            identifiers={account_identifier(entry, account_id)},
            manufacturer=ACCOUNT_MANUFACTURER,
            model=ACCOUNT_MODEL,
            name=account.get("display_name") or account["login"],
            via_device_id=coordinator.miner_device_id,
            configuration_url=f"https://www.twitch.tv/{account['login']}",
        )

    @property
    def account(self) -> Account:
        return self.coordinator.data.accounts[self.account_id]

    @property
    def available(self) -> bool:
        return super().available and self.account_id in self.coordinator.data.accounts
