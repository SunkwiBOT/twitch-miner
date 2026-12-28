use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use serde_json::{json, Value};

use super::operations::{directory_variables, Operation};
use super::{gql_error, note_left_out, parse_time, text, values, TwitchClient, TwitchHttp};
use crate::domain::{Category, Channel};
use crate::error::{Error, Result};

pub const DIRECTORY_LIMIT: usize = 30;
// ! A sitewide Twitch event or global badge campaign has no broadcaster
// opt-in to narrow it down: `limit` asks for Twitch's own accepted ceiling
// for this query (101 is refused with "argument 'first' value must be
// between 1 and 100", measured live); a single read at 100 answered with
// ~93-98 channels across several categories and several repeats (never
// the full 100, `hasNextPage` stays true), still far above the 30 a
// filtered Drops read gets, with no extra request either way.
pub const SITEWIDE_DIRECTORY_LIMIT: usize = 100;

pub(crate) const LOOKUP_BATCH: usize = 20;

impl TwitchClient {
    pub async fn channel(&self, login: &str) -> Result<Option<Channel>> {
        let response = self
            .gql(Operation::StreamInfo, json!({"channel": login}))
            .await?;

        read_one(login, &response)
    }

    pub async fn channels(&self, logins: &[String]) -> Result<BatchRead> {
        let mut out = BatchRead::default();

        for chunk in logins.chunks(LOOKUP_BATCH) {
            let response = self
                .gql_batch(
                    Operation::StreamInfo,
                    chunk.iter().map(|login| json!({"channel": login})),
                )
                .await?;
            let items = response
                .as_array()
                .ok_or_else(|| Error::InvalidResponse("batch must be an array".into()))?;
            let read = read_batch(chunk, items);

            if !read.unchecked.is_empty() {
                tracing::debug!(
                    count = read.unchecked.len(),
                    "channels left unread in a batch"
                );
            }

            out.channels.extend(read.channels);
            out.unchecked.extend(read.unchecked);
        }

        Ok(out)
    }

    // ! Asked with the account's token: without it, Twitch leaves out the
    // campaigns linked to an account.
    pub async fn available_drops(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Vec<String>>> {
        let mut found = HashMap::new();

        for chunk in channel_ids.chunks(LOOKUP_BATCH) {
            let response = self
                .gql_batch(
                    Operation::AvailableDrops,
                    chunk.iter().map(|id| json!({"channelID": id})),
                )
                .await?;
            let items = response
                .as_array()
                .ok_or_else(|| Error::InvalidResponse("batch must be an array".into()))?;

            let before = found.len();

            found.extend(items.iter().filter_map(parse_available_drops));
            note_left_out("available drops", items.len(), found.len() - before);
        }

        Ok(found)
    }

    // ! Only the channels this account is banned or timed out from, each with
    // the end of its timeout (`None`: a ban, until lifted).
    pub async fn channel_bans(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Option<Timestamp>>> {
        let mut bans = HashMap::new();

        for chunk in channel_ids.chunks(LOOKUP_BATCH) {
            let response = self
                .gql(Operation::ChannelBans, json!({"ids": chunk}))
                .await?;

            if let Some(error) = gql_error(Operation::ChannelBans, &response) {
                return Err(error);
            }

            bans.extend(parse_channel_bans(&response));
        }

        Ok(bans)
    }

    // ! By channel id. A channel missing here is one Twitch no longer knows.
    pub async fn channel_names(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, ChannelName>> {
        let mut names = HashMap::new();

        for chunk in channel_ids.chunks(LOOKUP_BATCH) {
            let response = self
                .gql(Operation::ChannelNames, json!({"ids": chunk}))
                .await?;

            names.extend(parse_channel_names(&response)?);
        }

        Ok(names)
    }

    // ! By broadcast id.
    pub async fn stream_starts(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Timestamp>> {
        let mut starts = HashMap::new();

        for chunk in channel_ids.chunks(LOOKUP_BATCH) {
            let response = self
                .gql(Operation::StreamStarts, json!({"ids": chunk}))
                .await?;

            starts.extend(parse_stream_starts(&response));
        }

        Ok(starts)
    }

    pub async fn profile(&self) -> Result<Profile> {
        let response = self.gql(Operation::CurrentUser, Value::Null).await?;

        parse_profile(&response)
    }

    // ! Twitch leaves names and pictures out of the follow list: they are looked
    // up in batches.
    pub async fn followed_channels(&self, max: usize) -> Result<Vec<Channel>> {
        let mut found = self.follows(max).await?.channels;
        let bare: Vec<String> = found
            .iter()
            .filter(|channel| channel.avatar_url.is_none())
            .map(|channel| channel.login.clone())
            .collect();

        if !bare.is_empty() {
            let mut looked: HashMap<String, Channel> = self
                .channels(&bare)
                .await?
                .channels
                .into_iter()
                .map(|channel| (channel.login.clone(), channel))
                .collect();

            for channel in &mut found {
                if let Some(full) = looked.remove(&channel.login) {
                    *channel = full;
                }
            }
        }

        Ok(found)
    }

    pub async fn follows(&self, max: usize) -> Result<FollowsRead> {
        let mut walk = FollowsWalk::default();
        let mut cursor = String::new();

        loop {
            let response = self
                .gql(Operation::ChannelFollows, json!({"cursor": cursor}))
                .await?;

            match walk.page(&response["data"]["user"]["follows"], max)? {
                Some(next) => cursor = next,
                None => break,
            }
        }

        let complete = walk.complete && walk.found.len() < max;

        walk.found.truncate(max);

        Ok(FollowsRead {
            channels: walk.found,
            complete,
        })
    }

    pub async fn category_directory(
        &self,
        category: &Category,
        drops_enabled: bool,
    ) -> Result<Vec<Channel>> {
        let limit = if drops_enabled {
            DIRECTORY_LIMIT
        } else {
            SITEWIDE_DIRECTORY_LIMIT
        };
        let response = self
            .gql(
                Operation::GameDirectory,
                directory_variables(&category.slug(), limit, drops_enabled),
            )
            .await?;
        let game_node = &response["data"]["game"];

        if game_node.is_null() {
            return Err(Error::InvalidResponse(
                "the directory has no such category".into(),
            ));
        }

        let resolved = Category {
            id: text(&game_node["id"]).unwrap_or_else(|| category.id.clone()),
            name: text(&game_node["displayName"])
                .or_else(|| text(&game_node["name"]))
                .unwrap_or_else(|| category.name.clone()),
            slug: text(&game_node["slug"]).or_else(|| category.slug.clone()),
            box_art_url: category.box_art_url.clone(),
        };

        let edges: Vec<&Value> = values(&game_node["streams"]["edges"]).collect();
        let channels: Vec<Channel> = edges
            .iter()
            .filter_map(|edge| parse_directory_node(&edge["node"], &resolved))
            .collect();

        note_left_out("directory channels", edges.len(), channels.len());

        Ok(channels)
    }
}

// ! `complete`: every page was read, every channel on them understood, and the caller's limit not
// reached. Only then does a channel missing from the list mean it is no longer followed.
#[derive(Debug, Clone, Default)]
pub struct FollowsRead {
    pub channels: Vec<Channel>,
    pub complete: bool,
}

// ! Two pages in a row adding no channel end the walk as a failed read.
const FOLLOWS_IDLE_PAGES_MAX: u8 = 2;

// ! The followed channels page after page: a cursor Twitch gives twice, or
// pages that add nothing, end it as a failed read (the last good list is
// kept by the caller) instead of asking forever.
#[derive(Default)]
pub(crate) struct FollowsWalk {
    pub(crate) found: Vec<Channel>,
    logins: HashSet<String>,
    cursors: HashSet<String>,
    idle: u8,
    unread: bool,
    pub(crate) complete: bool,
}

impl FollowsWalk {
    pub(crate) fn page(&mut self, follows: &Value, max: usize) -> Result<Option<String>> {
        if follows.is_null() {
            return Err(Error::InvalidResponse("follows".into()));
        }

        let (mut edges, mut added, mut last) = (0, 0, None);

        for edge in values(&follows["edges"]) {
            edges += 1;

            if let Some(channel) = parse_follow(&edge["node"]) {
                if self.logins.insert(channel.login.clone()) {
                    self.found.push(channel);
                    added += 1;
                }
            } else {
                self.unread = true;
            }

            last = text(&edge["cursor"]).or(last);
        }

        note_left_out("follows", edges, added);

        let has_next = follows["pageInfo"]["hasNextPage"].as_bool();
        let more = has_next.unwrap_or(false);

        self.complete = has_next == Some(false) && !self.unread;

        let Some(next) = last.filter(|_| more && self.found.len() < max) else {
            return Ok(None);
        };

        if !self.cursors.insert(next.clone()) {
            return Err(Error::InvalidResponse(
                "follows: a page came back twice".into(),
            ));
        }

        self.idle = if added == 0 { self.idle + 1 } else { 0 };

        if self.idle >= FOLLOWS_IDLE_PAGES_MAX {
            return Err(Error::InvalidResponse(
                "follows: pages with no new channel".into(),
            ));
        }

        Ok(Some(next))
    }
}

pub async fn lookup_public(
    http: &TwitchHttp,
    identity: &super::identity::AccountIdentity,
    login: &str,
) -> Result<Option<Channel>> {
    let body = http
        .post_operation(
            None,
            identity,
            Operation::StreamInfo,
            None,
            &Operation::StreamInfo.request(json!({"channel": login})),
            || true,
        )
        .await?
        .body;

    read_one(login, &body)
}

// ! The signed-in account as Twitch names it now, read with its own token: whatever its login
// became, it is the same account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub login: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
}

pub(crate) fn parse_profile(response: &Value) -> Result<Profile> {
    let user = &response["data"]["currentUser"];
    let Some(login) = text(&user["login"]) else {
        return Err(gql_error(Operation::CurrentUser, response)
            .unwrap_or_else(|| Error::InvalidResponse("currentUser missing".into())));
    };

    Ok(Profile {
        display_name: text(&user["displayName"]).unwrap_or_else(|| login.clone()),
        avatar_url: text(&user["profileImageURL"]),
        login,
    })
}

pub(crate) fn parse_channel_bans(response: &Value) -> HashMap<String, Option<Timestamp>> {
    values(&response["data"]["users"])
        .filter_map(|user| {
            let ban = &user["self"]["banStatus"];

            if !ban.is_object() {
                return None;
            }

            let until = if ban["isPermanent"].as_bool().unwrap_or(false) {
                None
            } else {
                parse_time(&ban["expiresAt"])
            };

            Some((text(&user["id"])?, until))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelName {
    pub login: String,
    pub display_name: String,
}

fn parse_channel_names(response: &Value) -> Result<HashMap<String, ChannelName>> {
    if let Some(error) = gql_error(Operation::ChannelNames, response) {
        return Err(error);
    }

    let users = response["data"]["users"]
        .as_array()
        .ok_or_else(|| Error::InvalidResponse("users missing".into()))?;

    Ok(users
        .iter()
        .filter_map(|user| {
            let login = crate::logins::normalize_login(&text(&user["login"])?)?;

            Some((
                text(&user["id"])?,
                ChannelName {
                    display_name: text(&user["displayName"]).unwrap_or_else(|| login.clone()),
                    login,
                },
            ))
        })
        .collect())
}

fn parse_stream_starts(response: &Value) -> impl Iterator<Item = (String, Timestamp)> + '_ {
    values(&response["data"]["users"]).filter_map(|user| {
        let stream = &user["stream"];

        Some((text(&stream["id"])?, parse_time(&stream["createdAt"])?))
    })
}

fn read_one(login: &str, body: &Value) -> Result<Option<Channel>> {
    let read = read_batch(&[login.to_owned()], std::slice::from_ref(body));

    if !read.unchecked.is_empty() {
        return Err(Error::InvalidResponse(
            "Twitch did not read the channel".into(),
        ));
    }

    Ok(read.channels.into_iter().next())
}

#[derive(Debug, Default, PartialEq)]
pub struct BatchRead {
    pub channels: Vec<Channel>,
    pub unchecked: Vec<String>,
}

// ! One item of a batch answer can carry an error of its own, with `user` null:
// that channel was not read, which says nothing about whether it exists.
pub(crate) fn read_batch(logins: &[String], items: &[Value]) -> BatchRead {
    let mut read = BatchRead::default();

    for (index, login) in logins.iter().enumerate() {
        let Some(item) = items.get(index) else {
            read.unchecked.push(login.clone());
            continue;
        };
        let user = &item["data"]["user"];
        let failed = has_errors(item) || item["data"].is_null();

        if !user.is_null() {
            read.channels.push(parse_user(user, login));
        } else if failed {
            read.unchecked.push(login.clone());
        }
    }

    read
}

pub async fn lookup_public_many(http: &TwitchHttp, logins: &[String]) -> Result<BatchRead> {
    let mut out = BatchRead::default();

    for chunk in logins.chunks(LOOKUP_BATCH) {
        let batch: Vec<Value> = chunk
            .iter()
            .map(|login| Operation::StreamInfo.request(json!({"channel": login})))
            .collect();
        let body = http
            .post_operation(
                None,
                &super::identity::AccountIdentity::default(),
                Operation::StreamInfo,
                None,
                &Value::Array(batch),
                || true,
            )
            .await?
            .body;
        let items = body
            .as_array()
            .ok_or_else(|| Error::InvalidResponse("batch must be an array".into()))?;
        let read = read_batch(chunk, items);

        out.channels.extend(read.channels);
        out.unchecked.extend(read.unchecked);
    }

    Ok(out)
}

fn has_errors(item: &Value) -> bool {
    item["errors"]
        .as_array()
        .is_some_and(|errors| !errors.is_empty())
}

// ! A list an error of the item left null says nothing about the channel's
// campaigns: the channel stays unasked rather than "offers none".
fn parse_available_drops(item: &Value) -> Option<(String, Vec<String>)> {
    let channel = &item["data"]["channel"];
    let id = text(&channel["id"])?;
    let list = &channel["viewerDropCampaigns"];

    if list.is_null() && has_errors(item) {
        return None;
    }

    let campaigns = values(list)
        .filter_map(|campaign| text(&campaign["id"]))
        .collect();

    Some((id, campaigns))
}

fn parse_follow(node: &Value) -> Option<Channel> {
    let login = text(&node["login"])?;

    Some(Channel {
        id: text(&node["id"]).unwrap_or_default(),
        display_name: text(&node["displayName"]).unwrap_or_else(|| login.clone()),
        avatar_url: text(&node["profileImageURL"]),
        login,
        ..Channel::default()
    })
}

fn parse_category(value: &Value) -> Option<Category> {
    let id = text(&value["id"])?;

    Some(Category {
        id,
        name: text(&value["displayName"]).or_else(|| text(&value["name"]))?,
        slug: text(&value["slug"]),
        box_art_url: text(&value["boxArtURL"]),
    })
}

fn parse_user(user: &Value, login: &str) -> Channel {
    let stream = &user["stream"];
    let live = text(&stream["id"]).is_some();

    Channel {
        id: text(&user["id"]).unwrap_or_default(),
        login: text(&user["login"]).unwrap_or_else(|| login.to_owned()),
        display_name: text(&user["displayName"]).unwrap_or_else(|| login.to_owned()),
        avatar_url: text(&user["profileImageURL"]),
        live,
        broadcast_id: text(&stream["id"]),
        viewers: stream["viewersCount"].as_u64(),
        category: if live {
            parse_category(&stream["game"])
                .or_else(|| parse_category(&user["broadcastSettings"]["game"]))
        } else {
            None
        },
        title: if live {
            text(&user["broadcastSettings"]["title"])
        } else {
            None
        },
        drops_enabled: false,
    }
}

fn parse_directory_node(node: &Value, category: &Category) -> Option<Channel> {
    let broadcaster = &node["broadcaster"];
    let login = text(&broadcaster["login"])?;

    Some(Channel {
        id: text(&broadcaster["id"])?,
        display_name: text(&broadcaster["displayName"]).unwrap_or_else(|| login.clone()),
        login,
        avatar_url: text(&broadcaster["profileImageURL"]),
        live: true,
        broadcast_id: text(&node["id"]),
        viewers: node["viewersCount"].as_u64(),
        category: Some(parse_category(&node["game"]).unwrap_or_else(|| category.clone())),
        title: text(&node["title"]),
        drops_enabled: true,
    })
}

// ! One aliased root field per login, and Twitch refuses a query with more
// than 15 of them.
const BANNER_BATCH: usize = 15;

const BANNERS_QUERY: &str = "ProfileBanners";

pub async fn banners(
    http: &TwitchHttp,
    logins: &[String],
) -> Result<Vec<(String, Option<String>)>> {
    let mut out = Vec::new();
    let mut failure = None;

    for chunk in logins.chunks(BANNER_BATCH) {
        match banner_batch(http, chunk).await {
            Ok(found) => out.extend(found),
            Err(error) => {
                tracing::debug!(%error, logins = chunk.len(), "banners not read");
                failure = Some(error);
            }
        }
    }

    match failure {
        Some(error) if out.is_empty() => Err(error),
        _ => Ok(out),
    }
}

async fn banner_batch(
    http: &TwitchHttp,
    chunk: &[String],
) -> Result<Vec<(String, Option<String>)>> {
    // ! The logins are written into the query's text: only a plain login may be.
    let (plain, odd): (Vec<&String>, Vec<&String>) = chunk
        .iter()
        .partition(|login| crate::logins::normalize_login(login).as_ref() == Some(*login));
    let mut out: Vec<(String, Option<String>)> =
        odd.into_iter().map(|login| (login.clone(), None)).collect();

    if plain.is_empty() {
        return Ok(out);
    }

    let fields: String = plain
        .iter()
        .enumerate()
        .map(|(index, login)| {
            format!("u{index}: user(login: \"{login}\") {{ login bannerImageURL }} ")
        })
        .collect();

    let body = http
        .post_gql(
            None,
            &super::identity::AccountIdentity::default(),
            BANNERS_QUERY,
            None,
            &json!({ "query": format!("query {{ {fields}}}") }),
        )
        .await?
        .body;

    out.extend(parse_banners(&body, &plain)?);

    Ok(out)
}

// ! A field Twitch failed to read is asked again next time, not kept an hour as "no banner".
pub(crate) fn parse_banners(
    body: &Value,
    logins: &[&String],
) -> Result<Vec<(String, Option<String>)>> {
    let mut failed = Vec::new();

    for error in values(&body["errors"]) {
        match error["path"][0].as_str() {
            Some(field) => failed.push(field),
            None => {
                return Err(Error::Gql {
                    operation: BANNERS_QUERY,
                    code: error["message"].as_str().unwrap_or("refused").to_owned(),
                })
            }
        }
    }

    if !body["data"].is_object() {
        return Err(Error::InvalidResponse("banners without data".into()));
    }

    Ok(logins
        .iter()
        .enumerate()
        .filter(|(index, _)| !failed.contains(&format!("u{index}").as_str()))
        .map(|(index, login)| {
            let banner = text(&body["data"][format!("u{index}")]["bannerImageURL"]);

            ((*login).clone(), banner)
        })
        .collect())
}
