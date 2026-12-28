use std::sync::Arc;

use jiff::Timestamp;
use miner_kit::feed::{FeedAnswer, FeedClient};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::account::SiteAccount;
use crate::domain::{Category, Channel};
use crate::error::{Error, Result};
use crate::requests::{address_target, RequestKind, RequestLog};
use crate::twitch::{note_left_out, parse_time, saturated};

const CATALOG_PATH: &str = "drops/campaigns";
const BADGES_PATH: &str = "badges";
const REWARDS_PATH: &str = "rewards/campaigns";

// ! The catalogue's own pace, signed in to ttv-alerts.com; the allowance
// the API advertises to this caller (`ratelimit-policy`, anonymous when signed
// out) can only make it slower (`miner_kit::feed::refresh_interval`).
pub const CATALOG_REFRESH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(2 * 60);

// ! Badges change less: read every 10 minutes, or 5 for a manual one, never
// sooner than the API's allowance either.
pub const BADGES_REFRESH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(600);
pub const BADGES_MANUAL_REFRESH_GAP: std::time::Duration = std::time::Duration::from_secs(300);

// ! Above each list's own refresh interval, so a list read just before the
// next fetch is still trusted for almost one more cycle.
const LIVE_CHANNELS_FRESH_MARGIN: std::time::Duration = std::time::Duration::from_secs(60);

// ! How long a list's live channels are trusted: its schedule now (`refresh_interval`) and a margin.
pub fn live_channels_max_age(interval: std::time::Duration) -> jiff::SignedDuration {
    jiff::SignedDuration::try_from(interval + LIVE_CHANNELS_FRESH_MARGIN).unwrap_or_default()
}

// ! The site's root, never the catalogue or badges endpoints: testing the
// proxy spends none of their anonymous quota, and carries no sign-in.
pub(crate) async fn test_proxy(
    proxy: &str,
    base: &url::Url,
    requests: RequestLog,
) -> Result<std::time::Duration> {
    let client = reqwest::Client::builder()
        .proxy(crate::twitch::parse_proxy(proxy)?)
        .timeout(crate::twitch::PROXY_TEST_TIMEOUT)
        .build()
        .map_err(|e| Error::Network(e.to_string()))?;
    let started = std::time::Instant::now();
    let response = requests
        .start(RequestKind::ProxyTest, address_target(base.as_str()))
        .send(client.get(base.clone()))
        .await?;

    if !response.status().is_success() {
        return Err(Error::Status(response.status()));
    }

    Ok(started.elapsed())
}

pub(crate) fn catalog_url(base: &url::Url) -> String {
    endpoint(base, CATALOG_PATH)
}

pub(crate) fn badges_url(base: &url::Url) -> String {
    endpoint(base, BADGES_PATH)
}

pub(crate) fn rewards_url(base: &url::Url) -> String {
    endpoint(base, REWARDS_PATH)
}

fn endpoint(base: &url::Url, path: &str) -> String {
    let mut url = base.clone();

    if let Ok(mut segments) = url.path_segments_mut() {
        segments.pop_if_empty().extend(path.split('/'));
    }

    url.into()
}

pub(crate) fn feed_client<T: FeedAnswer<Kind = RequestKind>>(
    url: fn(&url::Url) -> String,
    requests: RequestLog,
    site_account: &Arc<SiteAccount>,
) -> Result<FeedClient<T>> {
    let config = site_account.config();

    Ok(FeedClient::new(
        &url(&config.base_url),
        requests,
        &config.user_agent,
        &feed_headers(&config.install_id),
        &site_account.route(),
        Some(site_account.clone()),
    )?)
}

pub(crate) fn feed_headers(install_id: &str) -> Vec<(&'static str, String)> {
    vec![("x-install-id", install_id.to_owned())]
}

pub(crate) fn site_host() -> Option<String> {
    crate::account::site_url().host_str().map(str::to_owned)
}

// ! The dashboard opens this address in a button with no variable in its
// label: an absolute URL on the product site (`account::site_link`), or
// dropped, so a crafted response can never point the button elsewhere.
pub(crate) fn valid_web_url(url: Option<String>) -> Option<String> {
    crate::account::site_link(&url?)
}

// ! An item's `version` goes up only when its content changes (never for its
// live channels, status or link): two answers with the same versions hold the
// same items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemVersion {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_at: Option<Timestamp>,
}

pub(crate) fn parse_item_version(record: &Value) -> Option<ItemVersion> {
    Some(ItemVersion {
        version: record["version"].as_u64().map(saturated)?,
        changed_at: parse_time(&record["changedAt"]),
    })
}

// ! `None` as soon as one item has no version: its content can then only be
// compared whole.
pub(crate) fn item_versions<'a>(
    keys: impl Iterator<Item = &'a str>,
    versions: &std::collections::HashMap<String, ItemVersion>,
) -> Option<Vec<(&'a str, u32)>> {
    keys.map(|key| versions.get(key).map(|item| (key, item.version)))
        .collect()
}

#[derive(Debug, Clone)]
pub(crate) struct CampaignChannels {
    pub(crate) read_at: Timestamp,
    pub(crate) channels: Vec<Channel>,
}

fn parse_live_channel(record: &Value) -> Option<Channel> {
    let login = record["login"].as_str()?.to_owned();
    let display_name = record["displayName"].as_str().unwrap_or(&login).to_owned();

    Some(Channel {
        id: record["id"].as_str()?.to_owned(),
        login,
        display_name,
        avatar_url: record["profileImageUrl"].as_str().map(str::to_owned),
        live: true,
        broadcast_id: record["streamId"].as_str().map(str::to_owned),
        viewers: record["viewers"].as_u64(),
        category: Some(Category {
            id: record["gameId"].as_str()?.to_owned(),
            name: record["gameName"].as_str()?.to_owned(),
            slug: None,
            box_art_url: None,
        }),
        title: None,
        drops_enabled: record["dropsEnabled"].as_bool().unwrap_or(false),
    })
}

// ! `liveChannelsReadAt` is `null` when the campaign was never read: a campaign
// with no entry here falls back to the miner's own lookup, same as a stale one.
pub(crate) fn parse_campaign_channels(record: &Value) -> Option<CampaignChannels> {
    parse_first_channels(record, usize::MAX)
}

pub(crate) fn parse_first_channels(record: &Value, most: usize) -> Option<CampaignChannels> {
    let read_at = record["liveChannelsReadAt"]
        .as_str()
        .and_then(|v| v.parse::<Timestamp>().ok())?;
    let entries = record["liveChannels"].as_array();
    let total = entries.map_or(0, Vec::len).min(most);
    let channels: Vec<Channel> = entries
        .into_iter()
        .flatten()
        .take(most)
        .filter_map(parse_live_channel)
        .collect();

    note_left_out("catalogue live channels", total, channels.len());

    Some(CampaignChannels { read_at, channels })
}

pub(crate) fn shuffle_key(install_id: &str, channel_id: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();

    hasher.update(install_id.as_bytes());
    hasher.update(b":");
    hasher.update(channel_id.as_bytes());

    hasher.finalize().into()
}
