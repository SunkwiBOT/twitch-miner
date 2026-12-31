mod command;
mod local_api;
mod push;
mod queries;
mod responses;
mod views;

pub use command::{Command, CommandName, SettingsCaller};
pub use local_api::{
    CreateLocalApiTokenRequest, CreateLocalApiTokenResponse, CreateWebhookRequest,
    CreateWebhookResponse, LocalApiPermission, LocalApiPreset, LocalApiSwitchRequest,
    LocalApiTokenExpiry, LocalApiTokenIdRequest, LocalApiTokenView, LocalApiTokensResponse,
    RegenerateWebhookSecretResponse, RevokedLocalApiTokenResponse, UpdateWebhookRequest,
    WebhookDeliveriesResponse, WebhookIdRequest, WebhookView, WebhooksResponse,
};
pub use miner_kit::local_api::dispatcher::{WebhookDelivery, WebhookDeliveryOutcome};
pub use miner_kit::local_api::listen::{
    LocalApiReach, LocalApiServerProblem, LocalApiServerStatus,
};
pub use miner_kit::notifications::{
    NotificationPreview, NotificationPreviewEntry, NotificationPreviewRequest, NotificationTarget,
    NotificationTestRequest,
};
pub use miner_kit::predictions::bets::{
    BetsExport, BetsExportQuery, StrategyHistory, StrategyHistoryQuery,
};
pub use miner_kit::predictions::journal::JournalPredictionsPage;
pub use miner_kit::remote_access::{RemoteAccessMethod, RemoteAccessProblem, RemoteAccessStatus};
pub use miner_kit::server::access::ForwardedHeader;
pub use miner_kit::server::password::{PasswordOrigin, PasswordStatus};
pub use miner_kit::server::sessions::SocketClose;
pub use miner_kit::summary::{SummaryPreviewRequest, SummaryTestRequest};
pub use push::{DesktopEvent, ServerMessage, ServerMessageKind};
pub use queries::{
    ChangePasswordRequest, ChannelBadgesQuery, ChannelBannersRequest, ChannelQuery,
    ChannelsLookupRequest, CheckPastedTokenRequest, DashboardLoginRequest, FollowsQuery,
    HistoryCurveQuery, HistoryExportQuery, HistoryPredictionsQuery, HistoryQuery,
    HistoryStatsQuery, ImportTokensRequest, LogFileQuery, LogsQuery, PredictionExportQuery,
    ProxyTestRequest, ProxyTestTarget, RedeemRequest, RequestsQuery, SearchQuery, SpamChannelQuery,
    SupportRedeemRequest, SupportRewardQuery,
};
pub use responses::{
    AccountSignInResponse, AppInfo, AppInfoResponse, AuthResponse, AuthStatus, AutostartResponse,
    BadgesResponse, CatalogResponse, CategoryCount, ChannelBadge, ChannelBadgeKind,
    ChannelBadgeKindName, ChannelBadgesResponse, ChannelBannersResponse, ChannelGiven,
    ChannelLeaders, ChannelResponse, ChannelsLookupResponse, CheckPastedTokenResponse,
    CommandAnswer, DropsByCategory, FollowsResponse, HistoryCurveResponse, HistoryExportResponse,
    HistoryResponse, HistoryStatsResponse, ImportTokensResponse, LeadersPeriod, LogFilesResponse,
    LoginFlowResponse, LogsResponse, NotificationPreviewResponse, NotificationTest, PointsByDay,
    PredictionExportResponse, ProxyTestResponse, RedeemResponse, RefreshCount, RefreshResponse,
    RequestsResponse, SearchResponse, SnapshotResponse, SpamBalanceResponse, SpamChannelResponse,
    StartupProblem, StartupProblemResponse, SteamLibraryResponse, SteamLinkGames, StreamerMinutes,
    StreamerPoints, StreamerPredictions, SupportRedeemOutcome, SupportRedeemResponse,
    SupportRewardResponse, SupportRewardView, UpdateCheck, UpdateCheckResponse,
};
pub use views::{
    AccountConnection, AccountProfile, AccountSignIn, AccountSignInStatus, AccountSnapshot,
    AccountStats, AccountStatus, AccountView, BadgeCatalogView, BesideFallbackView, BinaryAsset,
    CampaignProgress, CatalogView, CoreLimits, CreatorEventsRead, DropProgressView, DropState,
    ImportTokenOutcome, ImportTokenOutcomeKind, ImportTokensFlowStatus, ImportTokensFlowView,
    LiveTransport, LiveUpdatesState, LoginFlowStatus, LoginFlowView, PinnedRulesView,
    ReachedMilestone, SlotView, Snapshot, SteamLinkView, SteamView, StreamerView, SupportReward,
    TokenCheck,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use miner_kit::accounts_file::{
    ExportRequest as ExportAccountsRequest, ExportResponse as ExportAccountsResponse,
    OpenRequest as OpenAccountsFileRequest,
};
pub use miner_kit::install::InstallKind;
pub use miner_kit::updates::{AvailableUpdate, VersionNotes};

pub type AccountsFileOpening = miner_kit::accounts_file::Opening<crate::config::AccountSettings>;
pub type ImportAccountsRequest = miner_kit::accounts_file::ImportRequest<NewAccountSettings>;

// ! As every save of the settings: a missing or misspelt key is refused, never taken as its default.
#[derive(Clone, Deserialize)]
#[serde(transparent)]
pub struct NewAccountSettings(
    #[serde(deserialize_with = "crate::config::strict_account_settings")]
    pub  crate::config::AccountSettings,
);

// ! The app's slug names its pages in Home Assistant (`/config/app/<slug>/…`); it is
// only known, and only set, for `InstallKind::HomeAssistant`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installation {
    pub kind: InstallKind,
    pub home_assistant_slug: Option<String>,
}

impl Installation {
    pub fn new(kind: InstallKind) -> Self {
        Self {
            kind,
            home_assistant_slug: None,
        }
    }
}

// ! Matches the release workflow's Linux server asset names
// (`twitch-miner-server_linux_x64`/`_linux_arm64`, `.github/workflows/release.yml`):
// the only other place this name is built.
pub const BINARY_ASSET_PREFIX: &str = "twitch-miner-server_";

// ! `std::env::consts` names the processor the way Rust does (`x86_64`/`aarch64`); the
// release asset names it the way the Docker build's platform folders do instead. Only
// Linux has a release asset: a server built elsewhere gets no update steps.
pub fn binary_asset_arch() -> Option<&'static str> {
    asset_arch(std::env::consts::OS, std::env::consts::ARCH)
}

fn asset_arch(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("linux", "x86_64") => Some("linux_x64"),
        ("linux", "aarch64") => Some("linux_arm64"),
        _ => None,
    }
}

pub const SNAPSHOT_PUSH_DEBOUNCE_MS: u64 = 700;

pub const CHANNELS_LOOKUP_MAX: usize = 500;

pub const FOLLOWS_MAX: usize = 1_000;

// ! Each line is checked one at a time against Twitch's own rate limit: a
// short list stays quick, a long one would make the sequential check feel stuck.
pub const TOKENS_IMPORT_MAX: usize = 50;

// ! Comfortably past any real token (the `oauth:`/`OAuth ` prefix included):
// a longer line is pasted garbage, refused before it ever reaches Twitch.
pub const TOKEN_LINE_MAX_CHARS: usize = 256;

pub const HISTORY_LIMIT_MAX: u32 = 500;
pub const HISTORY_LIMIT_DEFAULT: u32 = 100;
pub const HISTORY_EXPORT_MAX: usize = 10_000;
// ! How many rows the stats page's "top streamers" lists keep, past the one
// shown in a tile's empty space.
pub const HISTORY_STATS_TOP_MAX: usize = 10;
// ! How many channels a day's reason names on the stats page's chart, past
// which it only counts them.
pub const HISTORY_STATS_DAY_CHANNELS_MAX: usize = 5;
// ! The stats page and the per-streamer curve are asked for one bounded span
// at a time, never the whole retention window; this caps it regardless of
// `history_retention`, well above any period the UI offers.
pub const HISTORY_STATS_MAX_SPAN_DAYS: i64 = 400;

pub const LOGS_LIMIT_DEFAULT: u32 = 100;
pub const LOGS_LIMIT_MAX: u32 = 100;

pub const REQUESTS_LIMIT_DEFAULT: u32 = 100;
pub const REQUESTS_LIMIT_MAX: u32 = 500;

// ! An HTTP method a route answers; every other one answers `404 NOT_FOUND`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Delete,
}

impl HttpMethod {
    pub const ALL: [Self; 3] = [Self::Get, Self::Post, Self::Delete];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Delete => "DELETE",
        }
    }
}

// ! One table for each route's name, path and methods: the enum, `path()`,
// `methods()` and `from_path()` (a route's required local API permission,
// looked up from a raw request path) never drift apart, and the router, the
// UI and `docs/LOCAL-API.md` are each checked against it.
macro_rules! api_routes {
    ($($route:ident => $path:tt [$($method:ident)+],)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[ts(rename = "RoutesApi", repr(enum = name))]
        pub enum ApiRoute {
            $(#[serde(rename = $path)] $route,)*
        }

        impl ApiRoute {
            pub const ALL: &[Self] = &[$(Self::$route,)*];

            pub const fn path(self) -> &'static str {
                match self {
                    $(Self::$route => $path,)*
                }
            }

            pub fn methods(self) -> &'static [HttpMethod] {
                match self {
                    $(Self::$route => &[$(HttpMethod::$method,)+],)*
                }
            }

            pub fn from_path(path: &str) -> Option<Self> {
                match path {
                    $($path => Some(Self::$route),)*
                    _ => None,
                }
            }
        }
    };
}

api_routes! {
    Health => "/api/health" [Get],
    Auth => "/api/auth" [Get Post Delete],
    ChoosePassword => "/api/auth/choose-password" [Post],
    ChangePassword => "/api/auth/change-password" [Post],
    Activity => "/api/activity" [Post],
    App => "/api/app" [Get],
    Snapshot => "/api/snapshot" [Get],
    Command => "/api/command" [Post],
    Catalog => "/api/catalog" [Get],
    UpdatesCheck => "/api/updates/check" [Post],
    LoginFlow => "/api/login-flow" [Post],
    CheckPastedToken => "/api/login-flow/check-token" [Post],
    ImportTokens => "/api/login-flow/import-tokens" [Post],
    AccountsFileExport => "/api/accounts-file/export" [Post],
    AccountsFileOpen => "/api/accounts-file/open" [Post],
    AccountsFileImport => "/api/accounts-file/import" [Post],
    AccountSignIn => "/api/site-account/sign-in" [Post],
    Channel => "/api/channel" [Get],
    ChannelsLookup => "/api/channels/lookup" [Post],
    Search => "/api/search" [Get],
    ChannelBanners => "/api/channels/banners" [Post],
    ChannelBadges => "/api/channels/badges" [Get],
    Follows => "/api/follows" [Get],
    NotificationsTest => "/api/notifications/test" [Post],
    NotificationsPreview => "/api/notifications/preview" [Post],
    NotificationsSummaryPreview => "/api/notifications/summary/preview" [Post],
    NotificationsSummaryTest => "/api/notifications/summary/test" [Post],
    ProxyTest => "/api/proxy/test" [Post],
    History => "/api/history" [Get],
    HistoryExport => "/api/history/export" [Get],
    HistoryPredictions => "/api/history/predictions" [Get],
    HistoryStats => "/api/history/stats" [Get],
    HistoryCurve => "/api/history/curve" [Get],
    PredictionsExport => "/api/predictions/export" [Get],
    Bets => "/api/bets" [Get],
    BetsExport => "/api/bets/export" [Get],
    ViewState => "/api/view-state" [Get],
    ViewStateUpdate => "/api/view-state/update" [Post],
    Badges => "/api/badges" [Get],
    BadgesRefresh => "/api/badges/refresh" [Post],
    SteamLibrary => "/api/steam/library" [Get],
    Logs => "/api/logs" [Get],
    LogFiles => "/api/logs/files" [Get],
    LogFile => "/api/logs/file" [Get],
    Requests => "/api/requests" [Get],
    Events => "/api/events" [Get],
    SpamChannel => "/api/spam/channel" [Get],
    SpamBalance => "/api/spam/balance" [Get],
    SpamRedeem => "/api/spam/redeem" [Post],
    SupportReward => "/api/support/reward" [Get],
    SupportRedeem => "/api/support/redeem" [Post],
    LocalApiSwitch => "/api/local-api/switch" [Post],
    LocalApiTokens => "/api/local-api/tokens" [Get Post],
    LocalApiTokenRevoke => "/api/local-api/tokens/revoke" [Post],
    LocalApiTokenRevokeSelf => "/api/local-api/tokens/revoke-self" [Post],
    LocalApiWebhooks => "/api/local-api/webhooks" [Get Post],
    LocalApiWebhookUpdate => "/api/local-api/webhooks/update" [Post],
    LocalApiWebhookDelete => "/api/local-api/webhooks/delete" [Post],
    LocalApiWebhookRegenerateSecret => "/api/local-api/webhooks/regenerate-secret" [Post],
    LocalApiWebhookTest => "/api/local-api/webhooks/test" [Post],
    LocalApiWebhookDeliveries => "/api/local-api/webhooks/deliveries" [Get],
    LocalApiEvents => "/api/local-api/events" [Get],
}

// ! The host every read of an account goes to: a network that blocks it alone leaves the account
// signed in with nothing to show (`ErrorCode::DataBlocked`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(repr(enum = name))]
pub enum DataHost {
    #[serde(rename = "gql.twitch.tv")]
    Gql,
}

// ! The hosts Twitch's channel-points beacon needs reachable: the first one, then the names it points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(repr(enum = name))]
pub enum BeaconHost {
    #[serde(rename = "spade.twitch.tv")]
    Spade,
    #[serde(rename = "spade.sci.twitch.tv")]
    SpadeScience,
    #[serde(rename = "science-edge-external-prod-*.elb.amazonaws.com")]
    ScienceEdge,
}

impl BeaconHost {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Spade => "spade.twitch.tv",
            Self::SpadeScience => "spade.sci.twitch.tv",
            Self::ScienceEdge => "science-edge-external-prod-*.elb.amazonaws.com",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(repr(enum = name))]
pub enum TwitchPage {
    // ! Where a device code is typed, when Twitch's device flow names none.
    #[serde(rename = "https://www.twitch.tv/activate")]
    Activate,
}

impl TwitchPage {
    pub const fn url(self) -> &'static str {
        match self {
            Self::Activate => "https://www.twitch.tv/activate",
        }
    }
}
