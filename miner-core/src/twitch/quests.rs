use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ts_rs::TS;

use super::channels::LOOKUP_BATCH;
use super::creator_badges::channel_badge;
use super::drops::claim_id;
use super::operations::Operation;
use super::{count, gql_error, note_left_out, parse_time, text, values, TwitchClient};
use crate::domain::{
    counted_minutes, BadgeRef, Benefit, BenefitKind, Campaign, CampaignKind, CampaignStatus,
    Category, Evolution, Repeat, TimedDrop, TrackLane,
};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum QuestStatus {
    #[default]
    NotStarted,
    InProgress,
    Claimable,
    Claimed,
    // ! A status this build does not know (expired, ineligible…): never mined.
    Unknown,
}

impl QuestStatus {
    pub(super) fn from_twitch(status: Option<&str>) -> Self {
        match status {
            Some("IN_PROGRESS") => Self::InProgress,
            Some("CLAIMABLE") => Self::Claimable,
            Some("CLAIMED" | "FULFILLED") => Self::Claimed,
            Some(_) => Self::Unknown,
            None => Self::NotStarted,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "QuestRewardType")]
pub struct QuestReward {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub badges: Vec<BadgeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chest_size: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "QuestGroupType")]
pub struct QuestGroup {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub required_minutes: u32,
    #[serde(default)]
    pub required_subs: u32,
    #[serde(default)]
    pub current_subs: u32,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub rewards: Vec<QuestReward>,
    #[serde(default)]
    pub status: QuestStatus,
    #[serde(default)]
    pub current_minutes: u32,
    #[serde(default)]
    pub grant_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_eligible_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub window_ends_at: Option<Timestamp>,
    // ! The campaign id of the account's progress, the one its claim names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub progress_campaign_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub repeat: Option<Repeat>,
    #[serde(default)]
    pub after_all: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub evolution: Option<Evolution>,
    // ! Filled from the progress for a group on a track, then kept by `attach_tracks` only when
    // its track offers several lanes to choose from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lane: Option<TrackLane>,
    // ! Set by `attach_tracks`, as `TimedDrop::chest_held`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chest_held: Option<bool>,
    // ! The chest the group opens: the groups opening the same one share its watch.
    #[serde(skip)]
    #[ts(skip)]
    pub chest: Option<String>,
}

impl QuestGroup {
    pub fn subs_met(&self) -> bool {
        self.current_subs >= self.required_subs
    }

    // ! Twitch's next window, or the end of the current one once its minutes are all in: a group
    // watched every day waits there until it may count again.
    pub fn waiting_until(&self, now: Timestamp) -> Option<Timestamp> {
        self.next_eligible_at.filter(|at| *at > now).or_else(|| {
            self.window_ends_at.filter(|at| {
                *at > now
                    && self.status != QuestStatus::Claimable
                    && self.required_minutes > 0
                    && self.current_minutes >= self.required_minutes
                    && !self.earned()
            })
        })
    }

    // ! A repeated group keeps the status of the period it last earned: once
    // the next window Twitch named has opened, that status is the old period's.
    fn new_period(&self, now: Timestamp) -> bool {
        self.status == QuestStatus::Claimed
            && self
                .repeat
                .is_some_and(|repeat| self.grant_count < repeat.times)
            && self.next_eligible_at.is_some_and(|at| at <= now)
    }

    // ! Minutes count only inside their window: once it closed, the next watch starts a new one.
    fn current_minutes(&self, now: Timestamp) -> u32 {
        match self.status {
            QuestStatus::Claimable => self.required_minutes,
            _ if self.new_period(now) => 0,
            _ if self.window_ends_at.is_some_and(|at| at <= now) => 0,
            _ => self.current_minutes,
        }
    }

    pub fn earned(&self) -> bool {
        let grants = self
            .grant_count
            .saturating_add(u32::from(self.status == QuestStatus::Claimable));

        match self.repeat {
            Some(repeat) => grants >= repeat.times,
            None => matches!(self.status, QuestStatus::Claimable | QuestStatus::Claimed),
        }
    }

    // ! `earned` alone calls a claimable grant done, though the miner still
    // has to send the claim for it; a repeated group also stays open once a
    // new period began, even while its status still names the last one.
    pub fn open(&self) -> bool {
        self.status != QuestStatus::Unknown
            && (!self.earned() || self.status == QuestStatus::Claimable)
    }

    pub fn label(&self) -> &str {
        if self.name.is_empty() {
            self.rewards
                .first()
                .map(|r| r.name.as_str())
                .unwrap_or_default()
        } else {
            self.name.as_str()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "QuestType")]
pub struct Quest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub brand: String,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub about_url: Option<String>,
    // ! From the public list only: its own page on ttv-alerts.com.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub web_url: Option<String>,
    pub sitewide: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<Category>,
    #[serde(default)]
    pub groups: Vec<QuestGroup>,
    #[serde(default)]
    pub completed: bool,
}

impl Quest {
    pub fn active_at(&self, now: Timestamp) -> bool {
        self.starts_at <= now && now < self.ends_at
    }

    // ! A sitewide quest gives a badge even when Twitch does not name it.
    pub fn gives_badge(&self) -> bool {
        self.sitewide
            || self
                .groups
                .iter()
                .flat_map(|group| &group.rewards)
                .any(|reward| !reward.badges.is_empty())
    }

    // ! The watch groups of a quest are lanes (a track the viewer picks on
    // Twitch): once one is in progress, only that one counts. A subscription
    // group and the badge of a whole collection stand apart. On a Twitch track,
    // the lane equipped in the Drops panel keeps the watch while it has a group
    // left to earn: the others wait instead of taking its place.
    pub fn lanes(&self) -> Vec<&QuestGroup> {
        let lane = |group: &QuestGroup| group.required_subs == 0 && !group.after_all;
        let started = self
            .groups
            .iter()
            .any(|g| lane(g) && g.status != QuestStatus::NotStarted);
        let held = |track: &str| {
            self.groups.iter().any(|g| {
                g.open()
                    && g.lane
                        .as_ref()
                        .is_some_and(|l| l.equipped && l.track == track)
            })
        };

        self.groups
            .iter()
            .filter(|g| !started || !lane(g) || g.status != QuestStatus::NotStarted)
            .filter(|g| {
                g.lane
                    .as_ref()
                    .is_none_or(|l| l.equipped || !held(&l.track))
            })
            .collect()
    }

    // ! Twitch's `completedRewardCampaigns` marks the whole campaign once one
    // of its tracks (subs, say) is done: a sibling group (a watch lane) can
    // still be open, so a group's own state decides.
    pub fn mined_at(&self, now: Timestamp) -> bool {
        self.active_at(now) && self.groups.iter().any(QuestGroup::open)
    }

    // ! A group naming no category counts on the campaign's own, when Twitch ties it to one.
    pub(crate) fn name_categories(&mut self) {
        let Some(category) = self.category.as_ref().filter(|_| !self.sitewide) else {
            return;
        };

        for group in &mut self.groups {
            if group.categories.is_empty() {
                group.categories.push(category.clone());
            }
        }
    }

    // ! What the account has of the campaign, laid over the list's description of it.
    pub fn follow(&mut self, progress: &QuestProgress) {
        for group in &mut self.groups {
            let Some(me) = progress.groups.get(&group.id) else {
                continue;
            };

            group.name.clone_from(&me.name);
            group.status = me.status;
            group.current_minutes = counted_minutes(me.current_minutes, group.required_minutes);
            group.current_subs = me.current_subs;
            group.grant_count = me.grant_count;
            group.next_eligible_at = me.next_eligible_at;
            group.window_ends_at = me.window_ends_at;
            group.progress_campaign_id.clone_from(&me.campaign_id);
            group.repeat = me.repeat.or(group.repeat);
            group.lane = me.lane.clone().map(|(track, lane)| TrackLane {
                track,
                lane,
                equipped: false,
                refused: false,
            });

            for reward in &mut group.rewards {
                reward.badges = me.badges.get(&reward.id).cloned().into_iter().collect();
            }
        }

        self.completed = progress.completed.contains(&self.id)
            || self
                .groups
                .iter()
                .filter_map(|group| group.progress_campaign_id.as_ref())
                .any(|campaign| progress.completed.contains(campaign));
    }

    // ! The list is the same for everyone: Twitch may only say that the account completed the
    // campaign, with no progress left to read. Its one group is then earned, not one to begin; of
    // several, or of one earned again, it does not say which is still open.
    fn settle_completed(&mut self) {
        let [group] = self.groups.as_mut_slice() else {
            return;
        };

        if self.completed && group.progress_campaign_id.is_none() && group.repeat.is_none() {
            group.status = QuestStatus::Claimed;
            group.current_minutes = group.required_minutes;
            group.grant_count = 1;
        }
    }

    pub fn claim_instance(&self, user_id: &str, group: &QuestGroup) -> String {
        let campaign = group.progress_campaign_id.as_deref().unwrap_or(&self.id);

        claim_id(user_id, campaign, &group.id)
    }

    pub fn to_campaign(&self, user_id: &str, now: Timestamp) -> Option<Campaign> {
        let lanes: Vec<&QuestGroup> = self
            .lanes()
            .into_iter()
            .filter(|g| !g.categories.is_empty() && g.status != QuestStatus::Unknown)
            .collect();
        let mut categories: Vec<Category> = Vec::new();

        for group in &lanes {
            for category in &group.categories {
                if !categories.iter().any(|c| c.id == category.id) {
                    categories.push(category.clone());
                }
            }
        }

        let category = categories.first().cloned()?;
        let drops: Vec<TimedDrop> = lanes
            .iter()
            .map(|group| TimedDrop {
                id: group.id.clone(),
                name: group.label().to_owned(),
                starts_at: self.starts_at,
                ends_at: self.ends_at,
                // ! Unlike a Drops reward, a quest's subscription group (and the badge of a whole
                // collection, gated the same way) needs its count first: its watch time does not
                // count until then, so the drop carries none and waits for the subscriptions.
                required_minutes: if group.subs_met() {
                    group.required_minutes
                } else {
                    0
                },
                required_subs: group.required_subs,
                current_subs: group.current_subs,
                current_minutes: group.current_minutes(now),
                instance_id: (group.status == QuestStatus::Claimable)
                    .then(|| self.claim_instance(user_id, group)),
                claimed: group.status == QuestStatus::Claimed && !group.new_period(now),
                preconditions_met: Some(group.waiting_until(now).is_none()),
                precondition_drop_ids: Vec::new(),
                benefits: group
                    .rewards
                    .iter()
                    .map(|reward| Benefit {
                        id: reward.id.clone(),
                        name: reward.name.clone(),
                        kind: if reward.badges.is_empty() {
                            BenefitKind::Other
                        } else {
                            BenefitKind::Badge
                        },
                        image_url: reward
                            .badges
                            .first()
                            .filter(|_| reward.badges.len() == 1)
                            .and_then(|b| b.image_url.clone())
                            .or_else(|| reward.image_url.clone()),
                        badges: reward.badges.clone(),
                        chest_size: reward.chest_size,
                    })
                    .collect(),
                badge_owned: false,
                repeat: group.repeat,
                after_all: group.after_all,
                periods_done: group.grant_count,
                next_period_at: group.waiting_until(now),
                evolution: group.evolution.clone(),
                lane: group.lane.clone(),
                chest_held: group.chest_held,
                event_triggered: false,
            })
            .collect();

        let needs_link = Campaign::drops_need_link(&drops);

        Some(Campaign {
            id: self.id.clone(),
            name: self.name.clone(),
            kind: CampaignKind::Quest,
            category,
            categories,
            sitewide: self.sitewide,
            status: CampaignStatus::Active,
            linked: None,
            link_url: None,
            image_url: self.image_url.clone(),
            web_url: self.web_url.clone(),
            starts_at: self.starts_at,
            ends_at: self.ends_at,
            allowed_channels: Vec::new(),
            live_channels: Vec::new(),
            live_channels_read_at: None,
            drops,
            needs_link,
            in_inventory: self
                .groups
                .iter()
                .any(|g| g.status != QuestStatus::NotStarted),
            creator: None,
        })
    }

    // ! A campaign whose progress names a lane, or a sitewide one the miner may mine: the progress
    // names no track for a group not begun, and a chest it opens is known before its first watch.
    pub fn asks_tracks(&self, now: Timestamp) -> bool {
        (self.sitewide && self.mined_at(now)) || self.groups.iter().any(|g| g.lane.is_some())
    }

    // ! The open groups Twitch would not grant this account: each opens a chest it does not hold.
    pub fn unheld_chests(&self) -> impl Iterator<Item = &QuestGroup> {
        self.groups
            .iter()
            .filter(|group| group.open() && group.chest_held == Some(false))
    }

    // ! Twitch's own repeat wins over the badge list's; a group keeps its lane
    // only on a track that offers a choice, and says whether the chest it opens is held once the
    // chests were read.
    pub fn attach_tracks(&mut self, tracks: &Tracks, now: Timestamp) {
        for group in &mut self.groups {
            let known = tracks.groups.get(&group.id);

            group.repeat = known.and_then(|k| k.repeat).or(group.repeat);
            group.lane = known
                .and_then(|k| k.lane.as_ref())
                .filter(|(track, _)| tracks.choice(track))
                .map(|(track, lane)| TrackLane {
                    track: track.clone(),
                    lane: lane.clone(),
                    equipped: tracks.selected.get(track) == Some(lane),
                    refused: false,
                });
            group.chest = known.and_then(|k| k.chest.clone());
            group.chest_held = group
                .chest
                .as_ref()
                .zip(tracks.held.as_ref())
                .map(|(chest, held)| held.contains(chest));
        }

        self.share_chest_waits(now);
    }

    // ! Twitch counts one watch a day for all the groups opening the same chest: once one of them
    // has its day, the others wait for the next one with it.
    fn share_chest_waits(&mut self, now: Timestamp) {
        let mut waits: HashMap<String, Timestamp> = HashMap::new();

        for group in &self.groups {
            let done_until = group.waiting_until(now).or_else(|| {
                group
                    .window_ends_at
                    .filter(|at| *at > now && group.status == QuestStatus::Claimable)
            });

            if let Some((chest, until)) = group.chest.as_ref().zip(done_until) {
                let wait = waits.entry(chest.clone()).or_insert(until);

                *wait = until.max(*wait);
            }
        }

        for group in &mut self.groups {
            if group.earned() || group.waiting_until(now).is_some() {
                continue;
            }

            if let Some(until) = group.chest.as_ref().and_then(|chest| waits.get(chest)) {
                group.next_eligible_at = Some(*until);
            }
        }
    }

    // ! A read that could not tell which chests are held keeps what the one before said.
    pub fn keep_chests_held(&mut self, before: &[Quest]) {
        for group in &mut self.groups {
            if group.chest.is_some() && group.chest_held.is_none() {
                group.chest_held = before
                    .iter()
                    .flat_map(|quest| &quest.groups)
                    .find(|known| known.id == group.id)
                    .and_then(|known| known.chest_held);
            }
        }
    }
}

struct GroupTrack {
    lane: Option<(String, String)>,
    repeat: Option<Repeat>,
    chest: Option<String>,
}

// ! The tracks of the campaigns read, with every lane each offers, the one
// the account has equipped on it, and the chests it holds unopened (`None` until read).
#[derive(Default)]
pub struct Tracks {
    groups: HashMap<String, GroupTrack>,
    lanes: HashMap<String, HashSet<String>>,
    selected: HashMap<String, String>,
    held: Option<HashSet<String>>,
}

impl Tracks {
    // ! One answer per campaign asked; a campaign Twitch does not describe adds nothing.
    pub fn parse(answers: &Value) -> Self {
        let mut tracks = Self::default();

        for answer in values(answers) {
            for group in values(&answer["data"]["dropsCampaign"]["rewardGroups"]) {
                let Some(id) = text(&group["id"]) else {
                    continue;
                };
                let lane = parse_lane(group);

                if let Some((track, lane)) = &lane {
                    tracks
                        .lanes
                        .entry(track.clone())
                        .or_default()
                        .insert(lane.clone());
                }

                tracks.groups.insert(
                    id,
                    GroupTrack {
                        lane,
                        repeat: parse_repeatable(&group["progressCriteria"]["repeatableConfig"]),
                        chest: parse_chest(group),
                    },
                );
            }
        }

        tracks
    }

    // ! A track with a single lane offers nothing to choose: only one with
    // several asks for the lane to be equipped.
    fn choice(&self, track: &str) -> bool {
        self.lanes.get(track).is_some_and(|lanes| lanes.len() > 1)
    }

    pub fn choices(&self) -> Vec<String> {
        let mut tracks: Vec<String> = self
            .lanes
            .keys()
            .filter(|track| self.choice(track))
            .cloned()
            .collect();

        tracks.sort();
        tracks
    }

    pub fn select(&mut self, body: &Value) -> Result<()> {
        let list = &body["data"]["trackSelections"];

        if !list.is_array() {
            return Err(Error::InvalidResponse("trackSelections missing".into()));
        }

        self.selected = values(list)
            .filter_map(|selection| Some((text(&selection["track"])?, text(&selection["lane"])?)))
            .collect();

        Ok(())
    }

    pub fn opens_chests(&self) -> bool {
        self.groups.values().any(|group| group.chest.is_some())
    }

    // ! A reward listed with its `pool` is a chest not opened yet: both ids name it.
    pub fn hold(&mut self, body: &Value) -> Result<()> {
        let edges = body
            .pointer("/data/currentUser/inventory/earnedDropRewards/edges")
            .filter(|edges| edges.is_array())
            .ok_or_else(|| Error::InvalidResponse("earnedDropRewards missing".into()))?;

        self.held = Some(
            values(edges)
                .map(|edge| &edge["node"]["item"])
                .filter(|item| item["pool"].is_object())
                .flat_map(|item| [text(&item["id"]), text(&item["pool"]["id"])])
                .flatten()
                .collect(),
        );

        Ok(())
    }
}

fn parse_lane(group: &Value) -> Option<(String, String)> {
    Some((text(&group["track"])?, text(&group["lane"])?))
}

// ! A group on a track without lanes that gives a chest opens one another group gives (Twitch's
// Poké Ball track opens the ball a subscription gave): Twitch grants it only to its holder.
fn parse_chest(group: &Value) -> Option<String> {
    if text(&group["track"]).is_none() || text(&group["lane"]).is_some() {
        return None;
    }

    values(&group["rewards"])
        .find(|reward| reward["distributionType"].as_str() == Some("POOL"))
        .and_then(|reward| text(&reward["id"]))
}

// ! A group earned once per window, `repeatableTimes` windows in all.
fn parse_repeatable(config: &Value) -> Option<Repeat> {
    let times = count(&config["repeatableTimes"]);

    (times > 1).then(|| Repeat {
        times,
        every_hours: Some(count(&config["resetIntervalSeconds"]) / 3600).filter(|hours| *hours > 0),
    })
}

#[derive(Default)]
pub struct QuestsRead {
    pub quests: Vec<Quest>,
    pub progress: QuestProgress,
    pub owned: Vec<BadgeRef>,
    pub selected: Option<BadgeRef>,
}

impl QuestsRead {
    // ! The public list describes the campaigns of one category, whatever Twitch's answer to the
    // account says of them; one it does not have stays as Twitch gave it. No track was read for
    // them.
    pub fn take_listed(&mut self, listed: &[Quest], now: Timestamp) {
        self.quests
            .retain(|quest| quest.sitewide || !listed.iter().any(|known| known.id == quest.id));

        for quest in listed {
            if self.quests.iter().any(|known| known.id == quest.id) {
                continue;
            }

            let mut quest = quest.clone();

            quest.follow(&self.progress);
            quest.attach_tracks(&Tracks::default(), now);
            quest.settle_completed();
            self.quests.push(quest);
        }
    }

    // ! A campaign whose progress was not read stays as it was known, or waits for the next read:
    // taken as not begun, one already earned would be watched again.
    pub fn keep_known(&mut self, known: &[Quest]) {
        let unread = &self.progress.unread;

        self.quests.retain_mut(|quest| {
            if !unread.contains(&quest.id) || !quest.groups.iter().any(QuestGroup::open) {
                return true;
            }

            known
                .iter()
                .find(|known| known.id == quest.id)
                .is_some_and(|known| {
                    quest.clone_from(known);

                    true
                })
        });
    }
}

fn parse_category(node: &Value) -> Option<Category> {
    Some(Category {
        id: text(&node["id"])?,
        name: text(&node["displayName"]).or_else(|| text(&node["name"]))?,
        slug: text(&node["slug"]),
        // ! Quests send the box art as a template, "-{width}x{height}.jpg".
        box_art_url: text(&node["boxArtURL"]).map(|url| url.replace("{width}x{height}", "285x380")),
    })
}

pub(super) fn parse_badge(node: &Value) -> Option<BadgeRef> {
    Some(BadgeRef {
        set_id: text(&node["setID"])?,
        version: text(&node["version"]).unwrap_or_else(|| "1".to_owned()),
        title: text(&node["title"]).unwrap_or_default(),
        image_url: text(&node["imageURL"]),
    })
}

// ! What the account has of each campaign it began, by group id: Twitch gives it apart from the
// campaigns themselves.
#[derive(Debug, Clone, Default)]
pub struct QuestProgress {
    groups: HashMap<String, GroupProgress>,
    completed: HashSet<String>,
    // ! Read one campaign at a time, Twitch failing to give it whole.
    pub by_campaign: bool,
    // ! The campaigns Twitch did not answer for, one at a time.
    pub unread: HashSet<String>,
}

#[derive(Debug, Clone)]
struct GroupProgress {
    campaign_id: Option<String>,
    name: String,
    status: QuestStatus,
    current_minutes: u32,
    current_subs: u32,
    grant_count: u32,
    next_eligible_at: Option<Timestamp>,
    window_ends_at: Option<Timestamp>,
    badges: HashMap<String, BadgeRef>,
    lane: Option<(String, String)>,
    repeat: Option<Repeat>,
}

pub fn parse_progress(inventory: &Value) -> QuestProgress {
    let mut progress = QuestProgress {
        completed: values(&inventory["completedRewardCampaigns"])
            .filter_map(|campaign| text(&campaign["id"]))
            .collect(),
        ..QuestProgress::default()
    };

    for campaign in values(&inventory["viewerRewardDropCampaignsInProgress"]) {
        progress.add(campaign);
    }

    progress
}

impl QuestProgress {
    // ! `ids`: the campaigns asked for, in the order of their answers.
    pub(crate) fn add_answers(&mut self, ids: &[String], answers: &Value) {
        for (index, id) in ids.iter().enumerate() {
            let answer = &answers[index];

            if !answer["data"].is_object()
                || gql_error(Operation::QuestCampaignProgress, answer).is_some()
            {
                self.unread.insert(id.clone());

                continue;
            }

            let campaign = &answer["data"]["dropsCampaign"];

            // ! Without anything of the account's, it has not begun it.
            if values(&campaign["rewardGroups"]).any(|group| group["self"].is_object()) {
                self.add(campaign);
            }
        }

        self.by_campaign = true;
    }

    fn add(&mut self, campaign: &Value) {
        for group in values(&campaign["rewardGroups"]) {
            let Some(id) = text(&group["id"]) else {
                continue;
            };
            let me = &group["self"];

            self.groups.insert(
                id,
                GroupProgress {
                    campaign_id: text(&campaign["id"]),
                    name: text(&group["name"]).unwrap_or_default(),
                    status: QuestStatus::from_twitch(me["status"].as_str()),
                    current_minutes: count(&me["currentMinutesWatched"]),
                    current_subs: count(&me["currentSubs"]),
                    grant_count: count(&me["grantCount"]),
                    next_eligible_at: parse_time(&me["nextEligibleAt"]),
                    window_ends_at: parse_time(&me["currentWindow"]["expiresAt"]),
                    badges: values(&group["rewards"])
                        .filter_map(|reward| {
                            Some((
                                text(&reward["id"])?,
                                parse_badge(&reward["dropDetail"]["badge"])?,
                            ))
                        })
                        .collect(),
                    lane: parse_lane(group),
                    repeat: parse_repeatable(&group["progressCriteria"]["repeatableConfig"]),
                },
            );
        }
    }
}

pub fn parse_quests(available: &Value, inventory: &Value) -> Vec<Quest> {
    parse_available(available, &parse_progress(inventory))
}

fn parse_available(available: &Value, progress: &QuestProgress) -> Vec<Quest> {
    let records: Vec<&Value> = values(available).collect();
    let quests: Vec<Quest> = records
        .iter()
        .filter_map(|record| {
            let groups: Vec<QuestGroup> = values(&record["rewardGroups"])
                .filter_map(|group| {
                    let needs = &group["unlockRequirements"];

                    Some(QuestGroup {
                        id: text(&group["id"])?,
                        required_minutes: count(&needs["minuteWatchedGoal"]),
                        required_subs: count(&needs["subsGoal"])
                            .saturating_add(count(&needs["turboSubsGoal"]))
                            .saturating_add(count(&needs["eventTriggerGoal"])),
                        categories: values(&group["categories"])
                            .filter_map(parse_category)
                            .collect(),
                        rewards: values(&group["rewards"])
                            .filter_map(|reward| {
                                Some(QuestReward {
                                    id: text(&reward["id"])?,
                                    name: text(&reward["name"]).unwrap_or_default(),
                                    image_url: text(&reward["thumbnailImage"]["image1xURL"]),
                                    badges: Vec::new(),
                                    chest_size: None,
                                })
                            })
                            .collect(),
                        ..QuestGroup::default()
                    })
                })
                .collect();
            let mut quest = Quest {
                id: text(&record["id"])?,
                name: text(&record["name"]).unwrap_or_default(),
                brand: text(&record["brand"]).unwrap_or_default(),
                starts_at: parse_time(&record["startsAt"])?,
                ends_at: parse_time(&record["endsAt"])?,
                image_url: text(&record["image"]["image1xURL"]),
                summary: text(&record["summary"]).unwrap_or_default(),
                about_url: text(&record["aboutURL"]).or_else(|| text(&record["externalURL"])),
                web_url: None,
                sitewide: record["isSitewide"].as_bool().unwrap_or(false),
                category: parse_category(&record["game"]),
                groups,
                completed: false,
            };

            quest.name_categories();
            quest.follow(progress);

            Some(quest)
        })
        .collect();

    note_left_out("quests", records.len(), quests.len());

    quests
}

pub(crate) struct Viewer<'a> {
    pub user: &'a Value,
    pub inventory: &'a Value,
    // ! The login Twitch gives the token now: one stored before a rename names nobody, or someone
    // else, and the badge collection is read under it.
    pub login: String,
}

pub(crate) fn parse_viewer(body: &Value) -> Result<Viewer<'_>> {
    let user = body
        .pointer("/data/currentUser")
        .filter(|v| v.is_object())
        .ok_or_else(|| Error::InvalidResponse("currentUser missing".into()))?;
    let inventory = user
        .get("inventory")
        .filter(|v| v.is_object())
        .ok_or_else(|| Error::InvalidResponse("currentUser.inventory missing".into()))?;
    let login = text(&user["login"])
        .ok_or_else(|| Error::InvalidResponse("currentUser.login missing".into()))?;

    Ok(Viewer {
        user,
        inventory,
        login,
    })
}

// ! Twitch's global badges only: one of the account's own channel events belongs to that channel.
pub fn parse_owned_badges(body: &Value) -> Result<Vec<BadgeRef>> {
    let viewer = &body["data"]["channelViewer"];

    if !viewer.is_object() {
        return Err(Error::InvalidResponse("channelViewer missing".into()));
    }

    Ok(values(&viewer["earnedBadges"])
        .filter_map(parse_badge)
        .filter(|badge| !channel_badge(badge))
        .collect())
}

impl TwitchClient {
    // ! `listed`: the campaigns of the public list, which Twitch's own may leave out.
    pub async fn quests(&self, listed: &[String]) -> Result<QuestsRead> {
        let available = self.gql(Operation::Quests, Value::Null).await?;
        let progress = self.gql(Operation::QuestProgress, Value::Null).await?;
        let list = &available["data"]["rewardCampaignsAvailableToUser"];

        if !list.is_array() {
            return Err(Error::InvalidResponse(
                "rewardCampaignsAvailableToUser missing".into(),
            ));
        }

        let Viewer {
            user,
            inventory,
            login,
        } = parse_viewer(&progress)?;
        let owned = self
            .gql(Operation::OwnedBadges, json!({ "login": login }))
            .await?;

        let mut progress = parse_progress(inventory);

        if inventory["viewerRewardDropCampaignsInProgress"].is_null() {
            self.progress_by_campaign(list, listed, &mut progress)
                .await?;
        }

        let mut quests = parse_available(list, &progress);
        let tracks = self.tracks(&quests).await?;

        let now = Timestamp::now();

        for quest in &mut quests {
            quest.attach_tracks(&tracks, now);
        }

        Ok(QuestsRead {
            quests,
            progress,
            owned: parse_owned_badges(&owned)?,
            selected: parse_badge(&user["selectedBadge"]),
        })
    }

    async fn progress_by_campaign(
        &self,
        available: &Value,
        listed: &[String],
        progress: &mut QuestProgress,
    ) -> Result<()> {
        let now = Timestamp::now();
        let mut ids: Vec<String> = values(available)
            .filter(|campaign| parse_time(&campaign["endsAt"]).is_some_and(|end| end > now))
            .filter_map(|campaign| text(&campaign["id"]))
            .collect();

        for id in listed {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }

        for chunk in ids.chunks(LOOKUP_BATCH) {
            let answers = self
                .gql_batch(
                    Operation::QuestCampaignProgress,
                    chunk.iter().map(|id| json!({ "id": id })),
                )
                .await?;

            progress.add_answers(chunk, &answers);
        }

        Ok(())
    }

    // ! Asked only for the campaigns that may need it (`Quest::asks_tracks`), in one request; the
    // chests held are read only once a group opens one. A group never read stays farmed normally.
    async fn tracks(&self, quests: &[Quest]) -> Result<Tracks> {
        let now = Timestamp::now();
        let asked: Vec<Value> = quests
            .iter()
            .filter(|quest| quest.asks_tracks(now))
            .map(|quest| json!({"id": quest.id}))
            .collect();

        if asked.is_empty() {
            return Ok(Tracks::default());
        }

        let answers = self.gql_batch(Operation::QuestTracks, asked).await?;
        let mut tracks = Tracks::parse(&answers);
        let choices = tracks.choices();

        if !choices.is_empty() {
            let selections = self
                .gql(Operation::TrackSelections, json!({"tracks": choices}))
                .await?;

            tracks.select(&selections)?;
        }

        if tracks.opens_chests() {
            match self
                .gql(Operation::EarnedChests, Value::Null)
                .await
                .and_then(|body| tracks.hold(&body))
            {
                Ok(()) => {}
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) => tracing::debug!(
                    login = %self.login,
                    %error,
                    "chests held not read: what the last read said stands"
                ),
            }
        }

        Ok(tracks)
    }

    // ! Sent once: the miner asks again only on its own next try. `Some` is Twitch's refusal.
    pub async fn select_lane(&self, lane: &TrackLane) -> Result<Option<String>> {
        let response = self
            .gql_once(
                Operation::SetTrackSelection,
                json!({"input": {"track": lane.track, "lane": lane.lane}}),
                || true,
            )
            .await?;

        if let Some(error) = gql_error(Operation::SetTrackSelection, &response) {
            return Err(error);
        }

        let answer = &response["data"]["setTrackSelection"];

        if !answer.is_object() {
            return Err(Error::InvalidResponse("setTrackSelection missing".into()));
        }

        Ok(text(&answer["error"]))
    }

    pub async fn select_badge(&self, badge: &BadgeRef) -> Result<Option<BadgeRef>> {
        let response = self
            .gql(
                Operation::SelectBadge,
                json!({"input": {"badgeSetID": badge.set_id, "badgeSetVersion": badge.version}}),
            )
            .await?;

        if let Some(error) = gql_error(Operation::SelectBadge, &response) {
            return Err(error);
        }

        Ok(parse_badge(
            &response["data"]["selectGlobalBadge"]["user"]["selectedBadge"],
        ))
    }
}
