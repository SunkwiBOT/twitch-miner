use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{
    AccountSignIn, AvailableUpdate, ImportTokensFlowView, LocalApiPermission, LoginFlowView,
    NotificationPreviewEntry, NotificationTarget, Snapshot, TokenCheck,
};
use crate::badges::GlobalBadge;
use crate::domain::{BadgeRef, Campaign, Channel};
use crate::error::ErrorCode;
use crate::events::MinerEvent;
use crate::requests::RequestEntry;
use crate::spam::{SpamBalance, SpamChannelView};
use miner_kit::logs::LogLine;
use miner_kit::server::password::PasswordStatus;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "SnapshotResponseType")]
pub struct SnapshotResponse {
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "AccountSignInResponseType")]
pub struct AccountSignInResponse {
    pub sign_in: AccountSignIn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "HistoryResponseType")]
pub struct HistoryResponse {
    pub events: Vec<MinerEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_before_id: Option<u64>,
}

// ! Each row is one day's total for one reason: `day_start` is one of the
// caller's own `day_boundaries` (DST-safe, see `HistoryStatsQuery`), the
// UI formats its label in its own zone rather than parsing a server date
// string; `reason` is Twitch's own `reason_code` on the `PointsEarned` row,
// the single source of earned points. `channels` are the first channels it
// came from by points (`HISTORY_STATS_DAY_CHANNELS_MAX`), `channel_count`
// how many there were in all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "PointsByDayType")]
pub struct PointsByDay {
    pub day_start: Timestamp,
    pub reason: String,
    pub points: i64,
    pub channels: Vec<StreamerPoints>,
    pub channel_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "DropsByCategoryType")]
pub struct DropsByCategory {
    // ! `None` for a claim with no `game` in its own data: a real category
    // name is never conflated with "no category" (the UI labels this case
    // itself, rather than matching a server-chosen placeholder string).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<String>,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "StreamerPointsType")]
pub struct StreamerPoints {
    pub login: String,
    pub points: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "StreamerMinutesType")]
pub struct StreamerMinutes {
    pub login: String,
    pub minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "StreamerPredictionsType")]
pub struct StreamerPredictions {
    pub login: String,
    pub won: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "HistoryStatsResponseType")]
pub struct HistoryStatsResponse {
    pub points_by_day: Vec<PointsByDay>,
    pub drops_by_category: Vec<DropsByCategory>,
    pub top_streamers_by_points: Vec<StreamerPoints>,
    pub points_total: i64,
    pub drops_claimed_total: u32,
    pub minutes_watched_total: i64,
    pub predictions_won_total: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub top_points_streamer: Option<StreamerPoints>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub top_category: Option<DropsByCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub top_watched_streamer: Option<StreamerMinutes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub top_predictions_streamer: Option<StreamerPredictions>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "HistoryCurveResponseType")]
pub struct HistoryCurveResponse {
    pub events: Vec<MinerEvent>,
    // ! What the query was clamped to (`history_retention`, the hard span
    // cap): the curve's X domain follows this, not the client's request.
    pub since: Timestamp,
    pub until: Timestamp,
}

// ! Not in the snapshot pushed at every change: the interface asks again when `read_at` moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "BadgesResponseType")]
pub struct BadgesResponse {
    pub badges: Vec<GlobalBadge>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CatalogResponseType")]
pub struct CatalogResponse {
    pub campaigns: Vec<Campaign>,
}

// ! Every owned game of each Steam account, a few thousand at most: not in
// the snapshot, asked by the Steam tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SteamLibraryResponseType")]
pub struct SteamLibraryResponse {
    pub links: Vec<SteamLinkGames>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SteamLinkGamesType")]
pub struct SteamLinkGames {
    pub steam_id: String,
    pub games: Vec<crate::steam::SteamOwnedGame>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "LogsResponseType")]
pub struct LogsResponse {
    pub lines: Vec<LogLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_before_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RequestsResponseType")]
pub struct RequestsResponse {
    pub requests: Vec<RequestEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_live_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_stored_id: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RefreshCountType")]
pub struct RefreshCount {
    pub count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RefreshResponseType")]
pub struct RefreshResponse {
    pub refresh: RefreshCount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "UpdateCheckType")]
pub struct UpdateCheck {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub available: Option<AvailableUpdate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "UpdateCheckResponseType")]
pub struct UpdateCheckResponse {
    pub check: UpdateCheck,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(rename = "LogFilesResponseType")]
pub struct LogFilesResponse {
    pub files: Vec<miner_kit::logs::LogFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "LoginFlowResponseType")]
pub struct LoginFlowResponse {
    pub login: LoginFlowView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CheckPastedTokenResponseType")]
pub struct CheckPastedTokenResponse {
    pub check: TokenCheck,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ImportTokensResponseType")]
pub struct ImportTokensResponse {
    pub import: ImportTokensFlowView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChannelResponseType")]
pub struct ChannelResponse {
    pub channel: Channel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "SearchResponseType")]
pub struct SearchResponse {
    pub categories: Vec<crate::domain::SearchCategory>,
    pub channels: Vec<crate::domain::SearchChannel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "ChannelBannersResponseType")]
pub struct ChannelBannersResponse {
    pub banners: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChannelsLookupResponseType")]
pub struct ChannelsLookupResponse {
    pub channels: Vec<Channel>,
    pub missing: Vec<String>,
    pub unchecked: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "FollowsResponseType")]
pub struct FollowsResponse {
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "NotificationTestType")]
pub struct NotificationTest {
    pub target: NotificationTarget,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(rename = "NotificationPreviewResponseType")]
pub struct NotificationPreviewResponse {
    pub previews: Vec<NotificationPreviewEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ProxyTestResponseType")]
pub struct ProxyTestResponse {
    pub latency_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CategoryCountType")]
pub struct CategoryCount {
    pub category: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "HistoryExportResponseType")]
pub struct HistoryExportResponse {
    // ! UTF-8 with a BOM and CRLF line endings, RFC 4180 escaping already
    // applied: the browser saves it as-is, nothing left for the UI to get wrong.
    pub csv: String,
    // ! Over every matching claim, not just the CSV body: accurate even once
    // the export hits `truncated`.
    pub counts: Vec<CategoryCount>,
    // ! The CSV body stops at `HISTORY_EXPORT_MAX` rows; `counts` does not.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "PredictionExportResponseType")]
pub struct PredictionExportResponse {
    // ! The finished file in the asked format, CSV with the same BOM, line
    // endings and escaping as `HistoryExportResponse.csv`.
    pub content: String,
    pub predictions: u32,
    // ! The file stops at `HISTORY_EXPORT_MAX` predictions, newest kept.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "AuthStatusType")]
pub struct AuthStatus {
    pub authorized: bool,
    pub public: bool,
    // ! Sign-in through the trusted proxy header: the UI hides the logout
    // control, since the next request just signs back in.
    pub via_header: bool,
    // ! Both `None` outside header mode. Cut to the same 64 characters as
    // the sign-in log line: it names a real person, shown back to that
    // same person in the Settings card, never anyone else's.
    pub header_user: Option<String>,
    pub header_name: Option<String>,
    // ! The Home Assistant app's `MINER_INGRESS_TRUST`: inside Home Assistant its own
    // sign-in replaces the dashboard password.
    pub ingress_trust: bool,
    // ! What this credential may do: `ADMIN` for the dashboard's own
    // sign-in, a `mkt_…` token's own list, nothing when not authorized.
    pub permissions: Vec<LocalApiPermission>,
    pub password: PasswordStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "AuthResponseType")]
pub struct AuthResponse {
    pub auth: AuthStatus,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandAnswer {
    // ! Twitch took the command and its effect is still to come: the snapshot tells it.
    pub pending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "AppInfoType")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub data_dir: String,
    pub logs_dir: String,
}

impl AppInfo {
    pub fn new(data_dir: &std::path::Path, logs_dir: &std::path::Path) -> Self {
        Self {
            name: crate::APP_NAME.to_owned(),
            version: crate::VERSION.to_owned(),
            platform: std::env::consts::OS.to_owned(),
            data_dir: data_dir.to_string_lossy().into_owned(),
            logs_dir: logs_dir.to_string_lossy().into_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "AppInfoResponseType")]
pub struct AppInfoResponse {
    pub app: AppInfo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "AutostartResponseType")]
pub struct AutostartResponse {
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "StartupProblemType")]
pub struct StartupProblem {
    pub code: ErrorCode,
    pub detail: String,
    pub data_dir: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "StartupProblemResponseType")]
pub struct StartupProblemResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<StartupProblem>,
}

// ! In the order they are shown: the months of a tier, then the Bits, then what a channel added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "ChannelBadgeKindType")]
pub enum ChannelBadgeKind {
    Subscriber { tier: u32, months: u32 },
    Bits { bits: u32 },
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ChannelBadgeKindName {
    Subscriber,
    Bits,
    Other,
}

impl ChannelBadgeKind {
    pub fn name(&self) -> ChannelBadgeKindName {
        match self {
            Self::Subscriber { .. } => ChannelBadgeKindName::Subscriber,
            Self::Bits { .. } => ChannelBadgeKindName::Bits,
            Self::Other => ChannelBadgeKindName::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChannelBadgeType")]
pub struct ChannelBadge {
    pub badge: BadgeRef,
    #[serde(flatten)]
    pub kind: ChannelBadgeKind,
    pub held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LeadersPeriod {
    Day,
    Week,
    Month,
    AllTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChannelLeadersType")]
pub struct ChannelLeaders {
    pub period: LeadersPeriod,
    pub held: bool,
}

// ! The badges of one channel outside its events; a ranking it does not run is absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChannelBadgesResponseType")]
pub struct ChannelBadgesResponse {
    pub badges: Vec<ChannelBadge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gift_leaders: Option<ChannelLeaders>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bits_leaders: Option<ChannelLeaders>,
    pub given: ChannelGiven,
}

// ! What the account gave this channel since the beginning, absent where Twitch does not say.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChannelGivenType")]
pub struct ChannelGiven {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bits: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub months: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gifts: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SpamChannelResponseType")]
pub struct SpamChannelResponse {
    pub channel: SpamChannelView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SpamBalanceResponseType")]
pub struct SpamBalanceResponse {
    pub balance: SpamBalance,
}

// ! DropsAlerts' premium reward as Twitch shows it to the account now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SupportRewardViewType")]
pub struct SupportRewardView {
    pub cost: i64,
    pub balance: i64,
    // ! Why it cannot be redeemed now, in Twitch's own refusal codes (`PAUSED`,
    // `NOT_ENOUGH_POINTS`…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blocked: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SupportRewardResponseType")]
pub struct SupportRewardResponse {
    pub reward: SupportRewardView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SupportRedeemOutcome {
    Redeemed,
    // ! `reward.blocked` says why; nothing was spent.
    Refused,
    // ! The cost went up or the balance down since they were shown: nothing was sent, `reward`
    // holds what to confirm again.
    Changed,
    // ! Twitch's answer was lost and the balance read since does not show the reward paid.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SupportRedeemResponseType")]
pub struct SupportRedeemResponse {
    pub outcome: SupportRedeemOutcome,
    pub reward: SupportRewardView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RedeemResponseType")]
pub struct RedeemResponse {
    pub burst_id: String,
}
