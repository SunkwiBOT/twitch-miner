// ! « Creator Badge Drops »: a channel runs one event at a time, of 28 days at most, whose badges
// only its own chat shows. One badge is earned by subscriptions, another by watching the channel, a
// last one goes to the event's first gifters.

use std::collections::HashMap;

use jiff::Timestamp;
use serde_json::{json, Value};

use super::drops::claim_id;
use super::operations::Operation;
use super::quests::{parse_badge, QuestStatus};
use super::{count, note_left_out, parse_time, text, values, TwitchClient};
use crate::domain::{
    counted_minutes, BadgeRef, Benefit, BenefitKind, Campaign, CampaignKind, CampaignStatus,
    Category, ChannelRef, Creator, TimedDrop, TopSupporters,
};
use crate::error::{Error, Result};

// ! Twitch refuses more channels in one operation.
const LISTED_AT_ONCE: usize = 50;
const LISTS_AT_ONCE: usize = 20;
const EVENTS_AT_ONCE: usize = 35;

// ! Reading the badges of 100 channels takes Twitch about a second, and several of these reads at
// once come back half unanswered.
pub const BADGED_AT_ONCE: usize = 100;

// ! The set of a channel's own badge: `campaign-<channel id>-<event id>-<what earns it>`.
const EVENT_SET: &str = "campaign-";
const EVENT_ID_LENGTH: usize = 36;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventBadge {
    pub group_id: String,
    pub reward_id: String,
    pub badge: BadgeRef,
    pub required_minutes: u32,
    pub required_subs: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatorEvent {
    pub id: String,
    pub name: String,
    pub channel: ChannelRef,
    pub avatar_url: Option<String>,
    pub live: bool,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub image_url: Option<String>,
    // ! In Twitch's order, the badge for watching and the one for subscriptions.
    pub badges: Vec<EventBadge>,
    pub top_supporters: Option<TopSupporters>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventState {
    Running(Box<CreatorEvent>),
    // ! Past its end, or stopped before it by its channel.
    Over,
    // ! Twitch knows no such event: withdrawn, or not started yet.
    Unknown,
}

// ! What the account has of one badge of an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EventProgress {
    pub status: QuestStatus,
    pub minutes: u32,
    pub subs: u32,
}

impl CreatorEvent {
    pub fn to_campaign(
        &self,
        user_id: &str,
        followed: bool,
        progress: &HashMap<String, EventProgress>,
    ) -> Campaign {
        Campaign {
            id: self.id.clone(),
            name: self.name.clone(),
            kind: CampaignKind::CreatorBadge,
            category: Category::default(),
            categories: Vec::new(),
            sitewide: false,
            status: CampaignStatus::Active,
            linked: None,
            link_url: None,
            image_url: self.image_url.clone(),
            web_url: None,
            starts_at: self.starts_at,
            ends_at: self.ends_at,
            allowed_channels: vec![self.channel.clone()],
            live_channels: Vec::new(),
            live_channels_read_at: None,
            drops: self
                .badges
                .iter()
                .map(|badge| {
                    let state = progress.get(&badge.group_id).copied().unwrap_or_default();

                    badge.to_drop(self, user_id, state)
                })
                .collect(),
            needs_link: false,
            in_inventory: false,
            creator: Some(Creator {
                id: self.channel.id.clone(),
                login: self.channel.login.clone(),
                display_name: self.channel.display_name.clone(),
                avatar_url: self.avatar_url.clone(),
                live: self.live,
                followed,
                banned: false,
                top_supporters: self.top_supporters.clone(),
                progress_read: false,
            }),
        }
    }
}

impl EventBadge {
    fn to_drop(&self, event: &CreatorEvent, user_id: &str, state: EventProgress) -> TimedDrop {
        TimedDrop {
            id: self.group_id.clone(),
            name: self.badge.title.clone(),
            starts_at: event.starts_at,
            ends_at: event.ends_at,
            required_minutes: self.required_minutes,
            required_subs: self.required_subs,
            current_subs: state.subs,
            current_minutes: counted_minutes(state.minutes, self.required_minutes),
            instance_id: (state.status == QuestStatus::Claimable)
                .then(|| claim_id(user_id, &event.id, &self.group_id)),
            claimed: state.status == QuestStatus::Claimed,
            preconditions_met: None,
            precondition_drop_ids: Vec::new(),
            benefits: vec![Benefit {
                id: self.reward_id.clone(),
                name: self.badge.title.clone(),
                kind: BenefitKind::Badge,
                image_url: self.badge.image_url.clone(),
                badges: vec![self.badge.clone()],
                chest_size: None,
            }],
            badge_owned: false,
            repeat: None,
            after_all: false,
            periods_done: 0,
            next_period_at: None,
            evolution: None,
            lane: None,
            chest_held: None,
            event_triggered: false,
        }
    }
}

pub fn channel_badge(badge: &BadgeRef) -> bool {
    badge.set_id.starts_with(EVENT_SET)
}

fn event_of_set(channel_id: &str, set_id: &str) -> Option<String> {
    set_id
        .strip_prefix(EVENT_SET)?
        .strip_prefix(channel_id)?
        .strip_prefix('-')?
        .get(..EVENT_ID_LENGTH)
        .map(str::to_owned)
}

fn parse_reward(reward: &Value) -> Option<(String, BadgeRef)> {
    let id = text(&reward["id"])?;
    let mut badge = parse_badge(&reward["dropDetail"]["badge"]).filter(channel_badge)?;

    if badge.title.trim().is_empty() {
        badge.title = text(&reward["name"])?;
    }

    badge.title = badge.title.trim().to_owned();

    Some((id, badge))
}

fn parse_event_badge(group: &Value) -> Option<EventBadge> {
    let (reward_id, badge) = values(&group["rewards"]).find_map(parse_reward)?;
    let needed = &group["progressCriteria"]["requirements"];
    let (required_minutes, required_subs) =
        match group["progressCriteria"]["requirementType"].as_str()? {
            "WATCH" => (count(&needed["minutesWatched"]), 0),
            "SUB" => (0, count(&needed["subs"])),
            _ => return None,
        };

    (required_minutes > 0 || required_subs > 0).then_some(())?;

    Some(EventBadge {
        group_id: text(&group["id"])?,
        reward_id,
        badge,
        required_minutes,
        required_subs,
    })
}

fn parse_top_supporters(group: &Value) -> Option<TopSupporters> {
    let board = &group["leaderboardConfig"];

    Some(TopSupporters {
        places: Some(count(&board["maxWinners"])).filter(|places| *places > 0)?,
        badge: parse_reward(&board["reward"])?.1,
    })
}

fn parse_event(record: &Value) -> Option<CreatorEvent> {
    let groups = &record["rewardGroups"];
    let channel = values(groups)
        .flat_map(|group| values(&group["progressCriteria"]["channels"]))
        .next()?;
    let login = text(&channel["login"])?;
    let badges: Vec<EventBadge> = values(groups).filter_map(parse_event_badge).collect();

    (!badges.is_empty()).then(|| {
        Some(CreatorEvent {
            id: text(&record["id"])?,
            name: text(&record["name"])?.trim().to_owned(),
            channel: ChannelRef {
                id: text(&channel["id"])?,
                display_name: text(&channel["displayName"]).unwrap_or_else(|| login.clone()),
                login,
            },
            avatar_url: text(&channel["profileImageURL"]),
            live: text(&channel["stream"]["id"]).is_some(),
            starts_at: parse_time(&record["startAt"])?,
            ends_at: parse_time(&record["endAt"])?,
            image_url: text(&record["imageURL"]),
            badges,
            top_supporters: values(groups).find_map(parse_top_supporters),
        })
    })?
}

fn running(record: &Value) -> bool {
    record["status"].as_str() == Some("ACTIVE")
}

pub fn parse_live_events(answers: &Value) -> Vec<CreatorEvent> {
    let records: Vec<&Value> = values(answers)
        .flat_map(|answer| values(&answer["data"]["channelOwnedDropCampaigns"]))
        .flat_map(|channel| values(&channel["campaigns"]))
        .filter(|record| running(record))
        .collect();
    let events: Vec<CreatorEvent> = records.iter().copied().filter_map(parse_event).collect();

    note_left_out("creator events", records.len(), events.len());

    events
}

// ! The events each channel's badges name, over ones included. `None`: the channel came without
// its badges, which Twitch leaves out when it is busy, so they were not read. One missing from the
// answer is a channel Twitch does not know.
pub fn parse_badged_channels(answer: &Value) -> HashMap<String, Option<Vec<String>>> {
    values(&answer["data"]["users"])
        .filter_map(|user| {
            let id = text(&user["id"])?;
            let events = user["broadcastBadges"].is_array().then(|| {
                let mut events: Vec<String> = values(&user["broadcastBadges"])
                    .filter_map(|badge| event_of_set(&id, badge["setID"].as_str()?))
                    .collect();

                events.sort_unstable();
                events.dedup();

                events
            });

            Some((id, events))
        })
        .collect()
}

// ! One answer per event asked, in its order. One that failed is missing: it says nothing of the
// event.
pub fn parse_event_states(event_ids: &[String], answers: &Value) -> HashMap<String, EventState> {
    event_ids
        .iter()
        .zip(values(answers))
        .filter_map(|(id, answer)| {
            let record = &answer["data"]["dropsCampaign"];
            let state = if running(record) {
                EventState::Running(Box::new(parse_event(record)?))
            } else if record["status"].as_str() == Some("EXPIRED") {
                EventState::Over
            } else if record.is_null() && answer["data"].is_object() && answer["errors"].is_null() {
                EventState::Unknown
            } else {
                return None;
            };

            Some((id.clone(), state))
        })
        .collect()
}

// ! `None`: Twitch has nothing of the account there, which it only says of a channel's badge never
// watched for. In an answer with errors, that is a part it failed to read, left out.
pub fn parse_event_progress(answers: &Value) -> HashMap<String, Option<EventProgress>> {
    values(answers)
        .flat_map(|answer| {
            let failed = !answer["errors"].is_null();

            values(&answer["data"]["dropsCampaign"]["rewardGroups"])
                .map(move |group| (group, failed))
        })
        .filter_map(|(group, failed)| {
            let state = group.get("self")?;

            if state.is_null() && failed {
                return None;
            }

            let progress = state.is_object().then(|| EventProgress {
                status: QuestStatus::from_twitch(state["status"].as_str()),
                minutes: count(&state["currentMinutesWatched"]),
                subs: count(&state["currentSubs"]),
            });

            Some((text(&group["id"])?, progress))
        })
        .collect()
}

impl TwitchClient {
    // ! The running events of the live channels among these: Twitch lists none for an offline one.
    pub async fn creator_events(&self, channel_ids: &[String]) -> Result<Vec<CreatorEvent>> {
        let mut events = Vec::new();

        for lists in channel_ids.chunks(LISTED_AT_ONCE * LISTS_AT_ONCE) {
            let asked = lists
                .chunks(LISTED_AT_ONCE)
                .map(|channels| json!({ "channels": channels }));
            let answers = self.gql_batch(Operation::CreatorEvents, asked).await?;

            events.extend(parse_live_events(&answers));
        }

        Ok(events)
    }

    pub async fn badged_channels(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Option<Vec<String>>>> {
        let answer = self
            .gql(Operation::ChannelBadges, json!({ "channels": channel_ids }))
            .await?;

        if !answer["data"]["users"].is_array() {
            return Err(Error::InvalidResponse("users missing".into()));
        }

        Ok(parse_badged_channels(&answer))
    }

    pub async fn creator_event_states(
        &self,
        event_ids: &[String],
    ) -> Result<HashMap<String, EventState>> {
        let mut states = HashMap::new();

        for ids in event_ids.chunks(EVENTS_AT_ONCE) {
            let answers = self
                .gql_batch(
                    Operation::CreatorEvent,
                    ids.iter().map(|id| json!({ "id": id })),
                )
                .await?;

            states.extend(parse_event_states(ids, &answers));
        }

        Ok(states)
    }

    // ! By reward group: a badge for watching and one for subscriptions each have their own.
    pub async fn creator_event_progress(
        &self,
        event_ids: &[String],
    ) -> Result<HashMap<String, Option<EventProgress>>> {
        let mut progress = HashMap::new();

        for ids in event_ids.chunks(EVENTS_AT_ONCE) {
            let answers = self
                .gql_batch(
                    Operation::CreatorEventProgress,
                    ids.iter().map(|id| json!({ "id": id })),
                )
                .await?;

            progress.extend(parse_event_progress(&answers));
        }

        Ok(progress)
    }
}
