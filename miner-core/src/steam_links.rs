// ! The Steam accounts the user linked on Twitch Alerts' site for their games
// (« Link another Steam account » on its account page): each one's SteamID64,
// profile and owned games, read by the site with its own Steam Web API key and
// cached there 6 hours.

use jiff::Timestamp;
use miner_kit::account::{read_json, Config, Error, Session};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use url::Url;

const LINKS_PATH: &str = "me/steam/links";
const REFRESH_PATH: &str = "me/steam/links/refresh";
// ! On the site, where the user signs in through Steam to link one more
// account for its games, never as a sign-in method.
const CONNECT_PATH: &str = "account/steam/connect";
const CONNECT_INTENT: (&str, &str) = ("intent", "library");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLinks {
    pub links: Vec<SteamLink>,
    // ! How often the site reads one Steam account again by hand at most.
    pub refresh_floor_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLink {
    pub steam_id: String,
    pub persona_name: Option<String>,
    pub avatar_url: Option<String>,
    // ! False when the profile's game details are private: `games` is then empty.
    pub games_visible: bool,
    #[serde(default)]
    pub games: Vec<SteamLinkGame>,
    // ! `None` until Steam first answered the site for this account.
    pub refreshed_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLinkGame {
    pub app_id: u32,
    pub name: String,
    #[serde(default)]
    pub playtime_minutes: u64,
    pub icon_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SteamLinkTarget<'a> {
    steam_id: &'a str,
}

fn target(steam_id: &str) -> Vec<u8> {
    serde_json::to_vec(&SteamLinkTarget { steam_id }).expect("a SteamID64 always serializes")
}

pub async fn read(session: &Session) -> Result<SteamLinks, Error> {
    read_json(session.send(Method::GET, LINKS_PATH, None).await?).await
}

// ! The site reads that Steam account again at most once every
// `refresh_floor_minutes`: sooner, it answers `Error::RateLimited` and
// `read` still gives the last read. A Steam account no longer linked is
// `Error::Status { status: 404 }`.
pub async fn refresh(session: &Session, steam_id: &str) -> Result<SteamLink, Error> {
    let body = Some(target(steam_id).into());

    read_json(session.send(Method::POST, REFRESH_PATH, body).await?).await
}

// ! Also succeeds when the site no longer links it.
pub async fn unlink(session: &Session, steam_id: &str) -> Result<(), Error> {
    let body = Some(target(steam_id).into());

    session.send(Method::DELETE, LINKS_PATH, body).await?;

    Ok(())
}

// ! Opened in the user's browser: the site's own session, never the app's token.
pub fn connect_url(config: &Config) -> Url {
    let mut url = config.site_url.clone();

    if let Ok(mut segments) = url.path_segments_mut() {
        segments.pop_if_empty().extend(CONNECT_PATH.split('/'));
    }

    url.query_pairs_mut()
        .append_pair(CONNECT_INTENT.0, CONNECT_INTENT.1);

    url
}
