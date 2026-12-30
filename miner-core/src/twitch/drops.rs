use std::collections::{HashMap, HashSet};
use std::future::Future;

use jiff::Timestamp;
use miner_kit::pace::spread_retry;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::creator_badges::{parse_event_progress, EventProgress};
use super::operations::Operation;
use super::{
    busy, gql_error, item_refusal, note_left_out, parse_time, saturated, text, values,
    TwitchClient, GQL_BACKOFF, SERVICE_ERRORS,
};
use crate::domain::{
    counted_minutes, Benefit, BenefitKind, Campaign, CampaignKind, CampaignStatus, Category,
    ChannelRef, Repeat, TimedDrop,
};
use crate::error::{Error, Result};

const EVENT_TRIGGERED: &str = "EVENT_TRIGGERED";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Award {
    pub at: Timestamp,
    pub count: u32,
}

#[derive(Default)]
pub struct Inventory {
    pub campaigns: Vec<Campaign>,
    pub awards: HashMap<String, Award>,
    // ! The reward's own name, by id: what dates a badge once its campaign is gone.
    pub names: HashMap<String, String>,
    // ! Twitch refused the list: `campaigns` are the only ones this read tells of, and one missing
    // from them may be under way all the same.
    pub partial: bool,
}

pub(crate) fn inventory_refused() -> Error {
    Error::Gql {
        operation: Operation::Inventory.name(),
        code: SERVICE_ERRORS[0].to_owned(),
    }
}

// ! The id Twitch gives a finished reward to claim.
pub fn claim_id(user_id: &str, campaign_id: &str, drop_id: &str) -> String {
    format!("{user_id}#{campaign_id}#{drop_id}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimOutcome {
    Claimed,
    // ! Accepted, with no game account linked: nothing is given, and the drop stays to claim. Twitch
    // says it for a reward that needs no link too, which it does give.
    NotLinked,
    AlreadyClaimed,
    Refused(String),
}

// ! The drop Twitch credits the account's current watch with, as its own
// counter has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropSession {
    pub drop_id: String,
    pub channel_id: Option<String>,
    // ! The credited channel's own names, read with its id: a channel this account does not
    // know is still told by name.
    pub channel_login: Option<String>,
    pub channel_name: Option<String>,
    pub current_minutes: u32,
    pub required_minutes: u32,
}

impl TwitchClient {
    // ! `refusing`: Twitch refused it last time.
    pub async fn inventory(&self, refusing: bool) -> Result<Inventory> {
        let mut inventory = tried_again(refusing, || async {
            let response = self.gql(Operation::Inventory, Value::Null).await?;

            parse_inventory_answer(&response)
        })
        .await?;

        self.mark_event_drops(&mut inventory.campaigns).await?;

        Ok(inventory)
    }

    // ! Asked only for a campaign holding a drop that asks no watch time nor subscription (the one
    // shape an event drop has), in one request. An unread answer leaves those drops as read: the
    // inventory is still good.
    async fn mark_event_drops(&self, campaigns: &mut [Campaign]) -> Result<()> {
        let asked: Vec<Value> = campaigns
            .iter()
            .filter(|campaign| {
                campaign
                    .drops
                    .iter()
                    .any(|drop| drop.required_minutes == 0 && drop.required_subs == 0)
            })
            .map(|campaign| json!({"id": campaign.id}))
            .collect();

        if asked.is_empty() {
            return Ok(());
        }

        match self.gql_batch(Operation::DropGroupTypes, asked).await {
            Ok(answers) => {
                let events = parse_event_group_ids(&answers);

                for drop in campaigns.iter_mut().flat_map(|c| c.drops.iter_mut()) {
                    drop.event_triggered = events.contains(&drop.id);
                }

                Ok(())
            }
            Err(Error::Unauthorized) => Err(Error::Unauthorized),
            Err(error) => {
                tracing::debug!(
                    login = %self.login,
                    %error,
                    "reward group types not read: the drops without watch time stay as read"
                );

                Ok(())
            }
        }
    }

    // ! By reward group (a time-based drop's id is its group's), one request for all these
    // campaigns. A group missing from the answer was not read.
    pub async fn drop_progress(
        &self,
        campaign_ids: &[String],
    ) -> Result<HashMap<String, Option<EventProgress>>> {
        let answers = self
            .gql_batch(
                Operation::DropProgress,
                campaign_ids.iter().map(|id| json!({ "id": id })),
            )
            .await?;

        Ok(parse_event_progress(&answers))
    }

    pub async fn claim_drop(&self, instance_id: &str) -> Result<ClaimOutcome> {
        let (response, resent) = self
            .gql_resent(
                Operation::ClaimDrop,
                json!({"input": {"dropInstanceID": instance_id}}),
            )
            .await?;

        if let Some(error) = gql_error(Operation::ClaimDrop, &response) {
            return Err(error);
        }

        Ok(claim_outcome(&response, resent))
    }

    pub async fn drop_session(&self, channel_id: &str) -> Result<Option<DropSession>> {
        let response = self
            .gql(
                Operation::DropCurrentSession,
                json!({"channelID": channel_id}),
            )
            .await?;

        parse_drop_session(&response)
    }
}

// ! A first refusal may be a passing hiccup: asked again at once, that one time.
pub(crate) async fn tried_again<F: Future<Output = Result<Inventory>>>(
    refusing: bool,
    mut read: impl FnMut() -> F,
) -> Result<Inventory> {
    let first = read().await;
    let refused = match &first {
        Ok(inventory) => inventory.partial,
        Err(error) => busy(error),
    };

    if refusing || !refused {
        return first;
    }

    tokio::time::sleep(spread_retry(GQL_BACKOFF)).await;

    read().await
}

// ! Sent again after a lost answer, "already claimed" is this very claim taken the first time.
pub(crate) fn claim_outcome(response: &Value, resent: bool) -> ClaimOutcome {
    let claim = &response["data"]["claimDropRewards"];

    match claim["status"].as_str() {
        Some("ELIGIBLE_FOR_ALL") if claim["isUserAccountConnected"] == false => {
            ClaimOutcome::NotLinked
        }
        Some("ELIGIBLE_FOR_ALL") => ClaimOutcome::Claimed,
        Some("DROP_INSTANCE_ALREADY_CLAIMED") if resent => ClaimOutcome::Claimed,
        Some("DROP_INSTANCE_ALREADY_CLAIMED") => ClaimOutcome::AlreadyClaimed,
        Some(other) => ClaimOutcome::Refused(other.to_owned()),
        None => ClaimOutcome::Refused("unknown".to_owned()),
    }
}

pub(crate) fn parse_drop_session(response: &Value) -> Result<Option<DropSession>> {
    let user = &response["data"]["currentUser"];

    if !user.is_object() {
        return Err(gql_error(Operation::DropCurrentSession, response)
            .unwrap_or_else(|| Error::InvalidResponse("currentUser missing".into())));
    }

    let session = &user["dropCurrentSession"];
    let (Some(drop_id), Some(current)) = (
        text(&session["dropID"]),
        session["currentMinutesWatched"].as_u64(),
    ) else {
        return Ok(None);
    };

    Ok(Some(DropSession {
        drop_id,
        channel_id: text(&session["channel"]["id"]),
        channel_login: text(&session["channel"]["name"]),
        channel_name: text(&session["channel"]["displayName"]),
        current_minutes: saturated(current),
        required_minutes: session["requiredMinutesWatched"]
            .as_u64()
            .map_or(0, saturated),
    }))
}

pub(crate) fn parse_inventory_answer(response: &Value) -> Result<Inventory> {
    let given = response
        .pointer("/data/currentUser/inventory")
        .filter(|v| v.is_object())
        .ok_or_else(|| Error::InvalidResponse("currentUser.inventory missing".into()))?;
    let mut inventory = parse_inventory(given);

    if item_refusal(response).is_some() {
        // ! A drop without its progress may be what Twitch failed to read.
        let whole: HashSet<&str> = values(&given["dropCampaignsInProgress"])
            .filter(|record| {
                record["timeBasedDrops"].is_array()
                    && values(&record["timeBasedDrops"]).all(|drop| drop["self"].is_object())
            })
            .filter_map(|record| record["id"].as_str())
            .collect();

        inventory
            .campaigns
            .retain(|campaign| whole.contains(campaign.id.as_str()));
        inventory.partial = true;
    }

    Ok(inventory)
}

// ! `totalCount` and `lastAwardedAt` cover every award of the reward id, in any
// campaign: Twitch reuses an id across the campaigns of a game.
pub fn parse_inventory(inventory: &Value) -> Inventory {
    let awards = values(&inventory["gameEventDrops"])
        .filter_map(|v| {
            Some((
                text(&v["id"])?,
                Award {
                    at: text(&v["lastAwardedAt"])?.parse::<Timestamp>().ok()?,
                    count: v["totalCount"].as_u64().map_or(1, saturated),
                },
            ))
        })
        .collect();
    let names = values(&inventory["gameEventDrops"])
        .filter_map(|v| Some((text(&v["id"])?, text(&v["name"])?)))
        .collect();
    let records: Vec<&Value> = values(&inventory["dropCampaignsInProgress"]).collect();
    let campaigns: Vec<Campaign> = records
        .iter()
        .filter_map(|record| parse_campaign(record))
        .collect();

    note_left_out("inventory campaigns", records.len(), campaigns.len());

    Inventory {
        campaigns,
        awards,
        names,
        partial: false,
    }
}

// ! The ids of the reward groups (a time-based drop's id is its group's) Twitch earns by an event.
pub fn parse_event_group_ids(answers: &Value) -> HashSet<String> {
    values(answers)
        .flat_map(|answer| values(&answer["data"]["dropsCampaign"]["rewardGroups"]))
        .filter(|group| group["progressCriteria"]["requirementType"] == EVENT_TRIGGERED)
        .filter_map(|group| text(&group["id"]))
        .collect()
}

pub(crate) fn parse_status(value: &Value) -> CampaignStatus {
    match value.as_str().unwrap_or("ACTIVE") {
        "UPCOMING" => CampaignStatus::Upcoming,
        "EXPIRED" => CampaignStatus::Expired,
        "DISABLED" => CampaignStatus::Disabled,
        _ => CampaignStatus::Active,
    }
}

const REPEAT_TIMES_MAX: u32 = 366;

const REPEAT_HOURS_MAX: f64 = 8784.0;

pub fn parse_repeat(value: &Value) -> Option<Repeat> {
    let times = saturated(value["times"].as_u64()?);
    let every = value["everyHours"].as_f64().filter(|hours| *hours > 0.0);

    if !(2..=REPEAT_TIMES_MAX).contains(&times) || every.is_some_and(|h| h > REPEAT_HOURS_MAX) {
        return None;
    }

    Some(Repeat {
        times,
        every_hours: every.map(|hours| hours.round() as u32),
    })
}

pub fn parse_category(node: &Value) -> Option<Category> {
    Some(Category {
        id: text(&node["id"])?,
        name: text(&node["displayName"]).or_else(|| text(&node["name"]))?,
        slug: text(&node["slug"]),
        box_art_url: text(&node["boxArtURL"]),
    })
}

// ! A campaign of the account's inventory. One with no category of its own
// counts on its categories: the first stands for its category.
pub fn parse_campaign(record: &Value) -> Option<Campaign> {
    let id = text(&record["id"])?;
    let categories: Vec<Category> = values(&record["categories"])
        .filter_map(parse_category)
        .collect();
    let game_node = &record["game"];
    let category = match text(&game_node["displayName"]).or_else(|| text(&game_node["name"])) {
        Some(name) => Category {
            id: text(&game_node["id"]).unwrap_or_default(),
            name,
            slug: text(&game_node["slug"]),
            box_art_url: text(&game_node["boxArtURL"]),
        },
        None => categories.first()?.clone(),
    };

    // ! An allow list Twitch switched off ("isEnabled": false) limits nothing.
    let allow_enabled = record["allow"]["isEnabled"].as_bool().unwrap_or(true);
    let allowed_channels = values(&record["allow"]["channels"])
        .filter(|_| allow_enabled)
        .filter_map(|c| {
            Some(ChannelRef {
                id: text(&c["id"])?,
                login: text(&c["name"])
                    .or_else(|| text(&c["login"]))
                    .unwrap_or_default(),
                display_name: text(&c["displayName"]).unwrap_or_default(),
            })
        })
        .collect();

    let account = &record["self"];
    let drops: Vec<TimedDrop> = values(&record["timeBasedDrops"])
        .filter_map(|d| {
            let me = &d["self"];
            let required_minutes = d["requiredMinutesWatched"].as_u64().map_or(0, saturated);

            Some(TimedDrop {
                id: text(&d["id"])?,
                name: text(&d["name"]).unwrap_or_default(),
                starts_at: parse_time(&d["startAt"])?,
                ends_at: parse_time(&d["endAt"])?,
                required_minutes,
                required_subs: d["requiredSubs"].as_u64().map_or(0, saturated),
                current_subs: me["currentSubs"].as_u64().map_or(0, saturated),
                current_minutes: counted_minutes(
                    me["currentMinutesWatched"].as_u64().map_or(0, saturated),
                    required_minutes,
                ),
                instance_id: text(&me["dropInstanceID"]),
                claimed: me["isClaimed"].as_bool().unwrap_or(false),
                preconditions_met: me["hasPreconditionsMet"].as_bool(),
                precondition_drop_ids: values(&d["preconditionDrops"])
                    .filter_map(|p| text(&p["id"]))
                    .collect(),
                benefits: values(&d["benefitEdges"])
                    .filter_map(|edge| {
                        let benefit = &edge["benefit"];

                        Some(Benefit {
                            id: text(&benefit["id"])?,
                            name: text(&benefit["name"]).unwrap_or_default(),
                            kind: BenefitKind::from_twitch(benefit["distributionType"].as_str()),
                            image_url: text(&benefit["imageAssetURL"]),
                            badges: Vec::new(),
                            chest_size: None,
                        })
                    })
                    .collect(),
                badge_owned: false,
                repeat: parse_repeat(&d["repeat"]),
                after_all: false,
                periods_done: 0,
                next_period_at: None,
                evolution: None,
                lane: None,
                chest_held: None,
                event_triggered: false,
            })
        })
        .collect();

    let needs_link = Campaign::drops_need_link(&drops);

    let mut campaign = Campaign {
        id,
        name: text(&record["name"]).unwrap_or_default(),
        kind: CampaignKind::Drops,
        category,
        categories,
        sitewide: false,
        status: parse_status(&record["status"]),
        linked: account["isAccountConnected"].as_bool(),
        link_url: text(&record["accountLinkURL"]),
        image_url: text(&record["imageURL"]),
        web_url: crate::drops_api::valid_web_url(text(&record["webUrl"])),
        starts_at: parse_time(&record["startAt"])?,
        ends_at: parse_time(&record["endAt"])?,
        allowed_channels,
        live_channels: Vec::new(),
        live_channels_read_at: None,
        drops,
        needs_link,
        in_inventory: true,
        creator: None,
    };

    if !needs_link {
        campaign.linked = None;
        campaign.link_url = None;
    }

    Some(campaign)
}
