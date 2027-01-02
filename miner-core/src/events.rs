use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::FarmRowKind;
use crate::domain::StreakSave;
use crate::error::ErrorCode;
use crate::scheduler::{BesideFallback, ExcludedBy, PointsPause, PointsReason, QueueBlock};
use miner_kit::account::site_events::SiteEventDetail;
use miner_kit::chosen_avatar::ChosenAvatar;
use miner_kit::predictions::{BetResult, Skip};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Hash, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum EventKind {
    #[default]
    Info,
    Error,
    WatchStarted,
    WatchStopped,
    DropProgress,
    DropClaimed,
    CampaignFinished,
    // ! Drops an account with auto-claim off leaves to its user, or their reminder (`reminder`).
    DropReady,
    // ! The same, told only once nothing is left to watch in the campaign.
    CampaignReady,
    CampaignSetAside,
    CampaignRetried,
    PointsEarned,
    PointsSpent,
    BonusClaimed,
    PredictionPlaced,
    // ! A prediction let go without a bet, with its reason: a journal line only.
    PredictionSkipped,
    PredictionResult,
    BettingStopped,
    StreamOnline,
    StreamOffline,
    RaidJoined,
    MomentClaimed,
    StreakRecovered,
    GoalContributed,
    ChatMention,
    SessionExpired,
    LoginCompleted,
    LoginRefreshed,
    UpdateAvailable,
    VersionUpdated,
    RewardRedeemed,
    Paused,
    Resumed,
    MilestoneReached,
    OwnedCampaignUnfinishable,
    // ! A drop watched to the end that Twitch only gives once the game account is linked.
    DropUnlinked,
    // ! An active campaign of a priority category or of an owned game, not farmed because its
    // game account is not linked while the unlinked row is off: told once per campaign.
    CampaignUnlinked,
    // ! DropsAlerts' premium reward redeemed by itself (`support_redeem`), or refused by Twitch.
    SupportRedeemed,
    SupportRedeemRefused,
    // ! A Steam account the site no longer links, let go from this account's `steam_links`.
    SteamLinkGone,
    // ! The only Steam account read, taken by an account that had chosen none, so its « Owned Steam
    // games » row works at once: told once in that account's journal.
    SteamLinkTaken,
    // ! A channel's own badge: never told as one of Twitch's global badges, nor as a Drop. `Ready`:
    // it waits for the user to claim it.
    CreatorBadgeObtained,
    CreatorBadgeReady,
    // ! The event ended first. `current` and `required`: the minutes watched, all of them for a
    // badge that only waited for its claim.
    CreatorBadgeLost,
}

impl EventKind {
    pub const ALL: [EventKind; 44] = [
        Self::Info,
        Self::Error,
        Self::WatchStarted,
        Self::WatchStopped,
        Self::DropProgress,
        Self::DropClaimed,
        Self::CampaignFinished,
        Self::DropReady,
        Self::CampaignReady,
        Self::CampaignSetAside,
        Self::CampaignRetried,
        Self::PointsEarned,
        Self::PointsSpent,
        Self::BonusClaimed,
        Self::PredictionPlaced,
        Self::PredictionSkipped,
        Self::PredictionResult,
        Self::BettingStopped,
        Self::StreamOnline,
        Self::StreamOffline,
        Self::RaidJoined,
        Self::MomentClaimed,
        Self::StreakRecovered,
        Self::GoalContributed,
        Self::ChatMention,
        Self::SessionExpired,
        Self::LoginCompleted,
        Self::LoginRefreshed,
        Self::UpdateAvailable,
        Self::VersionUpdated,
        Self::RewardRedeemed,
        Self::Paused,
        Self::Resumed,
        Self::MilestoneReached,
        Self::OwnedCampaignUnfinishable,
        Self::DropUnlinked,
        Self::CampaignUnlinked,
        Self::SupportRedeemed,
        Self::SupportRedeemRefused,
        Self::SteamLinkGone,
        Self::SteamLinkTaken,
        Self::CreatorBadgeObtained,
        Self::CreatorBadgeReady,
        Self::CreatorBadgeLost,
    ];

    pub fn miner(self) -> Option<MinerKind> {
        match self {
            Self::DropProgress
            | Self::DropClaimed
            | Self::CampaignFinished
            | Self::DropReady
            | Self::CampaignReady
            | Self::CampaignSetAside
            | Self::CampaignRetried
            | Self::OwnedCampaignUnfinishable
            | Self::DropUnlinked
            | Self::CampaignUnlinked => Some(MinerKind::Drops),
            Self::PointsEarned
            | Self::PointsSpent
            | Self::BonusClaimed
            | Self::PredictionPlaced
            | Self::PredictionSkipped
            | Self::PredictionResult
            | Self::BettingStopped
            | Self::StreamOnline
            | Self::StreamOffline
            | Self::RaidJoined
            | Self::MomentClaimed
            | Self::StreakRecovered
            | Self::GoalContributed
            | Self::ChatMention
            | Self::MilestoneReached
            | Self::SupportRedeemed
            | Self::SupportRedeemRefused => Some(MinerKind::Points),
            Self::CreatorBadgeObtained | Self::CreatorBadgeReady | Self::CreatorBadgeLost => {
                Some(MinerKind::Badges)
            }
            Self::Info
            | Self::Error
            | Self::WatchStarted
            | Self::WatchStopped
            | Self::SessionExpired
            | Self::LoginCompleted
            | Self::LoginRefreshed
            | Self::UpdateAvailable
            | Self::VersionUpdated
            | Self::RewardRedeemed
            | Self::Paused
            | Self::Resumed
            | Self::SteamLinkGone
            | Self::SteamLinkTaken => None,
        }
    }

    pub fn follows_miner(self) -> bool {
        matches!(self, Self::WatchStarted | Self::WatchStopped)
    }

    // ! A generic Info or Error line carries no miner of its own: the miner
    // that logged it decides its category, exactly like WatchStarted/Stopped.
    pub fn generic(self) -> bool {
        matches!(self, Self::Info | Self::Error)
    }

    // ! A Spam Points burst is the user's own spend: no miner acts, but it is
    // a channel points event. A badge is mined in a Drops slot: a Drops event
    // the miner tagged as a badge's counts as a badge event.
    pub fn category(self, miner: Option<MinerKind>) -> EventCategory {
        if self == Self::RewardRedeemed {
            return EventCategory::Points;
        }

        let miner = match self.miner() {
            _ if self.follows_miner() || self.generic() => miner,
            Some(MinerKind::Drops) if miner == Some(MinerKind::Badges) => miner,
            own => own,
        };

        match miner {
            Some(MinerKind::Drops) => EventCategory::Drops,
            Some(MinerKind::Badges) => EventCategory::Badges,
            Some(MinerKind::Points) => EventCategory::Points,
            None => EventCategory::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Error => "ERROR",
            Self::WatchStarted => "WATCH_STARTED",
            Self::WatchStopped => "WATCH_STOPPED",
            Self::DropProgress => "DROP_PROGRESS",
            Self::DropClaimed => "DROP_CLAIMED",
            Self::CampaignFinished => "CAMPAIGN_FINISHED",
            Self::DropReady => "DROP_READY",
            Self::CampaignReady => "CAMPAIGN_READY",
            Self::CampaignSetAside => "CAMPAIGN_SET_ASIDE",
            Self::CampaignRetried => "CAMPAIGN_RETRIED",
            Self::PointsEarned => "POINTS_EARNED",
            Self::PointsSpent => "POINTS_SPENT",
            Self::BonusClaimed => "BONUS_CLAIMED",
            Self::PredictionPlaced => "PREDICTION_PLACED",
            Self::PredictionSkipped => "PREDICTION_SKIPPED",
            Self::PredictionResult => "PREDICTION_RESULT",
            Self::BettingStopped => "BETTING_STOPPED",
            Self::StreamOnline => "STREAM_ONLINE",
            Self::StreamOffline => "STREAM_OFFLINE",
            Self::RaidJoined => "RAID_JOINED",
            Self::MomentClaimed => "MOMENT_CLAIMED",
            Self::StreakRecovered => "STREAK_RECOVERED",
            Self::GoalContributed => "GOAL_CONTRIBUTED",
            Self::ChatMention => "CHAT_MENTION",
            Self::SessionExpired => "SESSION_EXPIRED",
            Self::LoginCompleted => "LOGIN_COMPLETED",
            Self::LoginRefreshed => "LOGIN_REFRESHED",
            Self::UpdateAvailable => "UPDATE_AVAILABLE",
            Self::VersionUpdated => "VERSION_UPDATED",
            Self::RewardRedeemed => "REWARD_REDEEMED",
            Self::Paused => "PAUSED",
            Self::Resumed => "RESUMED",
            Self::MilestoneReached => "MILESTONE_REACHED",
            Self::OwnedCampaignUnfinishable => "OWNED_CAMPAIGN_UNFINISHABLE",
            Self::DropUnlinked => "DROP_UNLINKED",
            Self::CampaignUnlinked => "CAMPAIGN_UNLINKED",
            Self::SupportRedeemed => "SUPPORT_REDEEMED",
            Self::SupportRedeemRefused => "SUPPORT_REDEEM_REFUSED",
            Self::SteamLinkGone => "STEAM_LINK_GONE",
            Self::SteamLinkTaken => "STEAM_LINK_TAKEN",
            Self::CreatorBadgeObtained => "CREATOR_BADGE_OBTAINED",
            Self::CreatorBadgeReady => "CREATOR_BADGE_READY",
            Self::CreatorBadgeLost => "CREATOR_BADGE_LOST",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
    }

    pub fn in_recent(self) -> bool {
        !matches!(
            self,
            Self::DropProgress | Self::PointsEarned | Self::PointsSpent | Self::PredictionSkipped
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum MinerKind {
    Drops,
    Badges,
    Points,
}

impl MinerKind {
    // ! The CSV export's English column value, as the dashboard's chip reads in English.
    pub fn export_name(self, badgeless_quest: bool) -> &'static str {
        match self {
            Self::Drops => "Drops",
            Self::Badges if badgeless_quest => "Quests",
            Self::Badges => "Badges",
            Self::Points => "Points",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Hash, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum EventCategory {
    Drops,
    Badges,
    Points,
    #[default]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PauseReason {
    Scheduled,
    QuietWindow,
    // ! Set once at startup for an account whose saved proxy did not open
    // with the settings key: kept paused rather than mined without it.
    UnreadableProxy,
}

// ! What a live update topic of Twitch tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LiveUpdate {
    Starts,
    Raids,
    Moments,
    Predictions,
    Points,
    Drops,
    Streaks,
}

// ! A generic Info or Error line the reader's language can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum Notice {
    SessionValidAgain,
    SessionRenewed,
    // ! `required`: the minutes before Hermes is tried again.
    LiveUpdatesFallback,
    LiveUpdatesBack,
    // ! `live_update`: what Twitch refused, `refusals`: its code.
    LiveUpdatesRefused,
    LiveConnectionRefused,
    // ! `previous_channel`: the name it had.
    ChannelRenamed,
    ChannelGone,
    ChannelBanned,
    // ! `required`: the minutes the timeout still lasts.
    ChannelTimedOut,
    // ! `points`: the goal the balance dropped under.
    GoalResumed,
    DropAlreadyClaimed,
    ClaimNeedsLink,
    ClaimNotInInventory,
    BetFailed,
    // ! Twitch refuses every bet of the account, or those on a category, for one of these.
    BetTermsNotAccepted,
    BetRegionLocked,
    RevokeUnconfirmed,
    // ! `channel`: Twitch credits the watched Drop on a stream the account
    // itself watches elsewhere (browser, phone, TV), not through a slot.
    DropsWatchedElsewhere,
    DropsWatchedElsewhereEnded,
    // ! `required`: by how many minutes this device's clock is off.
    ClockSkew,
    // ! The system refuses to stay awake while accounts farm.
    KeepAwakeRefused,
    // ! `badge`: its event is over, and Twitch never said whether the account obtained it.
    CreatorEventUnsettled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "EventContextType", optional_fields)]
pub struct EventContext {
    // ! The platform's own name for the account; `account_nickname`, the user's for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_nickname: Option<String>,
    // ! The picture the user drew for the account; `account_avatar`, the platform's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_chosen_avatar: Option<ChosenAvatar>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miner: Option<MinerKind>,
    // ! `true` only for a quest that gives no badge, whose `miner` stays `BADGES`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badgeless_quest: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_slug: Option<String>,
    // ! Its page on the product site (`/drops/rocket-league`, `/badges/sub-gifter-5`), a notification's link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_aside_until: Option<Timestamp>,
    // ! When the campaign of Drops ready to claim ends, the first one of several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watch_reason: Option<PointsReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_block: Option<QueueBlock>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_pause: Option<PointsPause>,
    // ! What saved a watch streak (`STREAK_RECOVERED`, `count`: its length), or why it is not saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub streak_save: Option<StreakSave>,
    // ! The exclusion behind an `EXCLUDED` points pause; a word's pause names
    // the word, a category's fills `category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_by: Option<ExcludedBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beside_fallback: Option<BesideFallback>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<u32>,
    // ! The minutes a progress moved from, for its milestones only.
    #[serde(skip)]
    #[ts(skip)]
    pub previous_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earned: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<i64>,
    // ! The points a claimed chest gave, for its notification only: the
    // chest's own `PointsEarned` (reason `CLAIM`) stays the one the stats sum.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chest_points: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chatter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
    // ! What the channel calls its points, on an event that moves some, when it named them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    // ! What the bet's side paid once its own stake was in the pool, as it was placed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bet_result: Option<BetResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<Skip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prediction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_won: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub staked: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancelled: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusals: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failures: Option<Vec<ErrorCode>>,
    // ! The error an Error event is about, for a reader that acts on it rather than shows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge_key: Option<String>,
    // ! About a badge of the event of `channel`: every sentence says no other chat shows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_badge: Option<bool>,
    // ! The Twitch track lane an equip event is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_until: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_reason: Option<PauseReason>,
    // ! The row of « What to farm » that names the campaign as the user's own (its priority
    // categories, its Steam games) for a `CampaignUnlinked`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub farm_row: Option<FarmRowKind>,
    // ! A Steam account's name, else its SteamID64.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steam_account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_update: Option<LiveUpdate>,
}

impl EventContext {
    pub fn channel(login: impl Into<String>) -> Self {
        Self {
            channel: Some(login.into()),
            ..Self::default()
        }
    }

    pub fn campaign(campaign_id: impl Into<String>) -> Self {
        Self {
            campaign_id: Some(campaign_id.into()),
            ..Self::default()
        }
    }

    pub fn drop(campaign_id: impl Into<String>, drop_id: impl Into<String>) -> Self {
        Self {
            campaign_id: Some(campaign_id.into()),
            drop_id: Some(drop_id.into()),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "MinerEventType")]
pub struct MinerEvent {
    #[serde(default)]
    pub id: u64,
    pub at: Timestamp,
    pub account_id: String,
    #[serde(default)]
    pub account_login: String,
    pub kind: EventKind,
    #[serde(default)]
    pub category: EventCategory,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    #[serde(default)]
    pub context: EventContext,
    // ! What the product site gets of this event, set where it happens (where
    // its ids are known); the manager sends each whose kind the user leaves on.
    #[serde(skip)]
    #[ts(skip)]
    pub site: Vec<SiteEventDetail>,
    // ! Kept in the journal and sent to the dashboard like any other event,
    // never pushed to Discord, Telegram, the webhook, the desktop or the
    // browser: a repeat of something already notified once.
    #[serde(default)]
    pub silent: bool,
}

impl MinerEvent {
    pub fn new(
        account_id: &str,
        account_login: &str,
        kind: EventKind,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: 0,
            at: Timestamp::now(),
            account_id: account_id.to_owned(),
            account_login: account_login.to_owned(),
            kind,
            category: kind.category(None),
            title: title.into(),
            detail: None,
            context: EventContext::default(),
            site: Vec::new(),
            silent: false,
        }
    }

    pub fn silent(mut self) -> Self {
        self.silent = true;
        self
    }

    pub fn restore_miner(&mut self) {
        if !self.kind.follows_miner() && self.context.miner.is_none() {
            self.context.miner = self.kind.miner();
        }
    }

    pub fn categorize(&mut self) {
        self.category = self.kind.category(self.context.miner);
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn context(mut self, context: EventContext) -> Self {
        self.context = context;
        self
    }

    pub fn site(mut self, detail: SiteEventDetail) -> Self {
        self.site.push(detail);
        self
    }

    // ! The account as the app and its notifications name it; empty for an event about none.
    pub fn account_label(&self) -> &str {
        let context = &self.context;

        [&context.account_nickname, &context.account_name]
            .into_iter()
            .flatten()
            .find(|name| !name.is_empty())
            .map_or(self.account_login.as_str(), String::as_str)
    }

    pub fn stored(&self) -> MinerEvent {
        let mut event = self.clone();
        let context = &mut event.context;

        context.account_name = None;
        context.account_nickname = None;
        context.account_chosen_avatar = None;
        context.account_avatar = None;
        context.channel_name = None;
        context.avatar = None;

        if !event.kind.follows_miner() && context.miner == event.kind.miner() {
            context.miner = None;
        }

        // ! A channel's event leaves the campaigns once over: nothing names its badge again then.
        if event.kind == EventKind::DropProgress && context.creator_badge.is_none() {
            event.title = String::new();
            context.campaign_name = None;
            context.category = None;
            context.category_slug = None;
            context.art = None;
            context.drop_name = None;
            context.reward = None;
        }

        event
    }
}
