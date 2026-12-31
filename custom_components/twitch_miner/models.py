"""What the integration reads out of Twitch Miner's snapshot."""

from __future__ import annotations

from dataclasses import dataclass, field
from datetime import date, datetime
from functools import cached_property
from typing import Any

from homeassistant.util import dt as dt_util

type Account = dict[str, Any]
type Campaign = dict[str, Any]
type MinerEvent = dict[str, Any]

ACCOUNT_STATUSES = {
    "STARTING": "starting",
    "MINING": "mining",
    "IDLE": "idle",
    "PAUSED": "paused",
    "LOGIN_REQUIRED": "signed_out",
}

LIVE_TRANSPORTS = {"HERMES": "hermes", "PUBSUB": "pubsub"}

JOURNAL_EVENT_TYPES = {
    "DROP_CLAIMED": "drop_claimed",
    "CREATOR_BADGE_OBTAINED": "creator_badge_obtained",
    "CREATOR_BADGE_READY": "creator_badge_ready",
    "CREATOR_BADGE_LOST": "creator_badge_lost",
    "CAMPAIGN_FINISHED": "campaign_finished",
    "DROP_READY": "drop_ready",
    "CAMPAIGN_READY": "campaign_ready",
    "BONUS_CLAIMED": "bonus_claimed",
    "PREDICTION_PLACED": "prediction_placed",
    "BETTING_STOPPED": "betting_stopped",
    "RAID_JOINED": "raid_joined",
    "MOMENT_CLAIMED": "moment_claimed",
    "STREAK_RECOVERED": "streak_recovered",
    "SESSION_EXPIRED": "signed_out",
    "LOGIN_COMPLETED": "signed_in",
    "LOGIN_REFRESHED": "sign_in_refreshed",
    "PAUSED": "paused",
    "RESUMED": "resumed",
    "MILESTONE_REACHED": "milestone_reached",
    "OWNED_CAMPAIGN_UNFINISHABLE": "owned_campaign_unfinishable",
    "DROP_UNLINKED": "drop_unlinked",
    "CAMPAIGN_UNLINKED": "campaign_unlinked",
}

PREDICTION_RESULTS = {
    "WIN": "prediction_won",
    "LOSE": "prediction_lost",
    "REFUND": "prediction_refunded",
}

BADGE_CATEGORY = "BADGES"
INTEGRITY_CHECK_FAILED = "INTEGRITY_CHECK_FAILED"

EVENT_TYPES = sorted(
    {
        *JOURNAL_EVENT_TYPES.values(),
        *PREDICTION_RESULTS.values(),
        "badge_earned",
        "integrity_refused",
    }
)


@dataclass
class MinerData:
    """The miner's latest snapshot, and the Drops catalogue it names campaigns from."""

    snapshot: dict[str, Any]
    campaigns: dict[str, Campaign] = field(default_factory=dict)

    @cached_property
    def accounts(self) -> dict[str, Account]:
        return {account["id"]: account for account in self.snapshot.get("accounts", [])}

    def campaign(self, account: Account, campaign_id: str) -> Campaign | None:
        """A campaign by id: the account's own copy first, else the catalogue's."""
        for campaign in account.get("other_campaigns", []):
            if campaign["id"] == campaign_id:
                return campaign

        return self.campaigns.get(campaign_id)


def event_type(event: MinerEvent) -> str | None:
    """The `type` of the Home Assistant event a journal entry fires, if any."""
    kind = event.get("kind")
    context = event.get("context") or {}

    if kind == "DROP_CLAIMED" and event.get("category") == BADGE_CATEGORY:
        return "badge_earned"

    if kind == "PREDICTION_RESULT":
        return PREDICTION_RESULTS.get(context.get("bet_result", ""))

    if kind == "ERROR":
        return "integrity_refused" if context.get("error_code") == INTEGRITY_CHECK_FAILED else None

    return JOURNAL_EVENT_TYPES.get(kind or "")


def account_status(account: Account) -> str | None:
    return ACCOUNT_STATUSES.get(account.get("status", ""))


def live_transport(account: Account) -> str | None:
    return LIVE_TRANSPORTS.get(account.get("live_transport") or "")


def paused_by_user(account: Account, now: datetime) -> bool:
    """Paused from the dashboard or an action: switched off, or a pause not yet over."""
    settings = account.get("settings", {})

    if not settings.get("enabled", True):
        return True

    until = _timestamp(settings.get("paused_until"))

    return until is not None and until > now


def watched_channels(account: Account) -> list[dict[str, Any]]:
    return [slot["channel"] for slot in account.get("slots", [])]


def current_drop(account: Account) -> dict[str, Any] | None:
    """The Drop the account is watching for, the first one when several slots mine Drops."""
    for slot in account.get("slots", []):
        if slot.get("drop"):
            return slot["drop"]

    return None


def drop_percent(drop: dict[str, Any]) -> float:
    required = drop.get("required_minutes") or 0

    if required <= 0:
        return 100.0

    return round(min(drop.get("current_minutes", 0) / required, 1) * 100, 1)


def total_points(account: Account) -> int:
    return sum(streamer["points"]["balance"] for streamer in account.get("streamers", []))


def streamer(account: Account, login: str) -> dict[str, Any] | None:
    for candidate in account.get("streamers", []):
        if candidate["login"] == login:
            return candidate

    return None


def top_channels(account: Account, count: int) -> list[str]:
    """The logins of the channels holding the most points, richest first."""
    ranked = sorted(
        account.get("streamers", []),
        key=lambda candidate: candidate["points"]["balance"],
        reverse=True,
    )

    return [candidate["login"] for candidate in ranked[:count]]


def streaks(account: Account) -> dict[str, int]:
    """Each channel's current watch streak, longest first."""
    counts = {
        candidate["login"]: candidate["points"]["streak"]["count"]
        for candidate in account.get("streamers", [])
        if (candidate["points"].get("streak") or {}).get("count")
    }

    return dict(sorted(counts.items(), key=lambda item: item[1], reverse=True))


def streaks_at_risk(account: Account) -> list[str]:
    return [
        candidate["login"]
        for candidate in account.get("streamers", [])
        if candidate.get("streak_at_risk")
    ]


def drops_claimed_on(account: Account, day: date) -> int:
    """How many Drops Twitch awarded the account on a given local day."""
    return sum(
        1
        for claimed in account.get("drop_dates", {}).values()
        if (at := _timestamp(claimed)) is not None and dt_util.as_local(at).date() == day
    )


# ! The single condition the miner's own claim loop uses to skip a claim it
# would only have Twitch silently swallow: `Campaign::claims_delivered()`.
def _claims_delivered(campaign: Campaign | None) -> bool:
    return (
        campaign is None
        or campaign.get("linked") is not False
        or not campaign.get("needs_link", False)
    )


def _earned_unclaimed(data: MinerData, account: Account) -> list[tuple[dict[str, Any], Campaign]]:
    """Every earned, unclaimed Drop with its campaign: it says whether Twitch will deliver it."""
    found: list[tuple[dict[str, Any], Campaign]] = []

    for progress in account.get("progress", []):
        campaign = data.campaigns.get(progress["id"]) or {}
        names = {drop["id"]: drop["name"] for drop in campaign.get("drops", [])}

        found.extend(
            (dict(drop, name=names.get(drop["id"])), campaign)
            for drop in progress.get("drops", [])
            if drop.get("instance_id") and not drop.get("claimed")
        )

    for campaign in account.get("other_campaigns", []):
        found.extend(
            (drop, campaign)
            for drop in campaign.get("drops", [])
            if drop.get("instance_id") and not drop.get("claimed")
        )

    return found


def claimable_drops(data: MinerData, account: Account) -> list[dict[str, Any]]:
    """Drops Twitch will actually deliver now: earned, unclaimed, game account linked."""
    return [
        _claimable(drop, drop.get("name"), campaign.get("name"))
        for drop, campaign in _earned_unclaimed(data, account)
        if _claims_delivered(campaign)
    ]


def drops_needing_link(data: MinerData, account: Account) -> list[dict[str, Any]]:
    """Drops Twitch already earned but will not deliver until its game account is linked."""
    return [
        _needs_link(drop, drop.get("name"), campaign)
        for drop, campaign in _earned_unclaimed(data, account)
        if not _claims_delivered(campaign)
    ]


def drops_to_ask_for(data: MinerData, account: Account, drop_id: str) -> list[dict[str, Any]]:
    """The named Drop, when it can be claimed or the claim itself asks whether its account is linked."""
    waiting = claimable_drops(data, account)

    if account.get("claims_ask_link", False):
        waiting += drops_needing_link(data, account)

    return [drop for drop in waiting if drop["drop_id"] == drop_id]


def _claimable(drop: dict[str, Any], name: str | None, campaign: str | None) -> dict[str, Any]:
    return {
        "drop_id": drop["id"],
        "instance_id": drop["instance_id"],
        "name": name,
        "campaign": campaign,
    }


def _needs_link(drop: dict[str, Any], name: str | None, campaign: Campaign) -> dict[str, Any]:
    return {
        "drop_id": drop["id"],
        "instance_id": drop["instance_id"],
        "name": name,
        "campaign": campaign.get("name"),
        "game": campaign.get("category", {}).get("name"),
        "link_url": campaign.get("link_url"),
    }


def next_campaign(account: Account) -> dict[str, Any] | None:
    """The first campaign of the account's queue that it is not watching yet."""
    watching = {
        slot["purpose"].get("campaign_id")
        for slot in account.get("slots", [])
        if slot["purpose"].get("kind") == "DROP"
    }

    for item in account.get("queue", []):
        if item["campaign_id"] not in watching:
            return item

    return None


def _timestamp(value: str | None) -> datetime | None:
    return dt_util.parse_datetime(value) if value else None
