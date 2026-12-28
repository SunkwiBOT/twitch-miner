// ! The user's Steam libraries, one per Steam account: each one linked on the
// site (read there with the site's own key), plus the one of the user's own
// Steam Web API key and SteamID64, then mapped to Twitch categories by the
// product API's own table (`GET /games/steam-map`, signed in to the site
// only). The user's key never leaves for anything else than Steam itself.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use jiff::Timestamp;
use miner_kit::account::{AccessToken, Error as KitError, Session};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use url::Url;

use crate::config::{is_steam_id, CategoryEntry, SteamSettings};
use crate::requests::{url_target, RequestKind, RequestLog};
use crate::steam_links::SteamLink;

pub const STEAM_API_URL: &str = "https://api.steampowered.com";
const OWNED_GAMES_PATH: &str = "IPlayerService/GetOwnedGames/v1/";
const PLAYER_SUMMARIES_PATH: &str = "ISteamUser/GetPlayerSummaries/v2/";
// ! Where Steam serves the `img_icon_url` hash of an owned game.
const ICON_BASE_URL: &str = "https://media.steampowered.com/steamcommunity/public/images/apps";
pub const STEAM_MAP_PATH: &str = "games/steam-map";
// ! The product API's cap on app ids per request.
pub const STEAM_MAP_BATCH: usize = 100;
// ! A library changes rarely: read again every 6 hours, or when its settings change.
pub const LIBRARY_REFRESH: Duration = Duration::from_secs(6 * 60 * 60);
// ! After Steam, the site or the map failed; longer than the map's 5 minutes per batch, so a retry is not refused.
pub const LIBRARY_RETRY: Duration = Duration::from_secs(15 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const NAME_MAX_CHARS: usize = 200;
const ID_MAX_CHARS: usize = 32;
const URL_MAX_CHARS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SteamProblem {
    // ! Steam refused the key (wrong, revoked) or the SteamID64.
    KeyRefused,
    // ! Steam answered without the games: the profile's game details are not public.
    LibraryPrivate,
    SteamUnreachable,
    MapUnreachable,
    // ! The product API maps for a signed-in site account only: the games
    // mapped by an earlier read keep their Twitch game, the others wait.
    MapSignInNeeded,
    // ! The site could not tell its linked Steam accounts.
    SiteUnreachable,
}

// ! Where a library was read: the user's own key wins over the site's link
// of the same Steam account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SteamSource {
    Site,
    Key,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAccount {
    pub steam_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persona_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

impl SteamAccount {
    pub fn new(steam_id: &str) -> Self {
        Self {
            steam_id: steam_id.to_owned(),
            persona_name: None,
            avatar_url: None,
        }
    }

    // ! How the journal names it: its Steam name, else its SteamID64.
    pub fn shown_name(&self) -> &str {
        self.persona_name.as_deref().unwrap_or(&self.steam_id)
    }
}

// ! An owned game, with the Twitch game the product API maps it to when it knows one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SteamOwnedGameType")]
pub struct SteamOwnedGame {
    pub app_id: u32,
    pub name: String,
    pub playtime_minutes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub icon_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub twitch_game_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub twitch_game_name: Option<String>,
}

// ! A Twitch game the library owns, once even when several Steam apps map to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SteamGameType")]
pub struct SteamGame {
    pub steam_app_id: u32,
    pub twitch_game_id: String,
    pub twitch_game_name: String,
}

impl SteamGame {
    pub fn category(&self) -> CategoryEntry {
        CategoryEntry {
            name: self.twitch_game_name.clone(),
            id: Some(self.twitch_game_id.clone()),
            box_art_url: None,
        }
    }
}

// ! One Steam account's library as last read. A private profile or a refused
// key owns nothing and says why; a read that failed on the way keeps the
// games of the read before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamLibrary {
    pub source: SteamSource,
    pub account: SteamAccount,
    pub games: Vec<SteamOwnedGame>,
    // ! When Steam was last read for it; `None`: never yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<SteamProblem>,
}

// ! Every library last read, kept across restarts: a miner stopped for less
// than `LIBRARY_REFRESH` starts with them instead of reading again.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SteamLibraries {
    // ! The site's Steam accounts, in the site's order.
    pub site: Vec<SteamLibrary>,
    // ! When the site last told its list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_read_at: Option<Timestamp>,
    // ! The one of the user's own key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<SteamLibrary>,
}

impl SteamLibraries {
    // ! Each Steam account once, the site's order then the key's: the key's
    // library takes the place of the site's of the same Steam account.
    pub fn links(&self) -> Vec<&SteamLibrary> {
        let key = self.key.as_ref();
        let same =
            |site: &SteamLibrary| key.filter(|key| key.account.steam_id == site.account.steam_id);
        let mut links: Vec<&SteamLibrary> = self
            .site
            .iter()
            .map(|site| same(site).unwrap_or(site))
            .collect();

        if let Some(key) = key.filter(|_| !self.site.iter().any(|site| same(site).is_some())) {
            links.push(key);
        }

        links
    }

    pub fn find(&self, steam_id: &str) -> Option<&SteamLibrary> {
        self.links()
            .into_iter()
            .find(|link| link.account.steam_id == steam_id)
    }
}

// ! Each Steam account's Twitch games by its SteamID64, by Twitch name: an
// account's « Owned Steam games » row takes those of its `steam_links`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OwnedGames {
    pub by_link: BTreeMap<String, Vec<CategoryEntry>>,
}

impl OwnedGames {
    pub fn of(libraries: &SteamLibraries) -> Self {
        Self {
            by_link: libraries
                .links()
                .into_iter()
                .map(|library| {
                    (
                        library.account.steam_id.clone(),
                        library
                            .twitch_games()
                            .iter()
                            .map(SteamGame::category)
                            .collect(),
                    )
                })
                .collect(),
        }
    }

    // ! The games of every Steam account in `links`, each Twitch game once,
    // by name.
    pub fn of_account(&self, links: &[String]) -> Vec<CategoryEntry> {
        let mut games: Vec<CategoryEntry> = Vec::new();

        for game in links.iter().filter_map(|id| self.by_link.get(id)).flatten() {
            if !games.iter().any(|known| known.same_category(game)) {
                games.push(game.clone());
            }
        }

        games.sort_by(|a, b| a.name.cmp(&b.name));

        games
    }
}

impl SteamLibrary {
    // ! By Twitch name, each Twitch game once.
    pub fn twitch_games(&self) -> Vec<SteamGame> {
        let mut games: Vec<SteamGame> = self
            .games
            .iter()
            .filter_map(|game| {
                Some(SteamGame {
                    steam_app_id: game.app_id,
                    twitch_game_id: game.twitch_game_id.clone()?,
                    twitch_game_name: game.twitch_game_name.clone()?,
                })
            })
            .collect();

        games.sort_by(|a, b| {
            a.twitch_game_name
                .cmp(&b.twitch_game_name)
                .then(a.twitch_game_id.cmp(&b.twitch_game_id))
        });
        games.dedup_by(|a, b| a.twitch_game_id == b.twitch_game_id);

        games
    }
}

// ! Each game takes the Twitch game `known` has for its app: the union
// just mapped, or for a read the product API could not map, the games read
// before.
pub fn map_like<'a>(
    known: impl IntoIterator<Item = &'a SteamOwnedGame>,
    games: &mut [SteamOwnedGame],
) {
    let known: HashMap<u32, &SteamOwnedGame> = known
        .into_iter()
        .filter(|game| game.twitch_game_id.is_some())
        .map(|game| (game.app_id, game))
        .collect();

    for game in games {
        if let Some(before) = known.get(&game.app_id) {
            game.twitch_game_id.clone_from(&before.twitch_game_id);
            game.twitch_game_name.clone_from(&before.twitch_game_name);
        }
    }
}

fn clipped(text: &str) -> String {
    text.trim().chars().take(NAME_MAX_CHARS).collect()
}

fn https_url(url: Option<String>) -> Option<String> {
    url.filter(|url| url.starts_with("https://") && url.chars().count() <= URL_MAX_CHARS)
}

// ! The site's games, unmapped, each app once.
pub fn site_games(link: &SteamLink) -> Vec<SteamOwnedGame> {
    let mut games: Vec<SteamOwnedGame> = link
        .games
        .iter()
        .cloned()
        .map(|game| SteamOwnedGame {
            app_id: game.app_id,
            name: clipped(&game.name),
            playtime_minutes: game.playtime_minutes,
            icon_url: https_url(game.icon_url),
            twitch_game_id: None,
            twitch_game_name: None,
        })
        .collect();

    each_app_once(&mut games);

    games
}

// ! `None`: not a SteamID64, never read.
pub fn site_account(link: &SteamLink) -> Option<SteamAccount> {
    let steam_id = link.steam_id.trim();

    is_steam_id(steam_id).then(|| SteamAccount {
        steam_id: steam_id.to_owned(),
        persona_name: link
            .persona_name
            .as_deref()
            .map(clipped)
            .filter(|name| !name.is_empty()),
        avatar_url: https_url(link.avatar_url.clone()),
    })
}

// ! A site link's library, unmapped: a private profile owns nothing and says so.
pub fn site_library(link: &SteamLink, now: Timestamp) -> Option<SteamLibrary> {
    let account = site_account(link)?;

    Some(SteamLibrary {
        source: SteamSource::Site,
        account,
        games: if link.games_visible {
            site_games(link)
        } else {
            Vec::new()
        },
        read_at: Some(link.refreshed_at.unwrap_or(now)),
        problem: (!link.games_visible).then_some(SteamProblem::LibraryPrivate),
    })
}

pub fn each_app_once(games: &mut Vec<SteamOwnedGame>) {
    games.sort_by_key(|game| game.app_id);
    games.dedup_by_key(|game| game.app_id);
}

#[derive(Deserialize)]
struct OwnedGamesAnswer {
    response: OwnedGamesResponse,
}

#[derive(Deserialize)]
struct OwnedGamesResponse {
    games: Option<Vec<OwnedGame>>,
}

#[derive(Deserialize)]
struct OwnedGame {
    appid: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    playtime_forever: u64,
    #[serde(default)]
    img_icon_url: String,
}

impl OwnedGame {
    fn into_owned(self) -> SteamOwnedGame {
        let icon = (!self.img_icon_url.is_empty()
            && self.img_icon_url.len() <= ID_MAX_CHARS * 2
            && self.img_icon_url.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| format!("{ICON_BASE_URL}/{}/{}.jpg", self.appid, self.img_icon_url));

        SteamOwnedGame {
            app_id: self.appid,
            name: clipped(&self.name),
            playtime_minutes: self.playtime_forever,
            icon_url: icon,
            twitch_game_id: None,
            twitch_game_name: None,
        }
    }
}

#[derive(Deserialize)]
struct PlayersAnswer {
    response: PlayersResponse,
}

#[derive(Deserialize)]
struct PlayersResponse {
    #[serde(default)]
    players: Vec<Player>,
}

#[derive(Deserialize)]
struct Player {
    steamid: String,
    #[serde(default)]
    personaname: String,
    #[serde(default)]
    avatarfull: Option<String>,
}

#[derive(Deserialize)]
struct MapAnswer {
    games: Vec<MappedGame>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MappedGame {
    steam_app_id: u32,
    twitch_game_id: String,
    twitch_game_name: String,
}

impl MappedGame {
    // ! A Twitch id and a name of sane size.
    fn fits(&self) -> bool {
        let id = self.twitch_game_id.trim();
        let name = self.twitch_game_name.trim();

        !id.is_empty()
            && id.len() <= ID_MAX_CHARS
            && id.chars().all(|c| c.is_ascii_digit())
            && !name.is_empty()
            && name.chars().count() <= NAME_MAX_CHARS
    }
}

pub struct SteamClient {
    http: reqwest::Client,
    steam: Url,
    api: Url,
    headers: Vec<(&'static str, String)>,
    requests: RequestLog,
}

impl SteamClient {
    // ! `api`: the product API's root; `headers`: the same as the catalogue's.
    pub fn new(
        http: reqwest::Client,
        steam: Url,
        api: Url,
        headers: Vec<(&'static str, String)>,
        requests: RequestLog,
    ) -> Self {
        Self {
            http,
            steam,
            api,
            headers,
            requests,
        }
    }

    fn endpoint(base: &Url, path: &str) -> Url {
        let mut url = base.clone();

        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().extend(path.split('/'));
        }

        url
    }

    // ! With the user's own key, unmapped, each app once.
    pub async fn owned_games(
        &self,
        settings: &SteamSettings,
    ) -> Result<Vec<SteamOwnedGame>, SteamProblem> {
        let mut url = Self::endpoint(&self.steam, OWNED_GAMES_PATH);

        url.query_pairs_mut()
            .append_pair("key", &settings.api_key)
            .append_pair("steamid", &settings.steam_id)
            .append_pair("include_appinfo", "1")
            .append_pair("include_played_free_games", "1")
            .append_pair("format", "json");

        let response = self
            .requests
            .start(RequestKind::Steam, url_target(&url))
            .send(self.http.get(url).timeout(REQUEST_TIMEOUT))
            .await
            .map_err(|_| SteamProblem::SteamUnreachable)?;
        let status = response.status();

        if matches!(status.as_u16(), 400 | 401 | 403) {
            return Err(SteamProblem::KeyRefused);
        }

        if !status.is_success() {
            return Err(SteamProblem::SteamUnreachable);
        }

        let answer: OwnedGamesAnswer = response
            .json()
            .await
            .map_err(|_| SteamProblem::SteamUnreachable)?;
        let mut games: Vec<SteamOwnedGame> = answer
            .response
            .games
            .ok_or(SteamProblem::LibraryPrivate)?
            .into_iter()
            .map(OwnedGame::into_owned)
            .collect();

        each_app_once(&mut games);

        Ok(games)
    }

    // ! The key's Steam account with its name and picture; only its SteamID64
    // when Steam does not tell them, which never stops the library's read.
    pub async fn player(&self, settings: &SteamSettings) -> SteamAccount {
        let mut account = SteamAccount::new(&settings.steam_id);
        let mut url = Self::endpoint(&self.steam, PLAYER_SUMMARIES_PATH);

        url.query_pairs_mut()
            .append_pair("key", &settings.api_key)
            .append_pair("steamids", &settings.steam_id)
            .append_pair("format", "json");

        let answer = match self
            .requests
            .start(RequestKind::Steam, url_target(&url))
            .send(self.http.get(url).timeout(REQUEST_TIMEOUT))
            .await
        {
            Ok(response) if response.status().is_success() => {
                response.json::<PlayersAnswer>().await.ok()
            }
            _ => None,
        };

        if let Some(player) = answer.and_then(|answer| {
            answer
                .response
                .players
                .into_iter()
                .find(|player| player.steamid == settings.steam_id)
        }) {
            account.persona_name =
                Some(clipped(&player.personaname)).filter(|name| !name.is_empty());
            account.avatar_url = https_url(player.avatarfull);
        }

        account
    }

    // ! Fills each game's Twitch game the product API knows, a batch at a
    // time, with the site's sign-in token, the same one the catalogue carries:
    // none (signed out, revoked, locked) asks nothing. A refused token is
    // renewed once, as for the session's own calls.
    pub async fn map(
        &self,
        games: &mut [SteamOwnedGame],
        session: Option<&Session>,
    ) -> Result<(), SteamProblem> {
        if games.is_empty() {
            return Ok(());
        }

        let session = session.ok_or(SteamProblem::MapSignInNeeded)?;
        let mut token = map_token(session.access_token().await)?;

        for chunk in games.chunks_mut(STEAM_MAP_BATCH) {
            let asked: Vec<u32> = chunk.iter().map(|game| game.app_id).collect();
            let answer = match self.map_batch(&asked, &token).await? {
                Some(answer) => answer,
                None => {
                    token = map_token(session.renew_rejected(&token).await)?;

                    self.map_batch(&asked, &token)
                        .await?
                        .ok_or(SteamProblem::MapSignInNeeded)?
                }
            };

            for mapped in answer {
                if let Some(game) = chunk
                    .iter_mut()
                    .find(|game| game.app_id == mapped.steam_app_id)
                {
                    game.twitch_game_id = Some(mapped.twitch_game_id.trim().to_owned());
                    game.twitch_game_name = Some(mapped.twitch_game_name.trim().to_owned());
                }
            }
        }

        Ok(())
    }

    // ! `None`: the product API refused the token (401).
    async fn map_batch(
        &self,
        app_ids: &[u32],
        token: &AccessToken,
    ) -> Result<Option<Vec<MappedGame>>, SteamProblem> {
        let mut url = Self::endpoint(&self.api, STEAM_MAP_PATH);
        let list = app_ids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");

        url.query_pairs_mut().append_pair("appIds", &list);

        let mut request = self
            .http
            .get(url.clone())
            .timeout(REQUEST_TIMEOUT)
            .bearer_auth(token.expose());

        for (name, value) in &self.headers {
            request = request.header(*name, value);
        }

        let response = self
            .requests
            .start(RequestKind::Steam, url_target(&url))
            .send(request)
            .await
            .map_err(|_| SteamProblem::MapUnreachable)?;
        let status = response.status();

        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Ok(None);
        }

        if !status.is_success() {
            return Err(SteamProblem::MapUnreachable);
        }

        let answer: MapAnswer = response
            .json()
            .await
            .map_err(|_| SteamProblem::MapUnreachable)?;

        Ok(Some(
            answer.games.into_iter().filter(MappedGame::fits).collect(),
        ))
    }
}

fn map_token(token: Result<AccessToken, KitError>) -> Result<AccessToken, SteamProblem> {
    match token {
        Ok(token) => Ok(token),
        Err(KitError::SignedOut | KitError::Revoked) => Err(SteamProblem::MapSignInNeeded),
        Err(error) => {
            tracing::warn!(%error, "no site token to map the Steam games");

            Err(SteamProblem::MapUnreachable)
        }
    }
}
