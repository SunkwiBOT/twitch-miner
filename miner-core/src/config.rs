use std::ops::RangeInclusive;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::domain::BenefitKind;
use crate::error::{Error, Result};
use crate::predictions::MAX_PREDICTION_POINTS;

// ! Twitch credits at most two channels per account at a time.
pub const MAX_WATCHED_CHANNELS: u8 = 2;
const SLOTS: RangeInclusive<u8> = 1..=MAX_WATCHED_CHANNELS;
pub const BET_PERCENTAGE: RangeInclusive<u8> = 1..=100;
pub const BET_TIMING_PERCENT: RangeInclusive<u8> = 1..=99;
pub const BET_GAP_PERCENT: RangeInclusive<u8> = 0..=100;
pub const BET_MIN_BETTORS: RangeInclusive<u32> = 0..=100_000;
// ! A bet placed at the very close reaches Twitch once betting has closed.
pub const BET_DELAY_SECONDS: RangeInclusive<u32> = 2..=300;
pub const BET_POINTS_MIN: u32 = 1;
const TEXT_MAX_CHARS: usize = 2048;
const TIME_ZONE_MAX_CHARS: usize = 64;
pub const SPAM_DELAY_MIN_MS: u32 = 0;
pub const SPAM_DELAY_MAX_MS: u32 = 5_000;
const MINUTES_IN_DAY_MAX: u16 = 1439;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(repr(enum = name))]
pub enum ProxyScheme {
    Http,
    Https,
    Socks4,
    Socks4a,
    Socks5,
    Socks5h,
}

impl ProxyScheme {
    pub const ALL: [Self; 6] = [
        Self::Socks5h,
        Self::Socks5,
        Self::Socks4a,
        Self::Socks4,
        Self::Http,
        Self::Https,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
            Self::Socks4 => "socks4",
            Self::Socks4a => "socks4a",
            Self::Socks5 => "socks5",
            Self::Socks5h => "socks5h",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum Mode {
    #[default]
    Auto,
    Drops,
    Points,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum DropsScope {
    LinkedOnly,
    #[default]
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum DropsOrder {
    #[default]
    EndingSoonest,
    LowestRemaining,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum MiningLaneKind {
    PriorityGames,
    Badges,
    OtherCampaigns,
}

impl MiningLaneKind {
    pub const ALL: [Self; 3] = [Self::PriorityGames, Self::Badges, Self::OtherCampaigns];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "MiningLaneType")]
pub struct MiningLane {
    pub kind: MiningLaneKind,
    pub enabled: bool,
}

pub fn default_mining_order() -> Vec<MiningLane> {
    MiningLaneKind::ALL
        .into_iter()
        .map(|kind| MiningLane {
            kind,
            enabled: true,
        })
        .collect()
}

// ! An entry remembers the Twitch category id and image from search so the
// scheduler can match by id and the interface can show art even without a
// running campaign; a legacy stored list of plain names still deserializes,
// with no id or image, to be completed from the catalogue (see `catalog.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(rename = "GameEntryType")]
pub struct GameEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub id: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub box_art_url: Option<String>,
}

impl From<&str> for GameEntry {
    fn from(name: &str) -> Self {
        GameEntry {
            id: None,
            name: name.to_owned(),
            box_art_url: None,
        }
    }
}

impl GameEntry {
    fn listed_id(&self) -> Option<&str> {
        self.id.as_deref().filter(|id| !id.is_empty())
    }

    // ! Two ids tell two categories apart; an entry with no id is matched by its name.
    fn same_category(&self, other: &Self) -> bool {
        match (self.listed_id(), other.listed_id()) {
            (Some(a), Some(b)) => a == b,
            _ => self.name.trim().eq_ignore_ascii_case(other.name.trim()),
        }
    }
}

// ! A list never holds the same category twice: the first entry stays where it is, and takes the
// id and image of a later duplicate when it has none.
pub fn dedup_game_entries(entries: &mut Vec<GameEntry>) {
    let mut kept: Vec<GameEntry> = Vec::new();

    for entry in entries.drain(..) {
        match kept.iter_mut().find(|known| known.same_category(&entry)) {
            Some(known) if known.listed_id().is_none() && entry.listed_id().is_some() => {
                *known = entry;
            }
            Some(_) => {}
            None => kept.push(entry),
        }
    }

    *entries = kept;
}

impl<'de> Deserialize<'de> for GameEntry {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Entry {
            #[serde(default)]
            id: Option<String>,
            name: String,
            #[serde(default)]
            box_art_url: Option<String>,
        }

        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Name(String),
            Entry(Entry),
        }

        Ok(match Repr::deserialize(deserializer)? {
            Repr::Name(name) => GameEntry {
                id: None,
                name,
                box_art_url: None,
            },
            Repr::Entry(Entry {
                id,
                name,
                box_art_url,
            }) => GameEntry {
                id,
                name,
                box_art_url,
            },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "DropsSettingsType")]
pub struct DropsSettings {
    pub scope: DropsScope,
    pub mining_order: Vec<MiningLane>,
    pub campaign_order: Vec<String>,
    pub priority_games: Vec<GameEntry>,
    pub linked_first: bool,
    pub order: DropsOrder,
    pub exclude_games: Vec<GameEntry>,
    pub exclude_names: Vec<String>,
    pub exclude_campaign_ids: Vec<String>,
    pub exclude_drop_ids: Vec<String>,
    pub selection_only: bool,
    pub selected_campaign_ids: Vec<String>,
    pub auto_claim: bool,
    pub skip_unfinishable: bool,
    pub mine_points: bool,
    pub points_followed_only: bool,
    pub streamers_first: bool,
    // ! The reward kind a multi-drop campaign's next drop is picked by,
    // before the fewest minutes left: a badge, an emote, an in-game item, or
    // anything else, each exactly once.
    pub reward_priority: Vec<BenefitKind>,
}

impl Default for DropsSettings {
    fn default() -> Self {
        Self {
            scope: DropsScope::default(),
            mining_order: default_mining_order(),
            campaign_order: Vec::new(),
            priority_games: Vec::new(),
            linked_first: true,
            order: DropsOrder::default(),
            exclude_games: Vec::new(),
            exclude_names: Vec::new(),
            exclude_campaign_ids: Vec::new(),
            exclude_drop_ids: Vec::new(),
            selection_only: false,
            selected_campaign_ids: Vec::new(),
            auto_claim: false,
            skip_unfinishable: true,
            mine_points: true,
            points_followed_only: false,
            streamers_first: true,
            reward_priority: BenefitKind::ALL.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "BadgeSettingsType")]
pub struct BadgeSettings {
    pub scope: DropsScope,
    pub linked_first: bool,
    pub order: DropsOrder,
    pub exclude_games: Vec<GameEntry>,
    pub exclude_names: Vec<String>,
    pub selection_only: bool,
    pub evolutions: bool,
}

impl Default for BadgeSettings {
    fn default() -> Self {
        Self {
            scope: DropsScope::default(),
            linked_first: true,
            order: DropsOrder::default(),
            exclude_games: Vec::new(),
            exclude_names: Vec::new(),
            selection_only: false,
            evolutions: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum Strategy {
    #[default]
    Smart,
    MostVoted,
    HighOdds,
    Percentage,
    SmartMoney,
    Number1,
    Number2,
    Number3,
    Number4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum FilterBy {
    TotalUsers,
    TotalPoints,
    Odds,
    OddsPercentage,
    PercentageUsers,
    DecisionUsers,
    DecisionPoints,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum FilterOp {
    Gt,
    Lt,
    Gte,
    Lte,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "BetFilterType")]
pub struct BetFilter {
    pub by: FilterBy,
    pub op: FilterOp,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum BetTiming {
    AtOpen,
    #[default]
    BeforeClose,
    Percent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "PredictionSettingsType")]
pub struct PredictionSettings {
    pub enabled: bool,
    pub strategy: Strategy,
    pub percentage: u8,
    pub max_points: u32,
    pub min_points: u32,
    pub timing: BetTiming,
    pub delay_seconds: u32,
    pub timing_percent: u8,
    pub stealth: bool,
    pub percentage_gap: u8,
    pub min_bettors: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub filter: Option<BetFilter>,
}

impl Default for PredictionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            strategy: Strategy::Smart,
            percentage: 5,
            max_points: 50_000,
            min_points: 10,
            timing: BetTiming::BeforeClose,
            delay_seconds: 6,
            timing_percent: 80,
            stealth: false,
            percentage_gap: 20,
            min_bettors: 20,
            filter: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ChatPresence {
    Never,
    #[default]
    Online,
    Offline,
    Always,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "StreamerSettingsType")]
pub struct StreamerSettings {
    pub login: String,
    pub enabled: bool,
    pub claim_bonus: bool,
    pub follow_raids: bool,
    pub claim_moments: bool,
    pub watch_streak: bool,
    pub community_goals: bool,
    pub chat: ChatPresence,
    pub predictions: PredictionSettings,
}

impl Default for StreamerSettings {
    fn default() -> Self {
        Self {
            login: String::new(),
            enabled: true,
            claim_bonus: true,
            follow_raids: true,
            claim_moments: true,
            watch_streak: true,
            community_goals: false,
            chat: ChatPresence::default(),
            predictions: PredictionSettings::default(),
        }
    }
}

impl StreamerSettings {
    pub fn new(login: impl Into<String>) -> Self {
        Self {
            login: login.into(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "PointsSettingsType")]
pub struct PointsSettings {
    pub streamers: Vec<StreamerSettings>,
    pub streak_priority: bool,
    pub subscriber_priority: bool,
    // ! While a Drop is mined, leave out a points channel whose stream carries another campaign
    // or quest the account can still earn, so it never competes for the Drops session.
    pub skip_drops_streams: bool,
    // ! Every prediction this account sees, bet on or not, kept for its export
    // as long as `history_retention` keeps the journal.
    pub prediction_history: bool,
    pub streamer_defaults: StreamerSettings,
}

impl Default for PointsSettings {
    fn default() -> Self {
        Self {
            streamers: Vec::new(),
            streak_priority: true,
            subscriber_priority: true,
            skip_drops_streams: true,
            prediction_history: false,
            streamer_defaults: StreamerSettings::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "AccountSettingsType")]
pub struct AccountSettings {
    pub enabled: bool,
    pub mode: Mode,
    pub drops: DropsSettings,
    pub badges: BadgeSettings,
    pub points: PointsSettings,
    pub slots: u8,
    pub proxy: String,
    // ! A timed pause: cleared automatically once past, by hand on resume, or
    // replaced by a new one. Independent from `enabled`, the manual switch
    // that "until I resume" turns off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused_until: Option<DateTime<Utc>>,
}

impl Default for AccountSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: Mode::Auto,
            drops: DropsSettings::default(),
            badges: BadgeSettings::default(),
            points: PointsSettings::default(),
            slots: MAX_WATCHED_CHANNELS,
            proxy: String::new(),
            paused_until: None,
        }
    }
}

impl AccountSettings {
    pub fn slots(&self) -> usize {
        self.slots.clamp(*SLOTS.start(), *SLOTS.end()) as usize
    }

    // ! The inverse of `AccountSettingsPatch::apply`: the field a patch
    // covers, taken out of a full settings value.
    pub fn into_patch(self) -> AccountSettingsPatch {
        AccountSettingsPatch { proxy: self.proxy }
    }

    pub fn validate(&self) -> Result<()> {
        within("slots", self.slots, &SLOTS)?;
        short("proxy", &self.proxy)?;

        let drops = &self.drops;

        validate_mining_order(&drops.mining_order)?;

        if drops.reward_priority.len() != BenefitKind::ALL.len()
            || BenefitKind::ALL
                .iter()
                .any(|kind| !drops.reward_priority.iter().any(|k| k == kind))
        {
            return Err(Error::InvalidRequest(
                "reward_priority must hold each kind once".into(),
            ));
        }

        for (name, list) in [
            ("campaign_order", &drops.campaign_order),
            ("exclude_names", &drops.exclude_names),
            ("exclude_campaign_ids", &drops.exclude_campaign_ids),
            ("exclude_drop_ids", &drops.exclude_drop_ids),
            ("selected_campaign_ids", &drops.selected_campaign_ids),
            ("badges.exclude_names", &self.badges.exclude_names),
        ] {
            list.iter().try_for_each(|entry| short(name, entry))?;
        }

        for (name, list) in [
            ("priority_games", &drops.priority_games),
            ("exclude_games", &drops.exclude_games),
            ("badges.exclude_games", &self.badges.exclude_games),
        ] {
            list.iter()
                .try_for_each(|entry| short_game_entry(name, entry))?;
        }

        self.points
            .streamers
            .iter()
            .chain(std::iter::once(&self.points.streamer_defaults))
            .try_for_each(|streamer| {
                short("login", &streamer.login)?;
                streamer.predictions.validate()
            })
    }
}

// ! Every lane kind must appear exactly once: dropping or duplicating one
// would silently stop mining it or run it twice.
fn validate_mining_order(mining_order: &[MiningLane]) -> Result<()> {
    if mining_order.len() != MiningLaneKind::ALL.len()
        || MiningLaneKind::ALL
            .iter()
            .any(|kind| !mining_order.iter().any(|lane| lane.kind == *kind))
    {
        return Err(Error::InvalidRequest(
            "mining_order must hold each lane once".into(),
        ));
    }

    Ok(())
}

// ! What the bulk token-import settings step edits, applied over
// `AccountSettings::default()` for a new account or over an existing one's
// stored settings when the import is asked to overwrite them: every other
// field (mode, mining order, slots, streamers, drop filters, badges…) is
// never touched by a batch — the token-import setup wizard that runs after
// the import applies those through `saveAccountSettings` like any other
// account, never through this patch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "AccountSettingsPatchType")]
pub struct AccountSettingsPatch {
    pub proxy: String,
}

impl AccountSettingsPatch {
    pub fn validate(&self) -> Result<()> {
        short("proxy", &self.proxy)
    }

    // ! Lets the bulk-import settings step start from the backend's own
    // defaults instead of a hand-copied mirror that could drift from them.
    pub fn defaults() -> Self {
        AccountSettings::default().into_patch()
    }

    pub fn apply(self, mut base: AccountSettings) -> AccountSettings {
        base.proxy = self.proxy;
        base
    }
}

impl PredictionSettings {
    fn validate(&self) -> Result<()> {
        within("percentage", self.percentage, &BET_PERCENTAGE)?;
        within("timing_percent", self.timing_percent, &BET_TIMING_PERCENT)?;
        within("percentage_gap", self.percentage_gap, &BET_GAP_PERCENT)?;
        within("min_bettors", self.min_bettors, &BET_MIN_BETTORS)?;
        within("delay_seconds", self.delay_seconds, &BET_DELAY_SECONDS)?;
        within("min_points", self.min_points, &(BET_POINTS_MIN..=u32::MAX))?;
        within(
            "max_points",
            i64::from(self.max_points),
            &(i64::from(BET_POINTS_MIN)..=MAX_PREDICTION_POINTS),
        )?;

        match self.filter {
            Some(filter) if !filter.value.is_finite() => invalid("filter.value"),
            _ => Ok(()),
        }
    }
}

impl GlobalSettings {
    pub fn notification_language(&self) -> &str {
        if self.notifications.language == crate::i18n::AUTO {
            &self.language
        } else {
            &self.notifications.language
        }
    }

    pub fn validate(&self) -> Result<()> {
        let language = |value: &str| value == crate::i18n::AUTO || crate::i18n::is_known(value);

        if !language(&self.language) {
            return invalid("language");
        }

        if !language(&self.notifications.language) {
            return invalid("notifications.language");
        }

        let time_zone = self.time_zone.chars().count() <= TIME_ZONE_MAX_CHARS
            && self
                .time_zone
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c));

        if self.time_zone.is_empty() || !time_zone {
            return invalid("time_zone");
        }

        if crate::util::parse_time_zone(&self.quiet_window.time_zone).is_none() {
            return invalid("quiet_window.time_zone");
        }

        within(
            "spam_points.delay_ms",
            self.spam_points.delay_ms,
            &(SPAM_DELAY_MIN_MS..=SPAM_DELAY_MAX_MS),
        )?;

        within(
            "quiet_window.start_minutes",
            self.quiet_window.start_minutes,
            &(0..=MINUTES_IN_DAY_MAX),
        )?;
        within(
            "quiet_window.end_minutes",
            self.quiet_window.end_minutes,
            &(0..=MINUTES_IN_DAY_MAX),
        )?;

        let notifications = &self.notifications;

        [
            ("default_proxy", &self.default_proxy),
            ("dropsalerts_proxy", &self.dropsalerts_proxy),
            ("discord.webhook_url", &notifications.discord.webhook_url),
            ("telegram.bot_token", &notifications.telegram.bot_token),
            ("telegram.chat_id", &notifications.telegram.chat_id),
            ("webhook.url", &notifications.webhook.url),
            (
                "webhook.authorization",
                &notifications.webhook.authorization,
            ),
        ]
        .into_iter()
        .try_for_each(|(name, text)| short(name, text))
    }
}

fn invalid(field: &str) -> Result<()> {
    Err(Error::InvalidRequest(format!("{field} is out of bounds")))
}

fn within<T: PartialOrd>(field: &str, value: T, bounds: &RangeInclusive<T>) -> Result<()> {
    if bounds.contains(&value) {
        return Ok(());
    }

    invalid(field)
}

fn short(field: &str, text: &str) -> Result<()> {
    if text.chars().count() > TEXT_MAX_CHARS {
        return invalid(field);
    }

    Ok(())
}

fn short_game_entry(field: &str, entry: &GameEntry) -> Result<()> {
    short(field, &entry.name)?;

    if let Some(id) = &entry.id {
        short(field, id)?;
    }

    if let Some(box_art_url) = &entry.box_art_url {
        short(field, box_art_url)?;
    }

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "DiscordSettingsType")]
pub struct DiscordSettings {
    pub enabled: bool,
    pub webhook_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "TelegramSettingsType")]
pub struct TelegramSettings {
    pub enabled: bool,
    pub bot_token: String,
    pub chat_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "WebhookSettingsType")]
pub struct WebhookSettings {
    pub enabled: bool,
    pub url: String,
    pub authorization: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "NotificationEventsType")]
pub struct NotificationEvents {
    pub drop_claimed: bool,
    pub drop_progress: bool,
    pub campaign_set_aside: bool,
    pub bonus_claimed: bool,
    pub prediction_placed: bool,
    pub prediction_result: bool,
    pub stream_online: bool,
    pub stream_offline: bool,
    pub raid: bool,
    pub moment: bool,
    pub chat_mention: bool,
    pub session_expired: bool,
    pub errors: bool,
    pub update_available: bool,
}

impl Default for NotificationEvents {
    fn default() -> Self {
        Self {
            drop_claimed: true,
            drop_progress: false,
            campaign_set_aside: true,
            bonus_claimed: false,
            prediction_placed: true,
            prediction_result: true,
            stream_online: false,
            stream_offline: false,
            raid: false,
            moment: true,
            chat_mention: true,
            session_expired: true,
            errors: true,
            update_available: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "NotificationSettingsType")]
pub struct NotificationSettings {
    pub discord: DiscordSettings,
    pub telegram: TelegramSettings,
    pub webhook: WebhookSettings,
    pub system: bool,
    // ! A new version shows on the desktop even with `system` off: only this switch hides it.
    pub system_update: bool,
    pub events: NotificationEvents,
    // ! The server's own language is per viewer: `AUTO` here is the container's, rarely set.
    pub language: String,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            discord: DiscordSettings::default(),
            telegram: TelegramSettings::default(),
            webhook: WebhookSettings::default(),
            system: false,
            system_update: true,
            events: NotificationEvents::default(),
            language: crate::i18n::AUTO.into(),
        }
    }
}

pub const AUTO_TIME_ZONE: &str = "AUTO";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "QuietWindowSettingsType")]
pub struct QuietWindowSettings {
    pub enabled: bool,
    // ! Minutes since local midnight, in `time_zone` below.
    pub start_minutes: u16,
    pub end_minutes: u16,
    // ! A resolved IANA zone (never the `AUTO` sentinel used by
    // `GlobalSettings::time_zone`, which is a display-only preference): the
    // UI substitutes the device's zone before sending it, because the
    // published Docker image carries no tzdata and cannot resolve one
    // itself. Validated in `GlobalSettings::validate`.
    pub time_zone: String,
}

impl Default for QuietWindowSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            start_minutes: 60,
            end_minutes: 8 * 60,
            time_zone: "UTC".into(),
        }
    }
}

impl QuietWindowSettings {
    // ! A window from its start up to (not including) its end; one that
    // wraps past midnight (start after end) is active on either side of it.
    // An empty window (start == end) is never active.
    pub fn active_at(&self, now: DateTime<Utc>) -> bool {
        if !self.enabled {
            return false;
        }

        let minutes = crate::util::local_minutes_of_day(now, &self.time_zone);

        if self.start_minutes == self.end_minutes {
            false
        } else if self.start_minutes < self.end_minutes {
            (self.start_minutes..self.end_minutes).contains(&minutes)
        } else {
            minutes >= self.start_minutes || minutes < self.end_minutes
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "GlobalSettingsType")]
pub struct GlobalSettings {
    pub language: String,
    pub default_proxy: String,
    // ! Only for dropsalerts.com (catalogue, badges): never an account's
    // Twitch traffic, which keeps `default_proxy` or its own.
    pub dropsalerts_proxy: String,
    pub notifications: NotificationSettings,
    pub close_action: CloseAction,
    pub start_minimized: bool,
    pub update_interval: UpdateInterval,
    pub auto_lock: AutoLock,
    pub theme: Theme,
    pub time_zone: String,
    pub date_format: DateFormat,
    pub clock_format: ClockFormat,
    pub history_retention: HistoryRetention,
    pub spam_points: SpamPointsSettings,
    pub quiet_window: QuietWindowSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "SpamPointsSettingsType")]
pub struct SpamPointsSettings {
    pub show_disabled: bool,
    pub show_out_of_stock: bool,
    pub delay_ms: u32,
}

impl Default for SpamPointsSettings {
    fn default() -> Self {
        Self {
            show_disabled: true,
            show_out_of_stock: true,
            delay_ms: 50,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum DateFormat {
    #[default]
    Auto,
    DayMonthYear,
    MonthDayYear,
    YearMonthDay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ClockFormat {
    #[default]
    Auto,
    H24,
    H12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum HistoryRetention {
    #[default]
    Days30,
    Days90,
    Year1,
    Unlimited,
}

impl HistoryRetention {
    // ! Single source for the retention's day count: `max_age` and
    // `Snapshot.history_retention_days` both derive from it.
    pub fn days(self) -> Option<u32> {
        match self {
            Self::Days30 => Some(30),
            Self::Days90 => Some(90),
            Self::Year1 => Some(365),
            Self::Unlimited => None,
        }
    }

    pub fn max_age(self) -> Option<chrono::Duration> {
        self.days().map(|days| chrono::Duration::days(days as i64))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum UpdateInterval {
    AtStart,
    Minutes30,
    #[default]
    Hours1,
    Hours3,
    Hours6,
    Hours12,
    Hours24,
}

impl UpdateInterval {
    pub fn period(self) -> Option<std::time::Duration> {
        let minutes = match self {
            Self::AtStart => return None,
            Self::Minutes30 => 30,
            Self::Hours1 => 60,
            Self::Hours3 => 3 * 60,
            Self::Hours6 => 6 * 60,
            Self::Hours12 => 12 * 60,
            Self::Hours24 => 24 * 60,
        };

        Some(std::time::Duration::from_secs(minutes * 60))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum AutoLock {
    Never,
    Minutes1,
    #[default]
    Minutes5,
    Minutes10,
    Minutes15,
    Minutes30,
}

impl AutoLock {
    pub fn idle_limit(self) -> Option<std::time::Duration> {
        let minutes = match self {
            Self::Never => return None,
            Self::Minutes1 => 1,
            Self::Minutes5 => 5,
            Self::Minutes10 => 10,
            Self::Minutes15 => 15,
            Self::Minutes30 => 30,
        };

        Some(std::time::Duration::from_secs(minutes * 60))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum CloseAction {
    #[default]
    Ask,
    Quit,
    Tray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            default_proxy: String::new(),
            dropsalerts_proxy: String::new(),
            notifications: NotificationSettings::default(),
            close_action: CloseAction::Ask,
            start_minimized: false,
            update_interval: UpdateInterval::Hours1,
            auto_lock: AutoLock::Minutes5,
            theme: Theme::Dark,
            time_zone: AUTO_TIME_ZONE.into(),
            date_format: DateFormat::Auto,
            clock_format: ClockFormat::Auto,
            history_retention: HistoryRetention::Days30,
            spam_points: SpamPointsSettings::default(),
            quiet_window: QuietWindowSettings::default(),
        }
    }
}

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

strict_input!(DropsSettingsInput => DropsSettings {
    scope: DropsScope,
    mining_order: Vec<MiningLane>,
    campaign_order: Vec<String>,
    priority_games: Vec<GameEntry>,
    linked_first: bool,
    order: DropsOrder,
    exclude_games: Vec<GameEntry>,
    exclude_names: Vec<String>,
    exclude_campaign_ids: Vec<String>,
    exclude_drop_ids: Vec<String>,
    selection_only: bool,
    selected_campaign_ids: Vec<String>,
    auto_claim: bool,
    skip_unfinishable: bool,
    mine_points: bool,
    points_followed_only: bool,
    streamers_first: bool,
    reward_priority: Vec<BenefitKind>,
});

strict_input!(BadgeSettingsInput => BadgeSettings {
    scope: DropsScope,
    linked_first: bool,
    order: DropsOrder,
    exclude_games: Vec<GameEntry>,
    exclude_names: Vec<String>,
    selection_only: bool,
    evolutions: bool,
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
});

#[derive(Deserialize)]
#[serde(transparent)]
struct StreamersInput(Vec<StreamerSettingsInput>);

impl From<StreamersInput> for Vec<StreamerSettings> {
    fn from(input: StreamersInput) -> Self {
        input.0.into_iter().map(Into::into).collect()
    }
}

strict_input!(PointsSettingsInput => PointsSettings {
    streamers: StreamersInput,
    streak_priority: bool,
    subscriber_priority: bool,
    skip_drops_streams: bool,
    prediction_history: bool,
    streamer_defaults: StreamerSettingsInput,
});

// ! `paused_until` is deliberately absent: only `Manager::pause_account` and
// `pause_all_accounts` may set it (see `set_account_settings`, which keeps
// the stored value no matter what a settings save sends).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AccountSettingsInput {
    enabled: bool,
    mode: Mode,
    drops: DropsSettingsInput,
    badges: BadgeSettingsInput,
    points: PointsSettingsInput,
    slots: u8,
    proxy: String,
}

impl From<AccountSettingsInput> for AccountSettings {
    fn from(input: AccountSettingsInput) -> Self {
        Self {
            enabled: input.enabled,
            mode: input.mode,
            drops: input.drops.into(),
            badges: input.badges.into(),
            points: input.points.into(),
            slots: input.slots,
            proxy: input.proxy,
            paused_until: None,
        }
    }
}

strict_input!(DiscordSettingsInput => DiscordSettings {
    enabled: bool,
    webhook_url: String,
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
});

strict_input!(NotificationEventsInput => NotificationEvents {
    drop_claimed: bool,
    drop_progress: bool,
    campaign_set_aside: bool,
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

strict_input!(NotificationSettingsInput => NotificationSettings {
    discord: DiscordSettingsInput,
    telegram: TelegramSettingsInput,
    webhook: WebhookSettingsInput,
    system: bool,
    system_update: bool,
    events: NotificationEventsInput,
    language: String,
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

strict_input!(GlobalSettingsInput => GlobalSettings {
    language: String,
    default_proxy: String,
    dropsalerts_proxy: String,
    notifications: NotificationSettingsInput,
    close_action: CloseAction,
    start_minimized: bool,
    update_interval: UpdateInterval,
    auto_lock: AutoLock,
    theme: Theme,
    time_zone: String,
    date_format: DateFormat,
    clock_format: ClockFormat,
    history_retention: HistoryRetention,
    spam_points: SpamPointsSettingsInput,
    quiet_window: QuietWindowSettingsInput,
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
