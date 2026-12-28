// ! Twitch's reward campaigns of one category, from the public list: Twitch's own answer to an
// account may leave some out. The sitewide ones come from the account's answer, with its tracks.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::account::SiteAccount;
use crate::domain::Category;
use crate::drops_api::{
    parse_first_channels, CampaignChannels, BADGES_MANUAL_REFRESH_GAP, BADGES_REFRESH_INTERVAL,
};
use crate::error::{Error, ErrorCode, Result};
use crate::requests::{RequestKind, RequestLog};
use crate::twitch::drops::parse_repeat;
use crate::twitch::quests::{Quest, QuestGroup, QuestReward};
use crate::twitch::{count, note_left_out, parse_time, text, values};
use miner_kit::feed::{FeedAnswer, FeedClient, FeedError};
use miner_kit::http::ReadError;

const MAX_CAMPAIGNS: usize = 1000;
// ! Of the live channels listed for a campaign, thousands at times: a few passes of asking Twitch.
const CHANNELS_KEPT: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RewardCatalog {
    pub quests: Vec<Quest>,
    // ! By campaign id: the live channels the API found offering it. Stale after a restart.
    #[serde(skip)]
    pub(crate) live_channels: HashMap<String, CampaignChannels>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_at: Option<Timestamp>,
    // ! The gap between two reads the API's `ratelimit-policy` last allowed, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowance_seconds: Option<u64>,
    #[serde(skip)]
    pub problem: Option<ErrorCode>,
}

impl RewardCatalog {
    // ! The list kept from the last start, its links checked as a fresh read's.
    pub fn kept(store: &impl miner_kit::store::Settings) -> Self {
        let mut catalog: Self = miner_kit::feed::cached(store);

        for quest in &mut catalog.quests {
            quest.web_url = crate::drops_api::valid_web_url(quest.web_url.take());
        }

        catalog
    }
}

impl FeedAnswer for RewardCatalog {
    const NAME: &'static str = "reward campaign list";
    const CACHE_KEY: &'static str = "rewards_cache";
    type Kind = RequestKind;

    const KIND: RequestKind = RequestKind::Rewards;
    const REFRESH_INTERVAL: Duration = BADGES_REFRESH_INTERVAL;
    const MANUAL_REFRESH_GAP: Duration = BADGES_MANUAL_REFRESH_GAP;
    const MAY_EMPTY: bool = true;

    fn parse(payload: &Value) -> std::result::Result<Self, FeedError> {
        parse_rewards(payload).map_err(|error| FeedError::Invalid(error.to_string()))
    }

    fn count(&self) -> usize {
        self.quests.len()
    }

    fn fetched_at(&self) -> Option<Timestamp> {
        self.fetched_at
    }

    fn mark_fetched(&mut self, at: Timestamp) {
        self.fetched_at = Some(at);
    }

    fn set_problem(&mut self, problem: Option<&FeedError>) {
        self.problem = problem.map(|problem| Error::from(problem.clone()).code());
    }

    fn allowance(&self) -> Option<Duration> {
        self.allowance_seconds.map(Duration::from_secs)
    }

    fn set_allowance(&mut self, allowance: Option<Duration>) {
        self.allowance_seconds = allowance.map(|allowance| allowance.as_secs());
    }

    fn meaningfully_changed(&self, previous: &Self) -> bool {
        self.quests != previous.quests
    }
}

pub type RewardCatalogClient = FeedClient<RewardCatalog>;

pub fn rewards_client(
    requests: RequestLog,
    site_account: &Arc<SiteAccount>,
) -> Result<RewardCatalogClient> {
    crate::drops_api::feed_client(crate::drops_api::rewards_url, requests, site_account)
}

pub fn parse_rewards(payload: &Value) -> Result<RewardCatalog> {
    let records = payload["campaigns"]
        .as_array()
        .ok_or_else(|| Error::InvalidResponse("reward campaigns must be a list".into()))?;

    if records.len() > MAX_CAMPAIGNS {
        return Err(ReadError::TooLarge.into());
    }

    let of_a_category: Vec<&Value> = records
        .iter()
        .filter(|record| record["isSitewide"].as_bool() == Some(false))
        .collect();
    let mut quests: Vec<Quest> = Vec::with_capacity(of_a_category.len());
    let mut live_channels = HashMap::new();

    for record in of_a_category.iter().copied() {
        let Some(quest) = parse_campaign(record) else {
            continue;
        };

        if quests.iter().any(|known| known.id == quest.id) {
            continue;
        }

        if let Some(channels) = parse_first_channels(record, CHANNELS_KEPT) {
            live_channels.insert(quest.id.clone(), channels);
        }

        quests.push(quest);
    }

    note_left_out("reward campaigns", of_a_category.len(), quests.len());

    Ok(RewardCatalog {
        quests,
        live_channels,
        fetched_at: Some(Timestamp::now()),
        ..RewardCatalog::default()
    })
}

fn parse_category(record: &Value) -> Option<Category> {
    Some(Category {
        id: text(&record["id"])?,
        name: text(&record["name"])?,
        slug: text(&record["slug"]),
        box_art_url: text(&record["boxArtUrl"]),
    })
}

fn parse_campaign(record: &Value) -> Option<Quest> {
    let category = parse_category(&record["game"]);
    let rewards: HashMap<String, QuestReward> = values(&record["rewards"])
        .filter_map(|reward| {
            let id = text(&reward["id"])?;

            Some((
                id.clone(),
                QuestReward {
                    id,
                    name: text(&reward["name"]).unwrap_or_default(),
                    image_url: text(&reward["thumbnailUrl"]),
                    badges: Vec::new(),
                    chest_size: None,
                },
            ))
        })
        .collect();
    let mut quest = Quest {
        id: text(&record["id"])?,
        name: text(&record["name"]).unwrap_or_default(),
        brand: text(&record["brand"]).unwrap_or_default(),
        starts_at: parse_time(&record["startAt"])?,
        ends_at: parse_time(&record["endAt"])?,
        image_url: text(&record["imageUrl"]),
        summary: text(&record["summary"]).unwrap_or_default(),
        about_url: text(&record["aboutUrl"]).or_else(|| text(&record["externalUrl"])),
        web_url: crate::drops_api::valid_web_url(text(&record["webUrl"])),
        sitewide: false,
        category,
        groups: values(&record["groups"])
            .filter_map(|group| parse_group(group, &rewards))
            .collect(),
        completed: false,
    };

    quest.name_categories();

    Some(quest)
}

fn parse_group(group: &Value, rewards: &HashMap<String, QuestReward>) -> Option<QuestGroup> {
    let needs = &group["requirement"];

    Some(QuestGroup {
        id: text(&group["id"])?,
        required_minutes: count(&needs["requiredMinutes"]),
        required_subs: count(&needs["requiredSubs"])
            .saturating_add(count(&needs["requiredTurboSubs"]))
            .saturating_add(count(&needs["requiredEvents"])),
        categories: values(&group["categories"])
            .filter_map(parse_category)
            .collect(),
        rewards: values(&group["rewardIds"])
            .filter_map(|id| rewards.get(id.as_str()?).cloned())
            .collect(),
        repeat: parse_repeat(&group["repeat"]),
        ..QuestGroup::default()
    })
}
