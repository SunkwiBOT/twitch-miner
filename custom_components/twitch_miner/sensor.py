"""Sensors of the miner and of each account."""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from typing import Any

from homeassistant.components.sensor import (
    SensorDeviceClass,
    SensorEntity,
    SensorEntityDescription,
    SensorStateClass,
)
from homeassistant.const import PERCENTAGE, EntityCategory
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback
from homeassistant.helpers.typing import StateType
from homeassistant.util import dt as dt_util

from .const import CONF_CHANNEL_POINTS, DEFAULT_CHANNEL_POINTS
from .coordinator import TwitchMinerConfigEntry, TwitchMinerCoordinator
from .entity import TwitchMinerAccountEntity, TwitchMinerEntity, async_track_accounts
from .models import (
    ACCOUNT_STATUSES,
    LIVE_TRANSPORTS,
    Account,
    MinerData,
    account_status,
    claimable_drops,
    current_drop,
    drop_percent,
    drops_claimed_on,
    drops_needing_link,
    live_transport,
    next_campaign,
    streaks,
    streaks_at_risk,
    streamer,
    top_channels,
    total_points,
    watched_channels,
)

PARALLEL_UPDATES = 0

CHANNEL_POINTS_KEY = "points_"

POINTS = "points"


@dataclass(frozen=True, kw_only=True)
class AccountSensorDescription(SensorEntityDescription):
    """An account sensor, read from the snapshot."""

    value_fn: Callable[[MinerData, Account], StateType]
    attributes_fn: Callable[[MinerData, Account], dict[str, Any]] | None = None


@dataclass(frozen=True, kw_only=True)
class MinerSensorDescription(SensorEntityDescription):
    """A sensor of the miner itself."""

    value_fn: Callable[[MinerData], StateType]
    attributes_fn: Callable[[MinerData], dict[str, Any]] | None = None


def _watched(_: MinerData, account: Account) -> StateType:
    channels = watched_channels(account)

    return channels[0]["display_name"] if channels else None


def _watched_attributes(_: MinerData, account: Account) -> dict[str, Any]:
    return {
        "channels": [
            {
                "login": slot["channel"]["login"],
                "name": slot["channel"]["display_name"],
                "category": (slot["channel"].get("category") or {}).get("name"),
                "viewers": slot["channel"].get("viewers"),
                "mining": slot["miner"].lower(),
                "badgeless_quest": slot.get("badgeless_quest", False),
            }
            for slot in account.get("slots", [])
        ]
    }


def _category(_: MinerData, account: Account) -> StateType:
    channels = watched_channels(account)

    return (channels[0].get("category") or {}).get("name") if channels else None


def _drop_campaign(_: MinerData, account: Account) -> StateType:
    drop = current_drop(account)

    return drop["campaign_name"] if drop else None


def _drop_campaign_attributes(_: MinerData, account: Account) -> dict[str, Any]:
    drop = current_drop(account)

    if drop is None:
        return {}

    return {
        "campaign_id": drop["campaign_id"],
        "category": drop["category"],
        "drop": drop["drop_name"],
        "image": drop.get("image_url"),
    }


def _drop_progress(_: MinerData, account: Account) -> StateType:
    drop = current_drop(account)

    return drop_percent(drop) if drop else None


def _drop_progress_attributes(_: MinerData, account: Account) -> dict[str, Any]:
    drop = current_drop(account)

    if drop is None:
        return {}

    return {
        "drop": drop["drop_name"],
        "current_minutes": drop["current_minutes"],
        "required_minutes": drop["required_minutes"],
    }


def _next_drop(data: MinerData, account: Account) -> StateType:
    item = next_campaign(account)

    if item is None:
        return None

    campaign = data.campaign(account, item["campaign_id"])

    return campaign["name"] if campaign else item["campaign_id"]


def _next_drop_attributes(data: MinerData, account: Account) -> dict[str, Any]:
    item = next_campaign(account)

    if item is None:
        return {}

    campaign = data.campaign(account, item["campaign_id"]) or {}

    return {
        "campaign_id": item["campaign_id"],
        "category": (campaign.get("category") or {}).get("name"),
        "reason": item["reason"].lower(),
        "remaining_minutes": item["remaining_minutes"],
        "live_channels": item["live_channels"],
        "starts_at": campaign.get("starts_at"),
        "ends_at": item["ends_at"],
        "expected_start": item.get("expected_start"),
    }


def _claimable_attributes(data: MinerData, account: Account) -> dict[str, Any]:
    return {"drops": claimable_drops(data, account)}


def _needs_link_attributes(data: MinerData, account: Account) -> dict[str, Any]:
    return {"drops": drops_needing_link(data, account)}


def _streak(_: MinerData, account: Account) -> StateType:
    counts = streaks(account)

    return next(iter(counts.values()), 0)


def _streak_attributes(_: MinerData, account: Account) -> dict[str, Any]:
    return {"channels": streaks(account), "at_risk": streaks_at_risk(account)}


ACCOUNT_SENSORS: tuple[AccountSensorDescription, ...] = (
    AccountSensorDescription(
        key="status",
        translation_key="status",
        device_class=SensorDeviceClass.ENUM,
        options=list(ACCOUNT_STATUSES.values()),
        value_fn=lambda _, account: account_status(account),
    ),
    AccountSensorDescription(
        key="watched_channel",
        translation_key="watched_channel",
        value_fn=_watched,
        attributes_fn=_watched_attributes,
    ),
    AccountSensorDescription(
        key="category",
        translation_key="category",
        value_fn=_category,
    ),
    AccountSensorDescription(
        key="points",
        translation_key="points",
        native_unit_of_measurement=POINTS,
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda _, account: total_points(account),
    ),
    AccountSensorDescription(
        key="drop_campaign",
        translation_key="drop_campaign",
        value_fn=_drop_campaign,
        attributes_fn=_drop_campaign_attributes,
    ),
    AccountSensorDescription(
        key="drop_progress",
        translation_key="drop_progress",
        native_unit_of_measurement=PERCENTAGE,
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=_drop_progress,
        attributes_fn=_drop_progress_attributes,
    ),
    AccountSensorDescription(
        key="next_drop",
        translation_key="next_drop",
        value_fn=_next_drop,
        attributes_fn=_next_drop_attributes,
    ),
    AccountSensorDescription(
        key="drops_claimed_today",
        translation_key="drops_claimed_today",
        state_class=SensorStateClass.TOTAL_INCREASING,
        value_fn=lambda _, account: drops_claimed_on(account, dt_util.now().date()),
    ),
    AccountSensorDescription(
        key="claimable_drops",
        translation_key="claimable_drops",
        value_fn=lambda data, account: len(claimable_drops(data, account)),
        attributes_fn=_claimable_attributes,
    ),
    AccountSensorDescription(
        key="drops_needing_link",
        translation_key="drops_needing_link",
        value_fn=lambda data, account: len(drops_needing_link(data, account)),
        attributes_fn=_needs_link_attributes,
    ),
    AccountSensorDescription(
        key="watch_streak",
        translation_key="watch_streak",
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=_streak,
        attributes_fn=_streak_attributes,
    ),
    AccountSensorDescription(
        key="live_transport",
        translation_key="live_transport",
        device_class=SensorDeviceClass.ENUM,
        options=list(LIVE_TRANSPORTS.values()),
        entity_category=EntityCategory.DIAGNOSTIC,
        value_fn=lambda _, account: live_transport(account),
    ),
)


def _transport(data: MinerData) -> StateType:
    used = {live_transport(account) for account in data.accounts.values()}

    for transport in ("pubsub", "hermes"):
        if transport in used:
            return transport

    return None


def _transport_attributes(data: MinerData) -> dict[str, Any]:
    return {
        "pubsub_accounts": [
            account["login"]
            for account in data.accounts.values()
            if live_transport(account) == "pubsub"
        ]
    }


MINER_SENSORS: tuple[MinerSensorDescription, ...] = (
    MinerSensorDescription(
        key="active_accounts",
        translation_key="active_accounts",
        state_class=SensorStateClass.MEASUREMENT,
        value_fn=lambda data: sum(
            account_status(account) == "mining" for account in data.accounts.values()
        ),
        attributes_fn=lambda data: {"accounts": len(data.accounts)},
    ),
    MinerSensorDescription(
        key="live_transport",
        translation_key="live_transport",
        device_class=SensorDeviceClass.ENUM,
        options=list(LIVE_TRANSPORTS.values()),
        entity_category=EntityCategory.DIAGNOSTIC,
        value_fn=_transport,
        attributes_fn=_transport_attributes,
    ),
)


async def async_setup_entry(
    hass: HomeAssistant,
    entry: TwitchMinerConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    """Set up the miner's and the accounts' sensors."""
    coordinator = entry.runtime_data

    async_add_entities(MinerSensor(coordinator, description) for description in MINER_SENSORS)
    async_track_accounts(
        coordinator,
        async_add_entities,
        lambda account_id: [
            AccountSensor(coordinator, account_id, description) for description in ACCOUNT_SENSORS
        ],
    )
    _track_channel_points(coordinator, async_add_entities)


@callback
def _track_channel_points(
    coordinator: TwitchMinerCoordinator, async_add_entities: AddConfigEntryEntitiesCallback
) -> None:
    """A sensor per channel among an account's richest, kept once added."""
    count = coordinator.config_entry.options.get(CONF_CHANNEL_POINTS, DEFAULT_CHANNEL_POINTS)
    known: set[tuple[str, str]] = set()
    _remove_left_channels(coordinator, count)

    @callback
    def add_new() -> None:
        hidden = coordinator.hidden_accounts
        new = [
            (account_id, login)
            for account_id, account in coordinator.data.accounts.items()
            if account_id not in hidden
            for login in top_channels(account, count)
            if (account_id, login) not in known
        ]

        known.update(new)

        if new:
            async_add_entities(
                ChannelPointsSensor(coordinator, account_id, login) for account_id, login in new
            )

    add_new()
    coordinator.config_entry.async_on_unload(coordinator.async_add_listener(add_new))


@callback
def _remove_left_channels(coordinator: TwitchMinerCoordinator, count: int) -> None:
    """Drop the sensors of channels no longer listed, or no longer among the richest."""
    entry_id = coordinator.config_entry.entry_id
    registry = er.async_get(coordinator.hass)

    for account_id, account in coordinator.data.accounts.items():
        prefix = f"{entry_id}_{account_id}_{CHANNEL_POINTS_KEY}"
        balances = {
            channel["login"]: channel["points"]["balance"]
            for channel in account.get("streamers", [])
        }
        top = top_channels(account, count)

        # ! A miner that just started lists no channel yet, or lists one with 0 points until it
        # has read them: neither tells that the channel left.
        if not balances:
            continue

        for entity in er.async_entries_for_config_entry(registry, entry_id):
            if not entity.unique_id.startswith(prefix):
                continue

            login = entity.unique_id.removeprefix(prefix)

            if login not in top and balances.get(login) != 0:
                registry.async_remove(entity.entity_id)


class MinerSensor(TwitchMinerEntity, SensorEntity):
    """A sensor of the miner itself."""

    entity_description: MinerSensorDescription

    def __init__(
        self, coordinator: TwitchMinerCoordinator, description: MinerSensorDescription
    ) -> None:
        super().__init__(coordinator, description.key)
        self.entity_description = description

    @property
    def native_value(self) -> StateType:
        return self.entity_description.value_fn(self.coordinator.data)

    @property
    def extra_state_attributes(self) -> dict[str, Any] | None:
        attributes_fn = self.entity_description.attributes_fn

        return attributes_fn(self.coordinator.data) if attributes_fn else None


class AccountSensor(TwitchMinerAccountEntity, SensorEntity):
    """A sensor of one account."""

    entity_description: AccountSensorDescription

    def __init__(
        self,
        coordinator: TwitchMinerCoordinator,
        account_id: str,
        description: AccountSensorDescription,
    ) -> None:
        super().__init__(coordinator, account_id, description.key)
        self.entity_description = description

    @property
    def native_value(self) -> StateType:
        return self.entity_description.value_fn(self.coordinator.data, self.account)

    @property
    def extra_state_attributes(self) -> dict[str, Any] | None:
        attributes_fn = self.entity_description.attributes_fn

        return attributes_fn(self.coordinator.data, self.account) if attributes_fn else None


class ChannelPointsSensor(TwitchMinerAccountEntity, SensorEntity):
    """The points an account holds on one channel."""

    _attr_translation_key = "channel_points"
    _attr_native_unit_of_measurement = POINTS
    _attr_state_class = SensorStateClass.MEASUREMENT

    def __init__(self, coordinator: TwitchMinerCoordinator, account_id: str, login: str) -> None:
        super().__init__(coordinator, account_id, f"{CHANNEL_POINTS_KEY}{login}")
        self.login = login
        channel = (streamer(self.account, login) or {}).get("channel") or {}
        self._attr_translation_placeholders = {"channel": channel.get("display_name") or login}

    @property
    def available(self) -> bool:
        return super().available and streamer(self.account, self.login) is not None

    @property
    def native_value(self) -> StateType:
        found = streamer(self.account, self.login)

        return found["points"]["balance"] if found else None

    @property
    def extra_state_attributes(self) -> dict[str, Any] | None:
        found = streamer(self.account, self.login)

        if found is None:
            return None

        points = found["points"]

        return {
            "channel": self.login,
            "earned_this_session": points.get("earned_session"),
            "watch_streak": (points.get("streak") or {}).get("count"),
            "subscribed": points.get("subscribed"),
            "watching": found.get("watching"),
            "paused_for_exclusion": found.get("paused") == "EXCLUDED",
            "live": (found.get("channel") or {}).get("live"),
        }
