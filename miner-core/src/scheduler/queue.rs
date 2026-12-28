use super::*;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{ExclusionList, ExclusionSide, FarmRowKind};

// ! What placed a campaign in the queue: by hand, its pin, or the row that took it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum QueueReason {
    Ordered,
    // ! Pinned, while the row it belongs to is off.
    Pinned,
    PriorityCategories,
    SteamGames,
    SubscriberOnly,
    Badges,
    MyChannels,
    FollowedChannels,
    InGameItems,
    Emotes,
    Linked,
    Unlinked,
}

impl From<FarmRowKind> for QueueReason {
    fn from(kind: FarmRowKind) -> Self {
        match kind {
            FarmRowKind::PriorityCategories => Self::PriorityCategories,
            FarmRowKind::SteamGames => Self::SteamGames,
            FarmRowKind::SubscriberOnly => Self::SubscriberOnly,
            FarmRowKind::Badges => Self::Badges,
            FarmRowKind::MyChannels => Self::MyChannels,
            FarmRowKind::FollowedChannels => Self::FollowedChannels,
            FarmRowKind::InGameItems => Self::InGameItems,
            FarmRowKind::Emotes => Self::Emotes,
            FarmRowKind::Linked => Self::Linked,
            FarmRowKind::Unlinked => Self::Unlinked,
        }
    }
}

// ! The exclusion behind a `FILTERED` or `IGNORED` campaign, or a paused
// channel points channel: which list, for which side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ExcludedByType")]
pub struct ExcludedBy {
    pub list: ExclusionList,
    pub side: ExclusionSide,
}

// ! A campaign giving a badge and other rewards (« Drop + badge »): the
// sides it is farmed for, one of them only while the other's master is off
// or excluded. The side not farmed is never claimed by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum FarmedFor {
    Both,
    Drops,
    Badges,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum QueueBlock {
    NoLiveChannel,
    // ! Channels are live in the category of a Twitch campaign, and Twitch offers it on none of
    // those read.
    NotOffered,
    // ! Twitch did not say which live channels offer the campaign.
    OffersUnread,
    // ! Every live channel that streams it is one of the account's excluded channels.
    ExcludedChannels,
    OneCampaignAtATime,
    SetAside,
    // ! Forced out while the account is held for Drops (`DropsHold`): every
    // classic campaign but the one probe stays parked here instead of being
    // tried, so the miner stops cycling through every campaign in turn.
    DropsHeld,
    // ! It has the time to finish after the campaign farmed now, which would be missed otherwise.
    RescueFirst,
    // ! `SlotsMode::SingleChannel` with channel points tried first: a live, unpaused points
    // channel took the one slot this time, so even an otherwise minable campaign waits.
    SinglePointsPriority,
}

// ! Why a campaign of the account stays out of the queue. `Finished` and
// `Owned` say its rewards are earned; the others what keeps it from being mined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LeftOutReason {
    Finished,
    Owned,
    NotActive,
    Ignored,
    EvolutionsOff,
    Filtered,
    SubRequired,
    EventTriggered,
    EvolutionLocked,
    ChestNotHeld,
    EquipRefused,
    // ! Twitch has not told, or no longer tells, what the account has of a channel's badge.
    ProgressUnread,
    Waiting,
    Unfinishable,
    NotPinned,
    NotLinked,
    RowOff,
    // ! « Farm Drops », « Farm badges » or « Farm creator badges » is off for every side it has.
    MasterOff,
}

impl LeftOutReason {
    pub fn earned(self) -> bool {
        matches!(self, Self::Finished | Self::Owned)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "LeftOutCampaignType")]
pub struct LeftOutCampaign {
    pub campaign_id: String,
    pub reason: LeftOutReason,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub excluded_by: Option<ExcludedBy>,
    // ! The row of « What to farm, in order » that keeps it out (`NotPinned`, `NotLinked`, `RowOff`);
    // none when no row is meant for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub row: Option<FarmRowKind>,
    // ! Where the order would take it were it farmed: the place in the queue of the campaign it would
    // come before, the queue's length for one after them all.
    #[serde(default)]
    pub position: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "QueueItemType")]
pub struct QueueItem {
    pub campaign_id: String,
    // ! The campaign's own name and game, as the account read them: the dashboard names a queued
    // campaign even while its copy of the catalogue does not hold it yet (or anymore).
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub category: Category,
    pub reason: QueueReason,
    // ! Set on a campaign giving a badge and other rewards only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub farmed_for: Option<FarmedFor>,
    // ! Farmed for its badge only because « Unlinked categories » keeps its Drops out: its Drops
    // side is otherwise open (« Farm Drops » on, no exclusion).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub drops_unlinked: bool,
    // ! Ahead of its turn (`FarmSettings::rescue_ending`): it would be missed by waiting for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub rescued: bool,
    // ! Watched on a channel the account follows, taken before the others for it
    // (`DropsSettings::followed_first`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub followed_channel: bool,
    pub live_channels: usize,
    pub remaining_minutes: u32,
    pub ends_at: Timestamp,
    pub linked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blocked: Option<QueueBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub set_aside_until: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub set_aside_stall_minutes: Option<u32>,
    // ! An estimate: the minutes the campaigns ahead still hold the drop slot, as planned now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub expected_start: Option<Timestamp>,
    // ! `SlotsMode::SingleChannel` hysteresis: this Drop is mining despite the
    // single channel otherwise favoring points right now, this many minutes
    // from done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub single_channel_finish_in: Option<u32>,
    // ! `SlotsMode::SingleChannel` hysteresis, the other way: the single
    // channel's pending watch-streak bonus keeps it from this Drop for this
    // many more minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub streak_bonus_finish_in: Option<u32>,
}

// ! A campaign ranked above the one given the Drops slot, and what keeps it
// from being mined. A campaign whose channels were never read is not listed:
// nothing is known of it yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassedOver {
    pub campaign_id: String,
    pub block: QueueBlock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Plan {
    pub slots: Vec<Slot>,
    pub queue: Vec<QueueItem>,
    pub left_out: Vec<LeftOutCampaign>,
    #[serde(default)]
    pub passed_over: Vec<PassedOver>,
    #[serde(default)]
    pub points_paused: Vec<PausedStreamer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch: Option<ChannelSwitch>,
    // ! How many channels the account may watch with this plan.
    #[serde(default)]
    pub capacity: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_channel_skipped: Option<String>,
}
