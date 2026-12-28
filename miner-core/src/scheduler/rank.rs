use super::*;

use miner_kit::balances::KeptBalances;
use miner_kit::pauses::Pauses;

use std::collections::HashSet;

use jiff::Timestamp;

use crate::config::{AccountSettings, CategoryEntry, FarmRowKind, FarmSort};
use crate::domain::{BenefitKind, Campaign};

// ! What Twitch answered of the campaigns that count only where it offers them
// (`Campaign::needs_offer`), by campaign id.
#[derive(Debug, Default)]
pub struct QuestOffers {
    // ! Why the live channels of its category do not count for it.
    pub blocks: HashMap<String, QueueBlock>,
    // ! The ids of the channels offering it.
    pub offering: HashMap<String, HashSet<String>>,
}

impl QuestOffers {
    pub fn counts(&self, campaign: &Campaign, channel: &Channel) -> bool {
        !campaign.needs_offer()
            || self
                .offering
                .get(&campaign.id)
                .is_some_and(|channels| channels.contains(&channel.id))
    }
}

// ! What one ranking reads, worked out once per plan: the settings, the
// games of the Steam accounts this account takes (`steam_links`), the Drops
// it ignores, and the reward kinds in the rows' order.
pub struct FarmInput<'a> {
    pub settings: &'a AccountSettings,
    pub owned: &'a [CategoryEntry],
    pub ignored: Vec<String>,
    pub priority: Vec<BenefitKind>,
    pub spread_rank: usize,
    // ! The account's own channel id: Twitch credits neither points nor Drops on it, so no slot
    // ever watches it.
    pub own_channel: Option<&'a str>,
    // ! The logins of the channels the account follows, as last read.
    pub followed: HashSet<&'a str>,
    // ! The quiet hours to come: nothing is farmed then.
    pub pauses: Pauses,
    // ! The balances the points channels are compared by, with `balance_priority` on.
    pub balances: Option<&'a KeptBalances>,
    pub offers: Option<&'a QuestOffers>,
}

impl<'a> FarmInput<'a> {
    pub fn new(
        settings: &'a AccountSettings,
        owned: &'a [CategoryEntry],
        spread_rank: usize,
    ) -> Self {
        Self {
            settings,
            owned,
            ignored: settings.ignored_drop_ids(),
            priority: settings.farm.reward_priority(),
            spread_rank,
            own_channel: None,
            followed: HashSet::new(),
            pauses: Pauses::default(),
            balances: None,
            offers: None,
        }
    }

    pub fn with_offers(self, offers: &'a QuestOffers) -> Self {
        Self {
            offers: Some(offers),
            ..self
        }
    }

    pub fn offer_block(&self, campaign_id: &str) -> Option<QueueBlock> {
        self.offers?.blocks.get(campaign_id).copied()
    }

    pub fn with_own_channel(self, own_channel: &'a str) -> Self {
        Self {
            own_channel: Some(own_channel),
            ..self
        }
    }

    pub fn with_followed(self, followed: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            followed: followed.into_iter().collect(),
            ..self
        }
    }

    pub fn with_balances(self, balances: Option<&'a KeptBalances>) -> Self {
        Self { balances, ..self }
    }

    pub fn with_pauses(self, pauses: Pauses) -> Self {
        Self { pauses, ..self }
    }
}

// ! Why a campaign is left out, with the exclusion or the row that keeps it
// out when one does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub reason: LeftOutReason,
    pub excluded_by: Option<ExcludedBy>,
    pub row: Option<FarmRowKind>,
}

impl From<LeftOutReason> for Refusal {
    fn from(reason: LeftOutReason) -> Self {
        Self {
            reason,
            excluded_by: None,
            row: None,
        }
    }
}

// ! (tier, place within the tier, « Then, order by », reward kind).
pub(super) type RankKey = (u8, i64, i64, usize);

fn sort_value(sort: FarmSort, campaign: &Campaign, now: Timestamp, ignored: &[String]) -> i64 {
    match sort {
        FarmSort::EndingSoonest => campaign.ends_at.as_second(),
        FarmSort::LowestRemaining => i64::from(campaign.remaining_minutes(now, ignored)),
    }
}

fn reward_rank(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
    ignored: &[String],
) -> usize {
    campaign
        .next_drop(now, ignored, &input.priority)
        .map_or(input.priority.len(), |drop| {
            BenefitKind::rank_of(drop.benefits.iter().map(|b| b.kind), &input.priority)
        })
}

// ! A campaign is ranked (`Ok`) or left out for one reason: its rewards earned
// first, then a setting that excludes it, then what keeps it from being watched.
pub(super) fn rank_key(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Result<(QueueReason, RankKey), Refusal> {
    let settings = input.settings;
    let farm = &settings.farm;
    let idle = |ignored: &[String]| {
        campaign
            .next_drop(now, ignored, &input.priority)
            .is_none()
            .then(|| idle_reason(campaign, now, ignored))
    };

    if let Some(reason) = idle(&input.ignored).filter(|reason| reason.earned()) {
        return Err(reason.into());
    }

    if let Some(refusal) = exclusion(
        settings,
        campaign,
        CampaignSides::of(campaign, now, &input.ignored),
    ) {
        return Err(refusal);
    }

    if let Some(refusal) = channels_excluded(settings, campaign) {
        return Err(refusal);
    }

    // ! From here on, only the rewards of the sides it is farmed for count.
    let ignored = &campaign_ignored(input, campaign, now);

    if let Some(reason) = idle(ignored) {
        return Err(reason.into());
    }

    if !campaign.active_at(now) {
        return Err(LeftOutReason::NotActive.into());
    }

    if campaign
        .creator
        .as_ref()
        .is_some_and(|creator| !creator.progress_read)
    {
        return Err(LeftOutReason::ProgressUnread.into());
    }

    if farm.skip_unfinishable && !campaign.can_finish(now, ignored, &input.pauses) {
        return Err(LeftOutReason::Unfinishable.into());
    }

    let by_hand = farm.campaign_order.iter().position(|id| id == &campaign.id);
    let sort = sort_value(farm.sort, campaign, now, ignored);
    let reward = reward_rank(input, campaign, now, ignored);

    match (by_hand, row_of(input, campaign, now)) {
        (Some(_), Err(refusal)) if refusal.reason == LeftOutReason::NotPinned => Err(refusal),
        (Some(index), _) => Ok((QueueReason::Ordered, (0, index as i64, 0, 0))),
        (None, Err(refusal)) => Err(refusal),
        (None, Ok((reason, position, place))) => {
            Ok((reason, (1 + position as u8, place, sort, reward)))
        }
    }
}

// ! The place a campaign left out would have in the order, whatever keeps it out: among those placed
// by hand, else in the first row meant for it, one that takes campaigns before one that does not.
fn left_out_key(input: &FarmInput<'_>, campaign: &Campaign, now: Timestamp) -> RankKey {
    let farm = &input.settings.farm;

    if let Some(index) = farm.campaign_order.iter().position(|id| id == &campaign.id) {
        return (0, index as i64, 0, 0);
    }

    let ignored = &campaign_ignored(input, campaign, now);
    let meant = |on: bool| {
        farm.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.takes() == on)
            .find_map(|(position, row)| {
                row_fit(input, campaign, ignored, now, row)
                    .map(|fit| (position, fit.unwrap_or_default()))
            })
    };
    let (position, place) = meant(true)
        .or_else(|| meant(false))
        .unwrap_or((farm.rows.len(), 0));

    (
        1 + position as u8,
        place,
        sort_value(farm.sort, campaign, now, ignored),
        reward_rank(input, campaign, now, ignored),
    )
}

// ! Where the user's order puts a campaign: its tier (0 for the campaigns
// placed by hand, then one per row, in its order), then its place among
// those placed by hand or within its row. Campaigns of equal standing are
// ordered by « Then, order by ».
pub(super) type Standing = (u8, i64);

pub(super) type Ranked<'a> = (
    Vec<(&'a Campaign, QueueReason, Standing)>,
    Vec<LeftOutCampaign>,
);

// ! A campaign already over is neither ranked nor left out.
pub(super) fn rank_standings<'a>(
    input: &FarmInput<'_>,
    campaigns: &'a [Campaign],
    now: Timestamp,
) -> Ranked<'a> {
    let mut ranked: Vec<(&Campaign, QueueReason, RankKey)> = Vec::new();
    let mut left_out = Vec::new();

    for campaign in campaigns.iter().filter(|c| c.ends_at > now) {
        match rank_key(input, campaign, now) {
            Ok((reason, key)) => ranked.push((campaign, reason, key)),
            Err(refusal) => left_out.push((campaign, refusal, left_out_key(input, campaign, now))),
        }
    }

    ranked.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.id.cmp(&b.0.id)));
    left_out.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.id.cmp(&b.0.id)));

    let left_out = left_out
        .into_iter()
        .map(|(campaign, refusal, key)| LeftOutCampaign {
            campaign_id: campaign.id.clone(),
            reason: refusal.reason,
            excluded_by: refusal.excluded_by,
            row: refusal.row,
            position: ranked.partition_point(|(c, _, ahead)| (ahead, &c.id) < (&key, &campaign.id)),
        })
        .collect();

    let ranked = ranked
        .into_iter()
        .map(|(c, reason, key)| (c, reason, (key.0, key.1)))
        .collect();

    (ranked, left_out)
}

pub fn rank_campaigns<'a>(
    input: &FarmInput<'_>,
    campaigns: &'a [Campaign],
    now: Timestamp,
) -> Vec<(&'a Campaign, QueueReason)> {
    rank_standings(input, campaigns, now)
        .0
        .into_iter()
        .map(|(c, reason, _)| (c, reason))
        .collect()
}
