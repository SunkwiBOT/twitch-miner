// ! The badges a channel gives outside any event: its subscribers', its Bits', and its rankings.
// Shown as Twitch tells them, never farmed: none is earned by watching.

use std::collections::HashSet;

use serde_json::{json, Value};

use super::creator_badges::channel_badge;
use super::operations::Operation;
use super::quests::parse_badge;
use super::{text, values, TwitchClient};
use crate::api::{
    ChannelBadge, ChannelBadgeKind, ChannelBadgesResponse, ChannelGiven, ChannelLeaders,
    LeadersPeriod,
};
use crate::domain::BadgeRef;
use crate::error::{Error, Result};

const SUBSCRIBER_SET: &str = "subscriber";
const BITS_SET: &str = "bits";
const GIFT_LEADERS_SET: &str = "sub-gift-leader";
const BITS_LEADERS_SET: &str = "bits-leader";

// ! A subscriber badge's version is its months, 2000 or 3000 more for the two higher tiers.
const TIER_STEP: u32 = 1000;

fn kind_of(badge: &BadgeRef) -> ChannelBadgeKind {
    let number = badge.version.parse::<u32>().ok();

    match (badge.set_id.as_str(), number) {
        (SUBSCRIBER_SET, Some(version)) => ChannelBadgeKind::Subscriber {
            tier: (version / TIER_STEP).max(1),
            // ! The first badge, given from the first month.
            months: (version % TIER_STEP).max(1),
        },
        (BITS_SET, Some(bits)) => ChannelBadgeKind::Bits { bits },
        _ => ChannelBadgeKind::Other,
    }
}

fn period_of(leaderboard: &Value) -> Option<LeadersPeriod> {
    match leaderboard["timePeriod"].as_str()? {
        "DAY" => Some(LeadersPeriod::Day),
        "WEEK" => Some(LeadersPeriod::Week),
        "MONTH" => Some(LeadersPeriod::Month),
        "ALLTIME" => Some(LeadersPeriod::AllTime),
        _ => None,
    }
}

// ! What the account gave is an extra: the badges show without it.
fn of_what_was_given(error: &Value) -> bool {
    values(&error["path"]).any(|step| step == "self")
}

fn given_of(viewer: &Value) -> ChannelGiven {
    let number = |value: &Value| value.as_u64().and_then(|count| u32::try_from(count).ok());

    ChannelGiven {
        bits: number(&viewer["bitsBadge"]["totalBits"]),
        months: number(&viewer["subscriptionTenure"]["months"]),
        gifts: number(&viewer["subscriptionGiftCount"]),
    }
}

// ! `None`: Twitch knows no such channel.
pub fn parse_one_channel_badges(answer: &Value) -> Result<Option<ChannelBadgesResponse>> {
    let user = &answer["data"]["user"];

    // ! A part Twitch failed on reads as absent: no badge, no ranking, or no such channel.
    if values(&answer["errors"]).any(|error| !of_what_was_given(error)) {
        return Err(Error::InvalidResponse(
            "a channel's badges half answered".into(),
        ));
    }

    if user.is_null() && answer["data"].is_object() {
        return Ok(None);
    }

    let viewer = &answer["data"]["channelViewer"];

    if !user["broadcastBadges"].is_array() || !viewer["earnedBadges"].is_array() {
        return Err(Error::InvalidResponse("a channel's badges missing".into()));
    }

    let earned: HashSet<(String, String)> = values(&viewer["earnedBadges"])
        .filter_map(|badge| Some((text(&badge["setID"])?, text(&badge["version"])?)))
        .collect();
    let mut badges: Vec<ChannelBadge> = values(&user["broadcastBadges"])
        .filter_map(parse_badge)
        .filter(|badge| !channel_badge(badge))
        .map(|badge| ChannelBadge {
            kind: kind_of(&badge),
            held: earned.contains(&(badge.set_id.clone(), badge.version.clone())),
            badge,
        })
        .collect();

    badges.sort_by(|a, b| (a.kind, &a.badge.title).cmp(&(b.kind, &b.badge.title)));

    let leaderboard = &user["settings"]["leaderboard"];
    let leaders = |enabled: &str, set: &str| {
        period_of(leaderboard)
            .filter(|_| leaderboard[enabled].as_bool() == Some(true))
            .map(|period| ChannelLeaders {
                period,
                held: earned.iter().any(|(earned, _)| earned == set),
            })
    };

    Ok(Some(ChannelBadgesResponse {
        badges,
        gift_leaders: leaders("isSubGiftEnabled", GIFT_LEADERS_SET),
        bits_leaders: leaders("isCheerEnabled", BITS_LEADERS_SET),
        given: given_of(&user["self"]),
    }))
}

impl TwitchClient {
    // ! `viewer`: the account whose badges are marked.
    pub async fn one_channel_badges(
        &self,
        login: &str,
        viewer: &str,
    ) -> Result<ChannelBadgesResponse> {
        let answer = self
            .gql(
                Operation::OneChannelBadges,
                json!({ "login": login, "viewer": viewer }),
            )
            .await?;

        parse_one_channel_badges(&answer)?.ok_or_else(|| Error::UnknownChannel(login.to_owned()))
    }
}
