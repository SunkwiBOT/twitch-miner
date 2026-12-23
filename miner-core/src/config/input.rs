use super::*;

use crate::scheduler::SlotPurposeKind;
use miner_kit::follow_sync::FollowSyncInterval;
use serde::{Deserialize, Deserializer};

pub use miner_kit::notifications::{DiscordSettings, TelegramSettings, WebhookSettings};
use miner_kit::notifications::{MilestoneStep, NotificationMode};

// ! The stored settings stay lenient (`serde(default)`): a build reads what
// another one wrote. The API takes the exact shape, so a misspelt or missing key
// is refused instead of silently resetting a setting.
macro_rules! strict_input {
    ($input:ident => $stored:ident { $($field:ident: $ty:ty),+ $(,)? }) => {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct $input {
            $($field: $ty),+
        }

        impl From<$input> for $stored {
            fn from(input: $input) -> Self {
                Self {
                    $($field: input.$field.into()),+
                }
            }
        }
    };
}

strict_input!(FarmMastersInput => FarmMasters {
    drops: bool,
    badges: bool,
});

strict_input!(FarmSettingsInput => FarmSettings {
    masters: FarmMastersInput,
    rows: Vec<FarmRow>,
    sort: FarmSort,
    campaign_order: Vec<String>,
    pinned_campaign_ids: Vec<String>,
    priority_categories: Vec<CategoryEntry>,
    skip_unfinishable: bool,
});

strict_input!(DropsSettingsInput => DropsSettings {
    auto_claim: bool,
    bonus_chests: BonusChests,
    streamers_first: bool,
});

strict_input!(BadgeSettingsInput => BadgeSettings {
    evolutions: bool,
});

strict_input!(ExclusionSidesInput => ExclusionSides {
    drops: bool,
    badges: bool,
    channel_points: bool,
});

strict_input!(ExcludedCategoryInput => ExcludedCategory {
    category: CategoryEntry,
    sides: ExclusionSidesInput,
});

strict_input!(ExcludedWordInput => ExcludedWord {
    word: String,
    sides: ExclusionSidesInput,
});

strict_input!(IgnoredEntryInput => IgnoredEntry {
    kind: IgnoredKind,
    id: String,
    campaign_id: Option<String>,
    name: Option<String>,
    category: Option<CategoryEntry>,
    sides: ExclusionSidesInput,
});

#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct ListInput<T>(Vec<T>);

impl<T: Into<U>, U> From<ListInput<T>> for Vec<U> {
    fn from(input: ListInput<T>) -> Self {
        input.0.into_iter().map(Into::into).collect()
    }
}

// ! An order from before a rule existed (a settings file exported then) takes it as stored ones do.
#[derive(Deserialize)]
#[serde(transparent)]
struct RuleOrderInput(
    #[serde(deserialize_with = "super::account::complete_rules")] Vec<PointsRule>,
);

impl From<RuleOrderInput> for Vec<PointsRule> {
    fn from(input: RuleOrderInput) -> Self {
        input.0
    }
}

strict_input!(ExclusionsInput => Exclusions {
    ignored: ListInput<IgnoredEntryInput>,
    categories: ListInput<ExcludedCategoryInput>,
    words: ListInput<ExcludedWordInput>,
});

strict_input!(PredictionSettingsInput => PredictionSettings {
    enabled: bool,
    strategy: Strategy,
    percentage: u8,
    max_points: u32,
    min_points: u32,
    timing: BetTiming,
    delay_seconds: u32,
    timing_percent: u8,
    stealth: bool,
    percentage_gap: u8,
    min_bettors: u32,
    filter: Option<BetFilter>,
});

strict_input!(StreamerSettingsInput => StreamerSettings {
    login: String,
    enabled: bool,
    claim_bonus: bool,
    follow_raids: bool,
    claim_moments: bool,
    watch_streak: bool,
    community_goals: bool,
    chat: ChatPresence,
    predictions: PredictionSettingsInput,
    milestones: Vec<Milestone>,
});

strict_input!(FollowsSettingsInput => FollowsSettings {
    enabled: bool,
    claim_bonus: bool,
    follow_raids: bool,
    claim_moments: bool,
});

strict_input!(FollowSyncOptionsInput => FollowSyncOptions {
    claim_bonus: bool,
    follow_raids: bool,
    claim_moments: bool,
    watch_streak: bool,
    community_goals: bool,
    chat: ChatPresence,
    predictions: PredictionSettingsInput,
});

strict_input!(FollowSyncSettingsInput => FollowSyncSettings {
    enabled: bool,
    interval: FollowSyncInterval,
    options: FollowSyncOptionsInput,
    revision: u32,
});

strict_input!(ChannelPointsSettingsInput => ChannelPointsSettings {
    enabled: bool,
    streamers: ListInput<StreamerSettingsInput>,
    rule_order: RuleOrderInput,
    streak_priority: bool,
    goal_priority: bool,
    subscriber_priority: bool,
    prediction_history: bool,
    follows: FollowsSettingsInput,
    follow_sync: FollowSyncSettingsInput,
    support_redeem: bool,
});

// ! `paused_until` and `dismissed_notices` are deliberately absent: only `Manager::pause_account`,
// `pause_all_accounts` and `dismiss_notice` may set them (see `set_account_settings`, which keeps
// the stored values no matter what a settings save sends).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AccountSettingsInput {
    enabled: bool,
    farm: FarmSettingsInput,
    drops: DropsSettingsInput,
    badges: BadgeSettingsInput,
    channel_points: ChannelPointsSettingsInput,
    exclusions: ExclusionsInput,
    steam_links: Vec<String>,
    slots_mode: SlotsMode,
    single_priority: Vec<SlotPurposeKind>,
    proxy: String,
    sync_account: bool,
}

strict_input!(DiscordSettingsInput => DiscordSettings {
    enabled: bool,
    webhook_url: String,
    identity: bool,
});

strict_input!(TelegramSettingsInput => TelegramSettings {
    enabled: bool,
    bot_token: String,
    chat_id: String,
});

strict_input!(WebhookSettingsInput => WebhookSettings {
    enabled: bool,
    url: String,
    authorization: String,
    allow_local: bool,
});

strict_input!(NotificationEventsInput => NotificationEvents {
    drop_claimed: bool,
    drop_ready: bool,
    drop_progress: bool,
    campaign_set_aside: bool,
    drop_unlinked: bool,
    campaign_unlinked: bool,
    owned_unfinishable: bool,
    bonus_claimed: bool,
    prediction_placed: bool,
    prediction_result: bool,
    stream_online: bool,
    stream_offline: bool,
    raid: bool,
    moment: bool,
    chat_mention: bool,
    session_expired: bool,
    errors: bool,
    update_available: bool,
});

strict_input!(NotificationFormatInput => NotificationFormat {
    mode: NotificationMode,
    show_image: bool,
    templates: std::collections::BTreeMap<String, String>,
});

strict_input!(DropMilestonesInput => DropMilestones {
    step: MilestoneStep,
    custom: Vec<u8>,
});

strict_input!(SiteNotificationSettingsInput => SiteNotificationSettings {
    badge_obtained: bool,
    campaign_finished: bool,
    action_needed: bool,
    points_gain: bool,
    prediction_started: bool,
    prediction_ended: bool,
    prediction_won: bool,
    prediction_lost: bool,
});

strict_input!(NotificationSettingsInput => NotificationSettings {
    discord: DiscordSettingsInput,
    telegram: TelegramSettingsInput,
    webhook: WebhookSettingsInput,
    system: bool,
    system_update: bool,
    browser: bool,
    events: NotificationEventsInput,
    site: SiteNotificationSettingsInput,
    language: String,
    format: NotificationFormatInput,
    drop_ready: DropReadyNotice,
    drop_milestones: DropMilestonesInput,
    muted_accounts: Vec<String>,
});

strict_input!(SpamPointsSettingsInput => SpamPointsSettings {
    show_disabled: bool,
    show_out_of_stock: bool,
    delay_ms: u32,
});

strict_input!(QuietWindowSettingsInput => QuietWindowSettings {
    enabled: bool,
    start_minutes: u16,
    end_minutes: u16,
    time_zone: String,
});

strict_input!(SteamSettingsInput => SteamSettings {
    api_key: String,
    steam_id: String,
});

strict_input!(LocalApiSettingsInput => LocalApiSettings {
    enabled: bool,
    port: u16,
    reach: LocalApiReach,
});

strict_input!(GlobalSettingsInput => GlobalSettings {
    language: String,
    default_proxy: String,
    account_proxy: String,
    notifications: NotificationSettingsInput,
    close_action: CloseAction,
    start_minimized: bool,
    interface_scale: u16,
    update_interval: UpdateInterval,
    auto_lock: AutoLock,
    theme: Theme,
    time_zone: String,
    date_format: DateFormat,
    clock_format: ClockFormat,
    history_retention: HistoryRetention,
    spam_points: SpamPointsSettingsInput,
    quiet_window: QuietWindowSettingsInput,
    steam: SteamSettingsInput,
    local_api: LocalApiSettingsInput,
});

pub fn strict_account_settings<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<AccountSettings, D::Error> {
    AccountSettingsInput::deserialize(deserializer).map(Into::into)
}

pub fn strict_global_settings<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<GlobalSettings, D::Error> {
    GlobalSettingsInput::deserialize(deserializer).map(Into::into)
}

impl From<AccountSettingsInput> for AccountSettings {
    fn from(input: AccountSettingsInput) -> Self {
        Self {
            enabled: input.enabled,
            farm: input.farm.into(),
            drops: input.drops.into(),
            badges: input.badges.into(),
            channel_points: input.channel_points.into(),
            exclusions: input.exclusions.into(),
            steam_links: input.steam_links,
            slots_mode: input.slots_mode,
            single_priority: input.single_priority,
            proxy: input.proxy,
            sync_account: input.sync_account,
            paused_until: None,
            dismissed_notices: std::collections::BTreeSet::new(),
        }
    }
}
