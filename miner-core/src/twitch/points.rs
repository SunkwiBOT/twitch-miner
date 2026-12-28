use std::collections::HashMap;

use serde_json::{json, Value};
use url::Url;

use super::operations::Operation;
use super::{gql_error, parse_time, text, values, TwitchClient};
use crate::domain::{PointsLook, WatchStreak};
use crate::error::{Error, Result};
use miner_kit::http::trusted_host;
use miner_kit::ids::random_hex;

const PICTURE_HOST: &str = "jtvnw.net";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointsContext {
    pub channel_id: String,
    pub enabled: bool,
    pub balance: Option<i64>,
    pub available_claim_id: Option<String>,
    pub subscribed: bool,
    pub look: Option<PointsLook>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    pub id: String,
    pub title: String,
    pub amount_needed: i64,
    pub points_contributed: i64,
    pub per_stream_user_maximum: i64,
    pub status: String,
    pub in_stock: bool,
}

impl Goal {
    pub fn open(&self) -> bool {
        self.status == "STARTED" && self.in_stock
    }
}

impl TwitchClient {
    pub async fn points_context(&self, login: &str) -> Result<Option<PointsContext>> {
        let response = self
            .gql(
                Operation::ChannelPointsContext,
                json!({"channelLogin": login}),
            )
            .await?;
        let channel = &response["data"]["community"]["channel"];

        if channel.is_null() {
            return Ok(None);
        }

        let points = &channel["self"]["communityPoints"];

        Ok(Some(PointsContext {
            channel_id: text(&channel["id"]).unwrap_or_default(),
            enabled: channel["communityPointsSettings"]["isEnabled"]
                .as_bool()
                .unwrap_or(true),
            balance: points["balance"].as_i64(),
            available_claim_id: text(&points["availableClaim"]["id"]),
            subscribed: subscribed(&points["activeMultipliers"]),
            look: points_look(&channel["communityPointsSettings"]),
        }))
    }

    pub async fn community_goals(&self, login: &str) -> Result<Vec<Goal>> {
        let response = self
            .gql(
                Operation::ChannelPointsContext,
                json!({"channelLogin": login}),
            )
            .await?;

        Ok(
            values(&response["data"]["community"]["channel"]["communityPointsSettings"]["goals"])
                .filter_map(|g| {
                    Some(Goal {
                        id: text(&g["id"])?,
                        title: text(&g["title"]).unwrap_or_default(),
                        amount_needed: g["amountNeeded"]
                            .as_i64()
                            .or_else(|| g["goalAmount"].as_i64())
                            .unwrap_or(0),
                        points_contributed: g["pointsContributed"].as_i64().unwrap_or(0),
                        per_stream_user_maximum: g["perStreamUserMaximumContribution"]
                            .as_i64()
                            .unwrap_or(0),
                        status: text(&g["status"]).unwrap_or_default(),
                        in_stock: g["isInStock"].as_bool().unwrap_or(true),
                    })
                })
                .collect(),
        )
    }

    pub async fn goal_contributions(&self, login: &str) -> Result<HashMap<String, i64>> {
        let response = self
            .gql(
                Operation::UserPointsContribution,
                json!({"channelLogin": login}),
            )
            .await?;

        Ok(values(
            &response["data"]["user"]["channel"]["self"]["communityPoints"]["goalContributions"],
        )
        .filter_map(|c| {
            Some((
                text(&c["goal"]["id"])?,
                c["userPointsContributedThisStream"].as_i64().unwrap_or(0),
            ))
        })
        .collect())
    }

    pub async fn claim_bonus(&self, channel_id: &str, claim_id: &str) -> Result<Option<i64>> {
        let operation = Operation::ClaimCommunityPoints;
        let response = self
            .gql(
                operation,
                json!({"input": {"channelID": channel_id, "claimID": claim_id}}),
            )
            .await?;
        let claim = mutation(operation, &response, "claimCommunityPoints")?;

        Ok(claim["currentPoints"].as_i64())
    }

    pub async fn claim_moment(&self, moment_id: &str) -> Result<()> {
        let operation = Operation::ClaimMoment;
        let response = self
            .gql(operation, json!({"input": {"momentID": moment_id}}))
            .await?;

        mutation(operation, &response, "claimCommunityMoment").map(|_| ())
    }

    pub async fn join_raid(&self, raid_id: &str) -> Result<()> {
        let operation = Operation::JoinRaid;
        let response = self
            .gql(operation, json!({"input": {"raidID": raid_id}}))
            .await?;

        gql_error(operation, &response).map_or(Ok(()), Err)
    }

    pub async fn make_prediction(
        &self,
        event_id: &str,
        outcome_id: &str,
        points: i64,
    ) -> Result<()> {
        let response = self
            .gql_once(
                Operation::MakePrediction,
                json!({"input": {
                    "eventID": event_id, "outcomeID": outcome_id, "points": points,
                    "transactionID": random_hex(16)
                }}),
                || true,
            )
            .await?;

        bet_taken(&response)
    }

    pub async fn contribute_goal(
        &self,
        channel_id: &str,
        goal_id: &str,
        amount: i64,
    ) -> Result<()> {
        let operation = Operation::ContributeCommunityGoal;
        let response = self
            .gql_once(
                operation,
                json!({"input": {
                    "amount": amount, "channelID": channel_id, "goalID": goal_id,
                    "transactionID": random_hex(16)
                }}),
                || true,
            )
            .await?;

        mutation(
            operation,
            &response,
            "contributeCommunityPointsCommunityGoal",
        )
        .map(|_| ())
    }

    pub async fn watch_streak(&self, login: &str, channel_id: &str) -> Result<Option<WatchStreak>> {
        let response = self
            .gql(
                Operation::RewardList,
                json!({"channelLogin": login, "channelID": channel_id}),
            )
            .await?;
        let milestone = &response["data"]["channel"]["self"]["watchStreakMilestone"];

        if milestone.is_null() {
            return Ok(None);
        }

        Ok(Some(parse_streak(milestone)))
    }
}

// ! Only an error of the bet itself refuses it: one of the whole answer may hide a bet Twitch took.
fn bet_taken(response: &Value) -> Result<()> {
    let operation = Operation::MakePrediction;

    if let Some(error) = gql_error(operation, response) {
        return Err(Error::InvalidResponse(error.to_string()));
    }

    mutation(operation, response, "makePrediction").map(|_| ())
}

// ! A refusal comes in the data with status 200; a mutation Twitch could not run, as `errors` and no result.
fn mutation<'a>(operation: Operation, response: &'a Value, field: &str) -> Result<&'a Value> {
    if let Some(error) = gql_error(operation, response) {
        return Err(error);
    }

    let result = &response["data"][field];

    if !result.is_object() {
        return Err(Error::InvalidResponse(format!(
            "{} answered without a result",
            operation.name()
        )));
    }

    match text(&result["error"]["code"]) {
        Some(code) => Err(Error::Gql {
            operation: operation.name(),
            code,
        }),
        None => Ok(result),
    }
}

// ! Both are null while the channel keeps Twitch's own. The dashboard loads pictures from Twitch's
// picture hosts alone: any other address is left out.
pub fn points_look(settings: &Value) -> Option<PointsLook> {
    let name = text(&settings["name"]).map(|name| name.trim().to_owned());
    let look = PointsLook {
        name: name.filter(|name| !name.is_empty()),
        icon_url: ["url2x", "url4x", "url"]
            .into_iter()
            .find_map(|size| text(&settings["image"][size]))
            .filter(|address| {
                Url::parse(address)
                    .is_ok_and(|address| trusted_host(&address, "https", &[PICTURE_HOST]))
            }),
    };

    (look.name.is_some() || look.icon_url.is_some()).then_some(look)
}

// ! Multipliers add up on a base of 1: a subscription lists only its bonus (0.2 for ×1.2).
fn subscribed(multipliers: &Value) -> bool {
    values(multipliers).any(|multiplier| {
        multiplier["factor"]
            .as_f64()
            .is_some_and(|factor| factor > 0.0)
            && text(&multiplier["reasonCode"]).is_some_and(|reason| reason.starts_with("SUB"))
    })
}

// ! The streak is the value of the last milestone reached, a number sent as
// text (`"16"`, `"0"` without a streak); `missedStreams` comes as null when
// none is missed, so its count or its list are both read.
fn parse_streak(milestone: &Value) -> WatchStreak {
    WatchStreak {
        count: text(&milestone["watchStreakMilestone"]["value"])
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        missed_streams: milestone["missedStreams"]
            .as_u64()
            .map(|count| u32::try_from(count).unwrap_or(u32::MAX))
            .or_else(|| {
                milestone["missedStreams"]
                    .as_array()
                    .map(|a| a.len() as u32)
            })
            .unwrap_or(0),
        expires_at: parse_time(&milestone["expiresAt"]),
        missed: values(&milestone["missedStreams"])
            .map(|stream| {
                values(&stream["broadcastIdentifiers"])
                    .filter_map(|broadcast| text(&broadcast["id"]))
                    .collect::<Vec<_>>()
            })
            .filter(|broadcasts| !broadcasts.is_empty())
            .collect(),
        extended_at: parse_time(&milestone["watchStreakMilestone"]["achievementTimestamp"]),
    }
}
