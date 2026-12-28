use serde_json::{json, Value};

use super::operations::Operation;
use super::{text, values, TwitchHttp};
use crate::domain::{Channel, SearchCategory, SearchChannel};
use crate::error::Result;

pub async fn suggestions(
    http: &TwitchHttp,
    fragment: &str,
) -> Result<(Vec<SearchCategory>, Vec<SearchChannel>)> {
    let answer = http
        .post_operation(
            None,
            &super::identity::AccountIdentity::default(),
            Operation::SearchSuggestions,
            None,
            &Operation::SearchSuggestions.request(json!({
                "requestID": miner_kit::ids::random_hex(16),
                "queryFragment": fragment,
                "withOfflineChannelContent": true,
            })),
            || true,
        )
        .await?;

    Ok(parse(&answer.checked(Operation::SearchSuggestions)?))
}

pub(crate) fn parse(body: &Value) -> (Vec<SearchCategory>, Vec<SearchChannel>) {
    let mut categories = Vec::new();
    let mut channels = Vec::new();

    for edge in values(&body["data"]["searchSuggestions"]["edges"]) {
        let node = &edge["node"];
        let content = &node["content"];
        let Some(name) = text(&node["text"]) else {
            continue;
        };

        match content["__typename"].as_str() {
            Some("SearchSuggestionCategory") => {
                let Some(id) = text(&content["game"]["id"]).or_else(|| text(&content["id"])) else {
                    continue;
                };

                categories.push(SearchCategory {
                    id,
                    name,
                    slug: text(&content["game"]["slug"]),
                    box_art_url: text(&content["boxArtURL"]),
                });
            }
            Some("SearchSuggestionChannel") => {
                let (Some(id), Some(login)) = (text(&content["id"]), text(&content["login"]))
                else {
                    continue;
                };

                channels.push(SearchChannel {
                    id,
                    login,
                    display_name: name,
                    avatar_url: text(&content["profileImageURL"])
                        .map(|url| url.replace("-50x50.", "-70x70.")),
                    live: content["isLive"].as_bool().unwrap_or(false),
                    verified: content["isVerified"].as_bool().unwrap_or(false),
                });
            }
            _ => {}
        }
    }

    (categories, channels)
}

// ! Twitch's suggestions can leave out the channel whose exact login was typed
// (an offline one): read apart, it comes first.
pub(crate) fn exact_first(
    mut channels: Vec<SearchChannel>,
    exact: Option<Channel>,
) -> Vec<SearchChannel> {
    let Some(exact) = exact else {
        return channels;
    };

    let found = match channels.iter().position(|c| c.login == exact.login) {
        Some(at) => channels.remove(at),
        None => SearchChannel {
            id: exact.id,
            login: exact.login,
            display_name: exact.display_name,
            avatar_url: exact.avatar_url,
            live: exact.live,
            verified: false,
        },
    };

    channels.insert(0, found);
    channels
}
