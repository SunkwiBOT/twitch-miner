use std::path::{Path, PathBuf};

use miner_core::api::{
    AccountSignInResponse, AccountsFileOpening, ApiRoute, AppInfoResponse, AuthResponse,
    AutostartResponse, BadgesResponse, BeaconHost, BetsExport, BetsExportQuery, CatalogResponse,
    ChangePasswordRequest, ChannelBadge, ChannelBadgeKind, ChannelBadgeKindName,
    ChannelBadgesQuery, ChannelBadgesResponse, ChannelBannersRequest, ChannelBannersResponse,
    ChannelGiven, ChannelLeaders, ChannelQuery, ChannelResponse, ChannelsLookupRequest,
    ChannelsLookupResponse, CheckPastedTokenRequest, CheckPastedTokenResponse, Command,
    CommandName, CreateLocalApiTokenRequest, CreateLocalApiTokenResponse, CreateWebhookRequest,
    CreateWebhookResponse, DashboardLoginRequest, DataHost, DesktopEvent, ExportAccountsRequest,
    ExportAccountsResponse, FollowsQuery, FollowsResponse, ForwardedHeader, HistoryCurveQuery,
    HistoryCurveResponse, HistoryExportQuery, HistoryExportResponse, HistoryPredictionsQuery,
    HistoryQuery, HistoryResponse, HistoryStatsQuery, HistoryStatsResponse, ImportTokenOutcomeKind,
    ImportTokensRequest, ImportTokensResponse, JournalPredictionsPage, LeadersPeriod,
    LocalApiServerStatus, LocalApiSwitchRequest, LocalApiTokenIdRequest, LocalApiTokensResponse,
    LogFileQuery, LogFilesResponse, LoginFlowResponse, LogsQuery, LogsResponse,
    NotificationPreviewEntry, NotificationPreviewRequest, NotificationPreviewResponse,
    NotificationTest, NotificationTestRequest, OpenAccountsFileRequest, PredictionExportQuery,
    PredictionExportResponse, ProxyTestRequest, ProxyTestResponse, RedeemRequest, RedeemResponse,
    RefreshResponse, RegenerateWebhookSecretResponse, RemoteAccessStatus, RequestsQuery,
    RequestsResponse, RevokedLocalApiTokenResponse, SearchQuery, SearchResponse, ServerMessage,
    ServerMessageKind, SnapshotResponse, SocketClose, SpamBalanceResponse, SpamChannelQuery,
    SpamChannelResponse, StartupProblemResponse, SteamLibraryResponse, StrategyHistory,
    StrategyHistoryQuery, SummaryPreviewRequest, SummaryTestRequest, SupportRedeemOutcome,
    SupportRedeemRequest, SupportRedeemResponse, SupportRewardQuery, SupportRewardResponse,
    SupportRewardView, TwitchPage, UpdateCheckResponse, UpdateWebhookRequest,
    WebhookDeliveriesResponse, WebhookIdRequest, WebhooksResponse,
};
use miner_core::error::{ApiError, ErrorCode};
use miner_core::scheduler::SlotPurposeKind;
use regex::Regex;
use ts_rs::{Config, TS};

fn config(out_dir: &Path) -> Config {
    Config::new().with_out_dir(out_dir).with_large_int("number")
}

fn member_name(value: &str) -> String {
    let trimmed = value.strip_prefix("/api/").unwrap_or(value);

    trimmed
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_ascii_uppercase)
        .collect::<Vec<_>>()
        .join("_")
}

fn rename_enum_members(source: &str) -> String {
    let member = Regex::new(r#""([^"]+)" = ("[^"]+"|\d+)"#).expect("valid pattern");

    source
        .lines()
        .map(|line| {
            if line.starts_with("export enum ") {
                member
                    .replace_all(line, |c: &regex::Captures| {
                        format!("{} = {}", member_name(&c[1]), &c[2])
                    })
                    .into_owned()
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn export<T: TS + 'static>(cfg: &Config) {
    T::export_all(cfg).expect("bindings written");
}

fn main() {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: export-bindings <output directory>"),
    );

    if dir.exists() {
        for entry in std::fs::read_dir(&dir).expect("readable output directory") {
            let path = entry.expect("directory entry").path();

            if path.extension().is_some_and(|e| e == "ts") {
                std::fs::remove_file(path).expect("stale binding removed");
            }
        }
    }

    let cfg = config(&dir);

    export::<SnapshotResponse>(&cfg);
    export::<AccountSignInResponse>(&cfg);
    export::<RefreshResponse>(&cfg);
    export::<UpdateCheckResponse>(&cfg);
    export::<Command>(&cfg);
    export::<HistoryResponse>(&cfg);
    export::<HistoryPredictionsQuery>(&cfg);
    export::<JournalPredictionsPage>(&cfg);
    export::<StrategyHistoryQuery>(&cfg);
    export::<StrategyHistory>(&cfg);
    export::<BetsExportQuery>(&cfg);
    export::<BetsExport>(&cfg);
    export::<StrategyHistoryQuery>(&cfg);
    export::<StrategyHistory>(&cfg);
    export::<BetsExportQuery>(&cfg);
    export::<BetsExport>(&cfg);
    export::<CheckPastedTokenRequest>(&cfg);
    export::<CheckPastedTokenResponse>(&cfg);
    export::<ImportTokensRequest>(&cfg);
    export::<ImportTokensResponse>(&cfg);
    export::<ExportAccountsRequest>(&cfg);
    export::<ExportAccountsResponse>(&cfg);
    export::<OpenAccountsFileRequest>(&cfg);
    export::<AccountsFileOpening>(&cfg);
    export::<miner_kit::accounts_file::ImportRequest<miner_core::config::AccountSettings>>(&cfg);
    export::<LogsResponse>(&cfg);
    export::<BadgesResponse>(&cfg);
    export::<CatalogResponse>(&cfg);
    export::<SteamLibraryResponse>(&cfg);
    export::<NotificationPreviewResponse>(&cfg);
    export::<LogFilesResponse>(&cfg);
    export::<LogFileQuery>(&cfg);
    export::<miner_kit::logs::LogFile>(&cfg);
    export::<miner_kit::view_state::ViewState>(&cfg);
    export::<miner_kit::keep_awake::KeepAwakeStatus>(&cfg);
    export::<miner_kit::view_state::ViewStateUpdate>(&cfg);
    export::<LoginFlowResponse>(&cfg);
    export::<ChannelResponse>(&cfg);
    export::<ChannelsLookupRequest>(&cfg);
    export::<ChannelsLookupResponse>(&cfg);
    export::<FollowsQuery>(&cfg);
    export::<FollowsResponse>(&cfg);
    export::<NotificationTest>(&cfg);
    export::<NotificationTestRequest>(&cfg);
    export::<NotificationPreviewRequest>(&cfg);
    export::<SummaryPreviewRequest>(&cfg);
    export::<SummaryTestRequest>(&cfg);
    export::<NotificationPreviewEntry>(&cfg);
    export::<HistoryExportQuery>(&cfg);
    export::<HistoryExportResponse>(&cfg);
    export::<HistoryStatsQuery>(&cfg);
    export::<HistoryStatsResponse>(&cfg);
    export::<HistoryCurveQuery>(&cfg);
    export::<HistoryCurveResponse>(&cfg);
    export::<PredictionExportQuery>(&cfg);
    export::<PredictionExportResponse>(&cfg);
    export::<ProxyTestResponse>(&cfg);
    export::<AuthResponse>(&cfg);
    export::<AppInfoResponse>(&cfg);
    export::<AutostartResponse>(&cfg);
    export::<StartupProblemResponse>(&cfg);
    export::<HistoryQuery>(&cfg);
    export::<LogsQuery>(&cfg);
    export::<RequestsQuery>(&cfg);
    export::<RequestsResponse>(&cfg);
    export::<ChannelQuery>(&cfg);
    export::<SearchQuery>(&cfg);
    export::<ChannelBadgesQuery>(&cfg);
    export::<ChannelBadgeKind>(&cfg);
    export::<ChannelBadgeKindName>(&cfg);
    export::<LeadersPeriod>(&cfg);
    export::<ChannelGiven>(&cfg);
    export::<ChannelLeaders>(&cfg);
    export::<ChannelBadge>(&cfg);
    export::<ChannelBadgesResponse>(&cfg);
    export::<ChannelBannersRequest>(&cfg);
    export::<ChannelBannersResponse>(&cfg);
    export::<SearchResponse>(&cfg);
    export::<ProxyTestRequest>(&cfg);
    export::<DashboardLoginRequest>(&cfg);
    export::<ChangePasswordRequest>(&cfg);
    export::<SpamChannelQuery>(&cfg);
    export::<SpamChannelResponse>(&cfg);
    export::<SpamBalanceResponse>(&cfg);
    export::<SupportRewardQuery>(&cfg);
    export::<SupportRewardView>(&cfg);
    export::<SupportRewardResponse>(&cfg);
    export::<SupportRedeemRequest>(&cfg);
    export::<SupportRedeemOutcome>(&cfg);
    export::<SupportRedeemResponse>(&cfg);
    export::<RedeemRequest>(&cfg);
    export::<RedeemResponse>(&cfg);
    export::<ServerMessage>(&cfg);
    export::<ServerMessageKind>(&cfg);
    export::<SocketClose>(&cfg);
    export::<CommandName>(&cfg);
    export::<SlotPurposeKind>(&cfg);
    export::<ImportTokenOutcomeKind>(&cfg);
    export::<miner_kit::account::link::AccountConnectionKind>(&cfg);
    export::<miner_kit::notifications::format::TemplateProblemKind>(&cfg);
    export::<miner_kit::notifications::format::Variable>(&cfg);
    export::<miner_kit::notifications::format::Style>(&cfg);
    export::<DesktopEvent>(&cfg);
    export::<ApiRoute>(&cfg);
    export::<BeaconHost>(&cfg);
    export::<DataHost>(&cfg);
    export::<TwitchPage>(&cfg);
    export::<ForwardedHeader>(&cfg);
    export::<ApiError>(&cfg);
    export::<ErrorCode>(&cfg);
    export::<CreateLocalApiTokenRequest>(&cfg);
    export::<CreateLocalApiTokenResponse>(&cfg);
    export::<LocalApiTokensResponse>(&cfg);
    export::<LocalApiSwitchRequest>(&cfg);
    export::<LocalApiTokenIdRequest>(&cfg);
    export::<RevokedLocalApiTokenResponse>(&cfg);
    export::<CreateWebhookRequest>(&cfg);
    export::<CreateWebhookResponse>(&cfg);
    export::<WebhooksResponse>(&cfg);
    export::<UpdateWebhookRequest>(&cfg);
    export::<WebhookIdRequest>(&cfg);
    export::<RegenerateWebhookSecretResponse>(&cfg);
    export::<WebhookDeliveriesResponse>(&cfg);
    export::<RemoteAccessStatus>(&cfg);
    export::<LocalApiServerStatus>(&cfg);

    for entry in std::fs::read_dir(&dir).expect("readable output directory") {
        let path = entry.expect("directory entry").path();
        let source = std::fs::read_to_string(&path).expect("binding readable");

        if source.contains("export enum ") {
            std::fs::write(&path, rename_enum_members(&source) + "\n").expect("binding written");
        }
    }
}
