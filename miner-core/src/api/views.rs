use std::collections::HashMap;

use jiff::Timestamp;
use miner_kit::account::status::AccountState;
use miner_kit::chosen_avatar::ChosenAvatar;
use miner_kit::follow_sync::FollowSyncView;
use miner_kit::keep_awake::Farming;
use miner_kit::read_retry::FailingRead;
use miner_kit::updates::AvailableUpdate;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{
    AccountSettings, AccountSettingsPatch, FarmRowKind, GlobalSettings, StreamerSettings,
};
use crate::daily_watch::DailyWatchGoal;
use crate::domain::{BadgeRef, Campaign, Channel, PointsState, StreakSave};
use crate::error::ErrorCode;
use crate::events::{MinerEvent, MinerKind};
use crate::scheduler::{
    BesideFallback, ExcludedBy, LeftOutCampaign, PointsPause, QueueItem, SlotPurpose, WatchSignals,
};
use crate::spam::SpamChannelEntry;
use crate::store::{AccountSource, VaultStatus};
use crate::twitch::identity::ClientPersona;
use crate::twitch::quests::Quest;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum AccountStatus {
    #[default]
    Starting,
    Mining,
    Idle,
    Paused,
    LoginRequired,
}

impl AccountStatus {
    // ! What keeps the computer awake: an account waiting for a sign-in farms nothing.
    pub fn farming(self) -> Farming {
        match self {
            Self::Mining => Farming::Active,
            Self::Starting | Self::Idle => Farming::Waiting,
            Self::Paused | Self::LoginRequired => Farming::Stopped,
        }
    }

    // ! An error stops the account until the user acts, even paused; any other problem is a
    // warning.
    pub fn state(self, problem: Option<ErrorCode>) -> AccountState {
        match (self, problem) {
            (Self::LoginRequired, _) => AccountState::Error,
            (_, Some(code)) if code.stops_account() => AccountState::Error,
            (_, Some(_)) => AccountState::Warning,
            (Self::Starting, None) => AccountState::Starting,
            (Self::Mining, None) => AccountState::Running,
            (Self::Idle, None) => AccountState::Idle,
            (Self::Paused, None) => AccountState::Paused,
        }
    }
}

// ! Where the account's live updates (points, drops, raids, predictions) come from:
// Hermes, or PubSub while Hermes fails for at least one of its sockets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LiveTransport {
    Hermes,
    Pubsub,
}

// ! `Off` while the account farms nothing, `Connecting` while one of its sockets is down.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LiveUpdatesState {
    On,
    Connecting,
    #[default]
    Off,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "DropProgressViewType")]
pub struct DropProgressView {
    pub campaign_id: String,
    pub campaign_name: String,
    pub category: String,
    pub drop_id: String,
    pub drop_name: String,
    pub current_minutes: u32,
    pub required_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "SlotViewType")]
pub struct SlotView {
    pub channel: Channel,
    pub purpose: SlotPurpose,
    #[serde(default)]
    pub signals: WatchSignals,
    // ! A Drops slot watching for a badge or a quest says Badges.
    pub miner: MinerKind,
    // ! Watching for a quest that gives no badge.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub badgeless_quest: bool,
    pub since: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_beacon_at: Option<Timestamp>,
    #[serde(default)]
    pub segments_requested: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub drop: Option<DropProgressView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub points: Option<PointsState>,
    // ! Another live channel would take over were this one left (`CHANGE_CHANNEL`).
    #[serde(default)]
    pub replaceable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "StreamerViewType")]
pub struct StreamerView {
    pub login: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub channel: Option<Channel>,
    pub points: PointsState,
    #[serde(default)]
    pub watching: bool,
    #[serde(default)]
    pub streak_at_risk: bool,
    // ! While Twitch counts a stream as missed: how far saving the streak is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub streak_save: Option<StreakSave>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused: Option<PointsPause>,
    // ! The exclusion behind an `EXCLUDED` pause: its list, on the channel points side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused_by: Option<ExcludedBy>,
    // ! A goal is under way there, a community goal this account gives to or the user's own: the
    // viewing order's `GOAL` rule takes it while it is live.
    #[serde(default)]
    pub goal_pending: bool,
    // ! The streamer's milestones already reached, kept until changed or removed.
    #[serde(default)]
    pub milestones_reached: Vec<ReachedMilestone>,
    // ! While a loss limit is set there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bet_loss: Option<miner_kit::predictions::BetLoss>,
    // ! The account has room to be told of this channel: its start, and while it is live all it
    // wants of its raids, moments and predictions.
    #[serde(default)]
    pub live_updates: bool,
}

// ! Every Steam account the app reads (each one linked on the site, and the
// user's own key), how often, and what kept the site's list from being read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "SteamViewType")]
pub struct SteamView {
    pub links: Vec<SteamLinkView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<crate::steam::SteamProblem>,
    // ! How often each library is read again by itself (`LIBRARY_REFRESH`).
    pub refresh_minutes: u32,
    // ! The site's page where the user signs in through Steam to link one more account.
    pub connect_url: String,
}

// ! One Steam account as last read: where from, how many games it owns, those
// the product API knows on Twitch, and what kept it from being read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SteamLinkViewType")]
pub struct SteamLinkView {
    pub steam_id: String,
    pub source: crate::steam::SteamSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub persona_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub owned: u32,
    pub twitch_games: Vec<crate::steam::SteamGame>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<crate::steam::SteamProblem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ReachedMilestoneType")]
pub struct ReachedMilestone {
    pub kind: crate::config::MilestoneKind,
    pub value: u32,
    pub reached_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "AccountStatsType")]
pub struct AccountStats {
    pub drops_claimed: u64,
    pub points_earned: i64,
    pub minutes_watched: u64,
    pub bonuses_claimed: u64,
    pub predictions_won: u64,
    pub predictions_lost: u64,
}

// ! What the list of an account's creator badge events stands for when it is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum CreatorEventsRead {
    // ! Some of its channels were not asked about yet.
    #[default]
    Unread,
    Read,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "AccountSnapshotType")]
pub struct AccountSnapshot {
    pub id: String,
    pub login: String,
    pub display_name: String,
    // ! The user's own name for the account, shown for `display_name` inside the app. Set centrally
    // in `Manager::snapshot`, never by the account's own task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nickname: Option<String>,
    // ! The picture the user drew for the account, shown for `avatar_url` inside the app, set as the
    // nickname is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chosen_avatar: Option<ChosenAvatar>,
    pub source: AccountSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub settings: AccountSettings,
    pub status: AccountStatus,
    // ! A problem worth showing: one that asks for the user or stops something at once, or a read
    // that has kept failing (`failing_read`). A passing failure is only in the logs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failing_read: Option<FailingRead>,
    // ! `status` and `problem` read as the app and the site show them (`AccountStatus::state`).
    pub state: AccountState,
    pub slots: Vec<SlotView>,
    // ! How many channels the account may watch right now, `slots` included.
    pub capacity: u32,
    // ! How many channels ask for live updates: the watched ones, then the list's turned on.
    #[serde(default)]
    pub live_update_channels: u32,
    // ! How many of them get live updates now, as Twitch confirmed: all they ask for while on the
    // air, else word of their start.
    #[serde(default)]
    pub live_updated_channels: u32,
    #[serde(default)]
    pub live_updates_state: LiveUpdatesState,
    pub queue: Vec<QueueItem>,
    // ! From the same plan as `queue`: every running campaign out of it, with why.
    #[serde(default)]
    pub left_out: Vec<LeftOutCampaign>,
    pub streamers: Vec<StreamerView>,
    // ! What each strategy of the account has done, with real points and with virtual ones; one that
    // has never bet has none.
    #[serde(default)]
    #[ts(as = "Vec<miner_kit::predictions::StrategyResult>")]
    pub strategy_results: Vec<miner_kit::predictions::StrategyResult>,
    // ! A catalogue campaign comes as this account's state only: the interface adds the catalogue.
    pub progress: Vec<CampaignProgress>,
    pub other_campaigns: Vec<Campaign>,
    #[serde(default)]
    pub quests: Vec<Quest>,
    #[serde(default)]
    pub owned_badges: Vec<BadgeRef>,
    // ! By badge key: when Twitch last awarded the reward that gives it, when known.
    #[serde(default)]
    pub owned_badge_dates: HashMap<String, Timestamp>,
    // ! By drop id: when Twitch awarded a claimed drop's rewards, inside its window.
    #[serde(default)]
    pub drop_dates: HashMap<String, Timestamp>,
    // ! The drops whose claim Twitch refused, until their link state changes.
    #[serde(default)]
    pub refused_claims: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub badges_read_at: Option<Timestamp>,
    // ! The badge events of its channels, `creator_events_read_at` their last read that worked.
    #[serde(default)]
    pub creator_events: CreatorEventsRead,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub creator_events_read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub inventory_read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_inventory_refresh_at: Option<Timestamp>,
    pub stats: AccountStats,
    pub updated_at: Timestamp,
    #[serde(default)]
    pub spam_channels: Vec<SpamChannelEntry>,
    // ! While Twitch refuses the Drops inventory, only a claim says whether a publisher account is
    // linked: one held as not linked can be claimed by hand.
    #[serde(default)]
    pub claims_ask_link: bool,
    // ! Set once this account's Drops are held: how many classic campaigns
    // in a row were watched without Twitch crediting a single minute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub drops_held: Option<u32>,
    // ! Unset while the account has no live sockets open (starting, signed out, stopped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub live_transport: Option<LiveTransport>,
    // ! The badges earned by watching any stream some minutes a day, with this account's days.
    #[serde(default)]
    pub daily_watches: Vec<DailyWatchGoal>,
    // ! Set while the account went back to two streams until the next broadcast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub beside_fallback: Option<BesideFallbackView>,
    // ! The site's own live-status answer: another installation also reports this platform
    // account online (`miner_kit::account::status::ElsewhereNotice`, never named). Set centrally
    // in `Manager::snapshot`, from `SiteAccount::elsewhere`, never by the account's own task.
    #[serde(default)]
    pub duplicate_elsewhere: bool,
    // ! The rows « Only my pinned campaigns » switched off and gives back once it is left. Set
    // centrally in `Manager::snapshot`.
    #[serde(default)]
    pub farm_rows_set_aside: Vec<FarmRowKind>,
    // ! What this account farms otherwise since the update, told once (`NoticeKey::PinnedRules`).
    // Set centrally in `Manager::snapshot`, as `duplicate_elsewhere`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pinned_rules: Option<PinnedRulesView>,
    // ! What « Add the channels I follow » did, set centrally in `Manager::snapshot`.
    #[serde(default)]
    pub follow_sync: FollowSyncView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "PinnedRulesType")]
pub struct PinnedRulesView {
    // ! « Only my pinned campaigns » now holds for the reward rows and the campaigns placed by hand.
    pub narrowed: bool,
    // ! The campaigns pinned before the update that are farmed though their row is off.
    pub farmed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "BesideFallbackType")]
pub struct BesideFallbackView {
    pub reason: BesideFallback,
    pub since: Timestamp,
    // ! The points channel that stopped earning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub channel: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CampaignProgressType")]
pub struct CampaignProgress {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub linked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub link_url: Option<String>,
    pub in_inventory: bool,
    // ! Only the rewards whose state differs from the catalogue's.
    pub drops: Vec<DropState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "DropStateType")]
pub struct DropState {
    pub id: String,
    pub current_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instance_id: Option<String>,
    pub claimed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preconditions_met: Option<bool>,
    pub badge_owned: bool,
    pub current_subs: u32,
    pub periods_done: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_period_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "CatalogViewType")]
pub struct CatalogView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fetched_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
    // ! How often the catalogue is read now: the miner's own pace, or longer
    // when the API's allowance for this caller (anonymous, signed out) is.
    pub interval_seconds: u64,
    // ! The miner's own pace, what signing in to the site gives.
    pub cadence_seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "BadgeCatalogViewType")]
pub struct BadgeCatalogView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fetched_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
    pub interval_seconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_refresh_at: Option<Timestamp>,
    // ! The manual refresh button's own cooldown, always set: unlike `next_refresh_at`,
    // which only carries the auto-retry schedule shown while a problem is active.
    pub next_manual_refresh_at: Timestamp,
}

// ! Only present for `InstallKind::Server`, built from the one shared prefix constant
// and the running server's own processor (see `binary_asset_arch`): the exact file to install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "BinaryAssetType")]
pub struct BinaryAsset {
    pub prefix: String,
    pub arch: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "SnapshotType")]
pub struct Snapshot {
    pub version: String,
    pub install_kind: super::InstallKind,
    // ! A server whose dashboard has a public address: the notification webhook reaches the
    // local network only when the user allows it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub public_dashboard: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub binary_asset: Option<BinaryAsset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub home_assistant_slug: Option<String>,
    // ! The dashboard's interface build: a tab that loaded another one reloads, even when the version is the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub build: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub update_available: Option<AvailableUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub update_checked_at: Option<Timestamp>,
    // ! Due 48 h after the first start, until the window is closed once.
    pub star_prompt: bool,
    // ! The version run before an update, until its « What's new » window is seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub whats_new_since: Option<String>,
    pub accounts: Vec<AccountSnapshot>,
    pub catalog: CatalogView,
    pub badges: BadgeCatalogView,
    pub settings: GlobalSettings,
    // ! Derived from `settings.history_retention`, so the UI never computes
    // its own day count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub history_retention_days: Option<u32>,
    // ! Computed server-side from `settings.quiet_window` and `settings.time_zone`,
    // so a clock that drifted in the browser never disagrees with it.
    #[serde(default)]
    pub quiet_window_active: bool,
    pub vault: VaultStatus,
    pub recent_events: Vec<MinerEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub login: Option<LoginFlowView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub import: Option<ImportTokensFlowView>,
    // ! The core's own limits, so the UI shows and checks them without a copy.
    pub limits: CoreLimits,
    // ! The channel « Support DropsAlerts » watches, kept in every points list but its own
    // account's (`support_channel_id`).
    pub support_channel: String,
    pub support_channel_id: String,
    pub support_reward: SupportReward,
    pub steam: SteamView,
    // ! Built from `AccountSettings::default()`, see
    // `AccountSettingsPatch::defaults()`.
    pub import_default_patch: AccountSettingsPatch,
    // ! What a channel the user adds starts with, built from
    // `StreamerSettings::default()` so the UI keeps no copy of it.
    pub new_streamer: StreamerSettings,
    // ! A strategy as it is made, before its settings are chosen: virtual, without a name or an id.
    pub new_strategy: miner_kit::predictions::strategies::BetStrategy,
    pub site_account: AccountView,
    // ! The product site every link of the dashboard is built from
    // (`account::site_address`): the real one, or a test site on this machine.
    pub site_url: String,
}

impl AccountSnapshot {
    // ! A clip or a replay saving a streak is watched too, though no slot is taken.
    pub fn farming(&self) -> Farming {
        let saving = self
            .streamers
            .iter()
            .filter_map(|streamer| streamer.streak_save)
            .any(StreakSave::watching);

        if saving {
            Farming::Active
        } else {
            self.status.farming()
        }
    }
}

impl Snapshot {
    // ! The busiest account's.
    pub fn farming(&self) -> Farming {
        self.accounts
            .iter()
            .map(AccountSnapshot::farming)
            .max()
            .unwrap_or_default()
    }

    // ! The proxies' and notification targets' credentials, and a pending
    // ttv-alerts.com sign-in code (whoever enters it first links the miner
    // to their own account), stay with the readers allowed to change the
    // settings (`settings:write`): a narrower local API token gets them blank.
    pub fn hide_secrets(&mut self) {
        self.settings.hide_secrets();
        self.site_account.sign_in = None;

        for account in &mut self.accounts {
            account.settings.proxy.clear();
        }
    }

    // ! A pending sign-in's device code lets whoever enters it on twitch.tv
    // add that Twitch account to the miner: only a reader allowed to add
    // accounts (`accounts:write`) ever sees it.
    pub fn hide_login_flow(&mut self) {
        self.login = None;
        self.import = None;
    }

    // ! The journal entries the snapshot carries: `logs:read` only, like the
    // journal itself.
    pub fn hide_journal(&mut self) {
        self.recent_events.clear();
    }
}

pub use miner_kit::account::link::{AccountConnection, AccountProfile, AccountSignInStatus};

pub type AccountSignIn = miner_kit::account::link::AccountSignIn<ErrorCode>;
pub type AccountView = miner_kit::account::link::AccountView<ErrorCode>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CoreLimitsType")]
pub struct CoreLimits {
    pub token_import_max: u32,
    pub token_line_max_chars: u32,
    // ! What the exported file says it is, with the sign-ins (`accounts_file_version`) or without.
    pub accounts_file_kind: std::borrow::Cow<'static, str>,
    pub accounts_file_version: u32,
    pub accounts_file_max_bytes: u32,
    pub accounts_file_password_min_chars: u32,
    pub channels_lookup_max: u32,
    pub search_min_chars: u32,
    pub passphrase_min_chars: u32,
    pub spam_burst_max: u32,
    pub spam_delay_min_ms: u32,
    pub spam_delay_max_ms: u32,
    pub spam_redeem_text_max_chars: u32,
    pub requests_bucket_minutes: u32,
    pub max_watched_channels: u32,
    pub channel_break_minutes: u32,
    // ! The most lines a bug report holds, per source: the logs, the requests.
    pub report_lines_max: u32,
    pub bet_percentage_min: u32,
    pub bet_percentage_max: u32,
    pub bet_points_min: u32,
    pub bet_points_max: u32,
    pub bet_delay_seconds_min: u32,
    pub bet_delay_seconds_max: u32,
    pub bet_timing_percent_min: u32,
    pub bet_timing_percent_max: u32,
    pub bet_gap_percent_min: u32,
    pub bet_gap_percent_max: u32,
    pub bet_min_bettors_min: u32,
    pub bet_min_bettors_max: u32,
    pub bet_min_odds_min_hundredths: u32,
    pub bet_min_odds_max: u32,
    pub bet_loss_limit_min: u32,
    pub bet_loss_limit_default: u32,
    pub bet_min_odds_default_hundredths: u32,
    pub bet_elapsed_seconds_max: u32,
    pub bet_title_max_length: u32,
    pub bet_rules_max: u32,
    pub bet_rule_stake_min_tenths: u32,
    pub bet_rule_stake_max: u32,
    pub bet_rule_chance_min: u32,
    pub bet_rule_chance_max: u32,
    pub bet_stake_min: u32,
    pub virtual_strategies_max: u32,
    pub strategy_name_max_length: u32,
    pub virtual_balance_min: u32,
    pub virtual_balance_max: u32,
    pub virtual_balance_default: u32,
    pub nickname_max_length: u32,
    pub milestones_max: u32,
    pub milestone_points_max: u32,
    pub milestone_streak_max: u32,
    #[ts(as = "Vec<crate::config::ProxyScheme>")]
    pub proxy_schemes: [crate::config::ProxyScheme; 6],
    #[ts(as = "Vec<u16>")]
    pub interface_scales: [u16; miner_kit::interface_scale::INTERFACE_SCALES.len()],
    pub interface_scale_default: u16,
    pub notify_template_max_chars: u32,
    pub ntfy_topic_max_chars: u32,
    pub drop_milestones_max: u32,
    pub drop_ready_reminder_hours: u32,
    pub notify_preview_samples_max: u32,
    pub snapshot_push_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SupportRewardType")]
pub struct SupportReward {
    pub title: String,
    pub cost: i64,
    pub days: u32,
    pub servers: u32,
}

impl SupportReward {
    pub fn current() -> Self {
        Self {
            title: crate::config::SUPPORT_REWARD_TITLE.to_owned(),
            cost: crate::config::SUPPORT_REWARD_COST,
            days: crate::config::SUPPORT_REWARD_DAYS,
            servers: crate::config::SUPPORT_REWARD_SERVERS,
        }
    }
}

impl CoreLimits {
    pub const CURRENT: Self = Self {
        token_import_max: crate::api::TOKENS_IMPORT_MAX as u32,
        token_line_max_chars: crate::api::TOKEN_LINE_MAX_CHARS as u32,
        accounts_file_kind: std::borrow::Cow::Borrowed(crate::miner::manager::ACCOUNTS_FILE_KIND),
        accounts_file_version: miner_kit::accounts_file::VERSION,
        accounts_file_max_bytes: miner_kit::accounts_file::MAX_BYTES as u32,
        accounts_file_password_min_chars: miner_kit::accounts_file::PASSWORD_MIN_CHARS as u32,
        channels_lookup_max: crate::api::CHANNELS_LOOKUP_MAX as u32,
        search_min_chars: crate::miner::manager::SEARCH_MIN_CHARS as u32,
        passphrase_min_chars: crate::miner::manager::PASSPHRASE_MIN_CHARS as u32,
        spam_burst_max: crate::spam::BURST_MAX,
        spam_delay_min_ms: crate::config::SPAM_DELAY_MIN_MS,
        spam_delay_max_ms: crate::config::SPAM_DELAY_MAX_MS,
        spam_redeem_text_max_chars: crate::spam::REDEEM_TEXT_MAX_CHARS as u32,
        requests_bucket_minutes: crate::requests::BUCKET_MINUTES as u32,
        max_watched_channels: crate::config::MAX_WATCHED_CHANNELS as u32,
        channel_break_minutes: miner_kit::channel_breaks::CHANNEL_BREAK_MINUTES,
        report_lines_max: miner_kit::requests::REPORT_MAX as u32,
        bet_percentage_min: *crate::config::BET_PERCENTAGE.start() as u32,
        bet_percentage_max: *crate::config::BET_PERCENTAGE.end() as u32,
        bet_points_min: crate::config::BET_POINTS_MIN,
        bet_points_max: miner_kit::predictions::MAX_PREDICTION_POINTS as u32,
        bet_delay_seconds_min: *crate::config::BET_DELAY_SECONDS.start(),
        bet_delay_seconds_max: *crate::config::BET_DELAY_SECONDS.end(),
        bet_timing_percent_min: *crate::config::BET_TIMING_PERCENT.start() as u32,
        bet_timing_percent_max: *crate::config::BET_TIMING_PERCENT.end() as u32,
        bet_gap_percent_min: *crate::config::BET_GAP_PERCENT.start() as u32,
        bet_gap_percent_max: *crate::config::BET_GAP_PERCENT.end() as u32,
        bet_min_bettors_min: *crate::config::BET_MIN_BETTORS.start(),
        bet_min_bettors_max: *crate::config::BET_MIN_BETTORS.end(),
        bet_min_odds_min_hundredths: (*miner_kit::predictions::BET_MIN_ODDS.start() * 100.0 + 0.5)
            as u32,
        bet_min_odds_max: *miner_kit::predictions::BET_MIN_ODDS.end() as u32,
        bet_loss_limit_min: miner_kit::predictions::BET_LOSS_LIMIT_MIN,
        bet_loss_limit_default: miner_kit::predictions::BET_LOSS_LIMIT_DEFAULT,
        bet_min_odds_default_hundredths: (miner_kit::predictions::BET_MIN_ODDS_DEFAULT * 100.0
            + 0.5) as u32,
        bet_elapsed_seconds_max: miner_kit::predictions::BET_ELAPSED_SECONDS_MAX,
        bet_title_max_length: miner_kit::predictions::BET_TITLE_MAX_LENGTH as u32,
        bet_rules_max: miner_kit::predictions::BET_RULES_MAX as u32,
        bet_rule_stake_min_tenths: (*miner_kit::predictions::BET_RULE_STAKE.start() * 10.0 + 0.5)
            as u32,
        bet_rule_stake_max: *miner_kit::predictions::BET_RULE_STAKE.end() as u32,
        bet_rule_chance_min: *miner_kit::predictions::BET_RULE_CHANCE.start() as u32,
        bet_rule_chance_max: *miner_kit::predictions::BET_RULE_CHANCE.end() as u32,
        bet_stake_min: miner_kit::predictions::MIN_PREDICTION_POINTS as u32,
        virtual_strategies_max: miner_kit::predictions::VIRTUAL_STRATEGIES_MAX as u32,
        strategy_name_max_length: miner_kit::predictions::STRATEGY_NAME_MAX_LENGTH as u32,
        virtual_balance_min: miner_kit::predictions::VIRTUAL_BALANCE_MIN,
        virtual_balance_max: miner_kit::predictions::VIRTUAL_BALANCE_MAX,
        virtual_balance_default: miner_kit::predictions::VIRTUAL_BALANCE_DEFAULT,
        nickname_max_length: miner_kit::nickname::NICKNAME_MAX_LENGTH as u32,
        milestones_max: crate::config::MILESTONES_MAX as u32,
        milestone_points_max: *crate::config::MILESTONE_POINTS.end(),
        milestone_streak_max: *crate::config::MILESTONE_STREAK.end(),
        proxy_schemes: crate::config::ProxyScheme::ALL,
        interface_scales: miner_kit::interface_scale::INTERFACE_SCALES,
        interface_scale_default: miner_kit::interface_scale::DEFAULT_INTERFACE_SCALE,
        ntfy_topic_max_chars: miner_kit::notifications::NTFY_TOPIC_MAX_CHARS as u32,
        notify_template_max_chars: miner_kit::notifications::format::TEMPLATE_MAX_CHARS as u32,
        drop_milestones_max: miner_kit::notifications::format::MILESTONES_MAX as u32,
        drop_ready_reminder_hours: miner_kit::ready_drops::REMINDER_HOURS,
        notify_preview_samples_max: miner_kit::notifications::PREVIEW_SAMPLES_MAX as u32,
        snapshot_push_ms: crate::api::SNAPSHOT_PUSH_DEBOUNCE_MS as u32,
    };
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "LoginFlowViewType")]
pub struct LoginFlowView {
    pub flow_id: String,
    pub user_code: String,
    pub verification_uri: String,
    pub issued_at: Timestamp,
    pub expires_at: Timestamp,
    pub status: LoginFlowStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub refreshed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LoginFlowStatus {
    Pending,
    Completed,
    Expired,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "TokenCheckType")]
pub struct TokenCheck {
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub already_added: bool,
    pub persona: ClientPersona,
    pub scopes_ok: bool,
}

// ! Followed through the snapshot like `LoginFlowView`: the commit step runs
// as a cancellable background job, not a single blocking request, so a long
// list or a lock mid-import never leaves the UI with no way to know where it stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ImportTokensFlowViewType")]
pub struct ImportTokensFlowView {
    pub flow_id: String,
    pub lines: Vec<ImportTokenOutcome>,
    pub status: ImportTokensFlowStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ImportTokensFlowStatus {
    Running,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "ImportTokenOutcomeType")]
pub enum ImportTokenOutcome {
    Pending,
    Checking,
    Imported {
        account_id: String,
        #[serde(default)]
        refreshed: bool,
    },
    // ! Added from an accounts file whose sign-in had ended: everything but that is there.
    SignInAgain {
        account_id: String,
    },
    Failed {
        problem: ErrorCode,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ImportTokenOutcomeKind {
    Pending,
    Checking,
    Imported,
    SignInAgain,
    Failed,
}

impl ImportTokenOutcome {
    pub fn kind(&self) -> ImportTokenOutcomeKind {
        match self {
            Self::Pending => ImportTokenOutcomeKind::Pending,
            Self::Checking => ImportTokenOutcomeKind::Checking,
            Self::Imported { .. } => ImportTokenOutcomeKind::Imported,
            Self::SignInAgain { .. } => ImportTokenOutcomeKind::SignInAgain,
            Self::Failed { .. } => ImportTokenOutcomeKind::Failed,
        }
    }
}
