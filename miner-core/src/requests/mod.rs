use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::store::Store;

pub use miner_kit::requests::{
    address_target, bucket_end, bucket_of, url_target, RequestCursor, RequestGroup, RequestOutcome,
    RequestSource, SocketEvent, BUCKET_MINUTES, LIVE_CAPACITY, REPORT_MAX,
};

pub fn host_target(url: &url::Url) -> String {
    url.host_str().unwrap_or_default().to_owned()
}

pub type RequestLog = miner_kit::requests::RequestLog<RequestKind>;
pub type Pending = miner_kit::requests::Pending<RequestKind>;
pub type RequestEntry = miner_kit::requests::RequestEntry<RequestKind>;
pub type RequestFilter<'a> = miner_kit::requests::RequestFilter<'a, RequestKind>;
pub type RequestPage = miner_kit::requests::RequestPage<RequestKind>;

// ! The app's journal: kept in `store` across restarts (memory only without
// one), its targets and details redacted with the app's own rules.
pub fn log(store: Option<Store>) -> RequestLog {
    RequestLog::new(
        store.map(|store| Arc::new(store) as Arc<dyn miner_kit::sql::Database>),
        crate::logs::redactor(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum RequestKind {
    Gql,
    Auth,
    Playlist,
    Segment,
    ChannelPage,
    Beacon,
    Hermes,
    Pubsub,
    Chat,
    Catalog,
    Badges,
    Rewards,
    Discord,
    Telegram,
    Ntfy,
    Webhook,
    Picture,
    UpdateCheck,
    UpdateDownload,
    ProxyTest,
    Steam,
}

impl miner_kit::requests::RequestKind for RequestKind {
    const ALL: &'static [Self] = &[
        Self::Gql,
        Self::Auth,
        Self::Playlist,
        Self::Segment,
        Self::ChannelPage,
        Self::Beacon,
        Self::Hermes,
        Self::Pubsub,
        Self::Chat,
        Self::Catalog,
        Self::Badges,
        Self::Rewards,
        Self::Discord,
        Self::Telegram,
        Self::Ntfy,
        Self::Webhook,
        Self::Picture,
        Self::UpdateCheck,
        Self::UpdateDownload,
        Self::ProxyTest,
        Self::Steam,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Gql => "GQL",
            Self::Auth => "AUTH",
            Self::Playlist => "PLAYLIST",
            Self::Segment => "SEGMENT",
            Self::ChannelPage => "CHANNEL_PAGE",
            Self::Beacon => "BEACON",
            Self::Hermes => "HERMES",
            Self::Pubsub => "PUBSUB",
            Self::Chat => "CHAT",
            Self::Catalog => "CATALOG",
            Self::Badges => "BADGES",
            Self::Rewards => "REWARDS",
            Self::Discord => "DISCORD",
            Self::Telegram => "TELEGRAM",
            Self::Ntfy => "NTFY",
            Self::Webhook => "WEBHOOK",
            Self::Picture => "PICTURE",
            Self::UpdateCheck => "UPDATE_CHECK",
            Self::UpdateDownload => "UPDATE_DOWNLOAD",
            Self::ProxyTest => "PROXY_TEST",
            Self::Steam => "STEAM",
        }
    }

    fn always_grouped(self) -> bool {
        self == Self::Segment
    }
}
