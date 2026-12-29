use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use jiff::Timestamp;
use miner_kit::pauses::Pauses;
use miner_kit::sync::{read_locked, write_locked};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

// ! Where ttv-alerts.com lists a game's campaigns.
pub(crate) const GAME_PAGES: &str = "/drops/";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "CategoryType")]
pub struct Category {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub box_art_url: Option<String>,
}

impl Category {
    pub fn slug(&self) -> String {
        self.slug
            .clone()
            .unwrap_or_else(|| miner_kit::text::category_slug(&self.name))
    }
}

// ! Twitch's stream read names a game without its box art, whose address the id alone cannot give
// (an IGDB game's carries `_IGDB`): it comes from the other answers that hold it.
#[derive(Debug, Clone, Default)]
pub struct BoxArts(Arc<RwLock<HashMap<String, String>>>);

impl BoxArts {
    pub fn remember<'a>(&self, pairs: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) {
        let mut known = pairs
            .into_iter()
            .filter_map(|(id, url)| Some((id, url?)))
            .filter(|(id, _)| !id.is_empty())
            .peekable();

        if known.peek().is_none() {
            return;
        }

        let mut arts = write_locked(&self.0);

        for (id, url) in known {
            if arts.get(id).map(String::as_str) != Some(url) {
                arts.insert(id.to_owned(), url.to_owned());
            }
        }
    }

    pub fn remember_categories<'a>(&self, categories: impl IntoIterator<Item = &'a Category>) {
        self.remember(
            categories
                .into_iter()
                .map(|category| (category.id.as_str(), category.box_art_url.as_deref())),
        );
    }

    pub fn fill<'a>(&self, channels: impl IntoIterator<Item = &'a mut Channel>) {
        self.fill_categories(
            channels
                .into_iter()
                .filter_map(|channel| channel.category.as_mut()),
        );
    }

    pub fn fill_categories<'a>(&self, categories: impl IntoIterator<Item = &'a mut Category>) {
        let arts = read_locked(&self.0);

        for category in categories
            .into_iter()
            .filter(|category| category.box_art_url.is_none())
        {
            category.box_art_url = arts.get(&category.id).cloned();
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "ChannelRefType")]
pub struct ChannelRef {
    pub id: String,
    pub login: String,
    #[serde(default)]
    pub display_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum BenefitKind {
    Badge,
    Emote,
    InGameItem,
    #[default]
    Other,
}

impl BenefitKind {
    // ! A badge or an emote is owned or not: a second award of it brings nothing.
    pub fn held_once(self) -> bool {
        matches!(self, Self::Badge | Self::Emote)
    }

    pub const ALL: [Self; 4] = [Self::Badge, Self::Emote, Self::InGameItem, Self::Other];

    pub fn from_twitch(distribution_type: Option<&str>) -> Self {
        match distribution_type {
            Some("BADGE") => Self::Badge,
            Some("EMOTE") => Self::Emote,
            Some("DIRECT_ENTITLEMENT") => Self::InGameItem,
            _ => Self::Other,
        }
    }

    // ! The public catalogue's `kind` (`DropRewardKind`).
    pub fn from_catalogue(kind: Option<&str>) -> Self {
        match kind {
            Some("BADGE") => Self::Badge,
            Some("EMOTE") => Self::Emote,
            Some("IN_GAME_ITEM") => Self::InGameItem,
            _ => Self::Other,
        }
    }

    // ! The best (lowest) rank among a drop's benefits: a chest offering
    // several kinds is as wanted as its most wanted one.
    pub fn rank_of(kinds: impl Iterator<Item = Self>, priority: &[Self]) -> usize {
        kinds
            .map(|kind| {
                priority
                    .iter()
                    .position(|p| *p == kind)
                    .unwrap_or(priority.len())
            })
            .min()
            .unwrap_or(priority.len())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "BadgeRefType")]
pub struct BadgeRef {
    pub set_id: String,
    pub version: String,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
}

impl BadgeRef {
    pub fn key(&self) -> String {
        crate::badges::badge_key(&self.set_id, &self.version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "BenefitType")]
pub struct Benefit {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: BenefitKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    // ! A chest gives one of its badges at random: `badges` lists them all.
    #[serde(default)]
    pub badges: Vec<BadgeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chest_size: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RepeatType")]
pub struct Repeat {
    pub times: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub every_hours: Option<u32>,
}

impl Repeat {
    pub fn every(&self) -> Option<jiff::SignedDuration> {
        self.every_hours
            .filter(|hours| *hours > 0)
            .map(|hours| jiff::SignedDuration::from_hours(i64::from(hours)))
    }
}

// ! An evolution counts only while the badge it evolves from is equipped; `from` is unknown until the badge list names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "EvolutionType")]
pub struct Evolution {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub from: Option<BadgeRef>,
    pub owned: bool,
}

impl Evolution {
    pub fn ready(&self) -> bool {
        self.from.is_some() && self.owned
    }
}

// ! A reward group on one lane of a Twitch reward track (a line of evolutions, say): its watch
// time counts only while its lane is the one equipped in the Drops panel. `refused` keeps it out
// once Twitch would not equip it, until it is asked again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "TrackLaneType")]
pub struct TrackLane {
    pub track: String,
    pub lane: String,
    pub equipped: bool,
    #[serde(default)]
    pub refused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "TimedDropType")]
pub struct TimedDrop {
    pub id: String,
    pub name: String,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub required_minutes: u32,
    #[serde(default)]
    pub required_subs: u32,
    #[serde(default)]
    pub current_subs: u32,
    #[serde(default)]
    pub current_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instance_id: Option<String>,
    #[serde(default)]
    pub claimed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preconditions_met: Option<bool>,
    #[serde(default)]
    pub precondition_drop_ids: Vec<String>,
    #[serde(default)]
    pub benefits: Vec<Benefit>,
    #[serde(default)]
    pub badge_owned: bool,
    // ! A repeated drop is earned once per period, `times` periods in all:
    // `claimed` and the minutes are those of the current period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub repeat: Option<Repeat>,
    // ! Set only when a repeated drop's reward is earned once, after every
    // period: `can_finish` then needs the whole repeat to fit, not just the
    // next period. Unset (the common case), each period grants its own
    // reward on its own, like Twitch itself credits it.
    #[serde(default)]
    pub after_all: bool,
    #[serde(default)]
    pub periods_done: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_period_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub evolution: Option<Evolution>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lane: Option<TrackLane>,
    // ! Set on a watch group that opens a chest given by another group (for a subscription, say),
    // once the account's chests were read: Twitch counts everyone's minutes there but grants it
    // only to an account holding that chest unopened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chest_held: Option<bool>,
    // ! Twitch's `EVENT_TRIGGERED` group: earned when something happens in a stream (a broken
    // Piñata), never by watching. It carries no watch time nor subscription, so its zeros must not
    // read as a drop already done or one to farm.
    #[serde(default)]
    pub event_triggered: bool,
}

// ! Twitch can go on adding minutes to a reward past what it asks, one of an evolution not equipped
// say: they count for nothing. Every reward's count goes through here before anything reads it.
pub fn counted_minutes(watched: u32, required: u32) -> u32 {
    if required == 0 {
        watched
    } else {
        watched.min(required)
    }
}

impl TimedDrop {
    // ! A drop without watch time is earned by its subscriptions alone, not by its zero minutes, and
    // an event drop only by Twitch's own claim.
    pub fn complete(&self) -> bool {
        match self.repeat {
            Some(repeat) => self.periods_done >= repeat.times,
            None => {
                self.claimed
                    || (!self.event_triggered
                        && self.current_minutes >= self.required_minutes
                        && self.subs_met())
            }
        }
    }

    pub fn periods(&self) -> u32 {
        self.repeat.map_or(1, |repeat| repeat.times.max(1))
    }

    pub fn waiting(&self, now: Timestamp) -> bool {
        self.next_period_at.is_some_and(|at| at > now)
    }

    pub fn earned_for_now(&self, now: Timestamp) -> bool {
        self.complete()
            || self.claimed
            || (!self.event_triggered && self.current_minutes >= self.required_minutes)
            || self.waiting(now)
    }

    pub fn claimable(&self) -> bool {
        !self.claimed && self.instance_id.is_some()
    }

    pub fn remaining_minutes(&self) -> u32 {
        self.required_minutes.saturating_sub(self.current_minutes)
    }

    pub fn minutes_left(&self, now: Timestamp) -> u32 {
        let periods = self.periods().saturating_sub(self.periods_done);

        if self.repeat.is_none() || periods == 0 {
            return if self.complete() {
                0
            } else {
                self.remaining_minutes()
            };
        }

        if self.claimed || self.waiting(now) {
            periods.saturating_mul(self.required_minutes)
        } else {
            (periods - 1)
                .saturating_mul(self.required_minutes)
                .saturating_add(self.remaining_minutes())
        }
    }

    pub fn active_at(&self, now: Timestamp) -> bool {
        self.starts_at <= now && now < self.ends_at
    }

    // ! Only Twitch's own count says a subscription was made: one running
    // already, Prime or a renewal never counts for a drop.
    pub fn subs_counted(&self) -> bool {
        self.current_subs >= self.required_subs
    }

    // ! Twitch earns a drop on either its watch time or its subscription count:
    // only a drop without watch time waits for the subscriptions.
    pub fn subs_met(&self) -> bool {
        self.required_minutes > 0 || self.subs_counted()
    }

    pub fn minable(&self, excluded: &[String]) -> bool {
        !self.event_triggered
            && self.subs_met()
            && !self.badge_owned
            && self.evolution.as_ref().is_none_or(Evolution::ready)
            && self.lane.as_ref().is_none_or(|lane| !lane.refused)
            && self.chest_held != Some(false)
            && !excluded.iter().any(|id| id == &self.id)
    }

    pub fn earnable(&self, now: Timestamp, excluded: &[String]) -> bool {
        !self.complete() && self.minable(excluded) && self.ends_at > now
    }

    pub fn gives(&self, kind: BenefitKind) -> bool {
        self.benefits.iter().any(|b| b.kind == kind)
    }

    pub fn gives_badge(&self) -> bool {
        self.gives(BenefitKind::Badge)
    }
}

// ! In rank order: "linked first" mines a known link, then an unknown one, then a known lack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkStanding {
    Ready,
    Unknown,
    NotLinked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "UPPERCASE")]
#[ts(repr(enum = name))]
pub enum CampaignStatus {
    #[default]
    Active,
    Upcoming,
    Expired,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum CampaignKind {
    #[default]
    Drops,
    Quest,
    // ! The event of one channel (`twitch::creator_badges`): its badges are never counted nor listed
    // among Twitch's global ones.
    CreatorBadge,
}

// ! The channel of a `CREATOR_BADGE` campaign, the only one it is earned on, and where the account
// knows it from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CreatorType")]
pub struct Creator {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub live: bool,
    pub followed: bool,
    // ! The account is banned or timed out there: it cannot watch it.
    #[serde(default)]
    pub banned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub top_supporters: Option<TopSupporters>,
    // ! Twitch told lately what the account has of its badges: without it, one already obtained
    // would be watched for nothing.
    #[serde(skip)]
    #[ts(skip)]
    pub progress_read: bool,
}

// ! The badge of an event kept for its `places` first gifters: no watch earns it, so it is no drop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "TopSupportersType")]
pub struct TopSupporters {
    pub places: u32,
    pub badge: BadgeRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CampaignType")]
pub struct Campaign {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: CampaignKind,
    pub category: Category,
    // ! The watch counts on any of the categories; `game` is the first.
    #[serde(default)]
    pub categories: Vec<Category>,
    // ! Only Twitch's event campaigns carry it: any live channel of their
    // categories counts, with no per-channel "Drops & More" confirmation.
    #[serde(default)]
    pub sitewide: bool,
    pub status: CampaignStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub linked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub link_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    // ! From the public catalogue only: its game's page on ttv-alerts.com, anchored to the campaign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub web_url: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[serde(default)]
    pub allowed_channels: Vec<ChannelRef>,
    #[serde(default)]
    pub live_channels: Vec<Channel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub live_channels_read_at: Option<Timestamp>,
    #[serde(default)]
    pub drops: Vec<TimedDrop>,
    // ! Whether Twitch requires linking this campaign's game account before a
    // claim is actually delivered (set once, from the same drops/benefits the
    // miner's claim loop reads): a campaign of badges and emotes needs none.
    #[serde(default = "Campaign::drops_need_link_default")]
    pub needs_link: bool,
    #[serde(default)]
    pub in_inventory: bool,
    // ! Set on a `CREATOR_BADGE` campaign only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub creator: Option<Creator>,
}

impl Campaign {
    pub fn of_creator(&self) -> bool {
        self.kind == CampaignKind::CreatorBadge
    }

    // ! A channel's event has no category: whatever the channel streams counts.
    pub fn own_category(&self) -> Option<&Category> {
        (!self.of_creator()).then_some(&self.category)
    }

    // ! Twitch hands its chat badges and emotes out itself, though it says "not connected" for
    // their campaign too: a campaign of these only has no game account to link.
    pub fn drops_need_link(drops: &[TimedDrop]) -> bool {
        let mut benefits = drops.iter().flat_map(|d| &d.benefits).peekable();

        benefits.peek().is_none()
            || benefits.any(|b| !matches!(b.kind, BenefitKind::Badge | BenefitKind::Emote))
    }

    // ! Only for deserializing data from before `needs_link` was stored: never
    // right after a fresh parse, which always sets the real field.
    fn drops_need_link_default() -> bool {
        true
    }

    // ! Twitch answers a claim on a game the account has not linked as if it
    // took it, and gives nothing: the drop waits for the link.
    pub fn claims_delivered(&self) -> bool {
        self.linked != Some(false) || !self.needs_link
    }

    // ! `linked` stays unknown for a campaign the account never started, from the public
    // catalogue, when no other campaign of its game says how that game account stands.
    pub fn link_standing(&self) -> LinkStanding {
        if self.kind != CampaignKind::Drops || !self.needs_link {
            return LinkStanding::Ready;
        }

        match self.linked {
            Some(true) => LinkStanding::Ready,
            None => LinkStanding::Unknown,
            Some(false) => LinkStanding::NotLinked,
        }
    }

    pub fn active_at(&self, now: Timestamp) -> bool {
        self.status == CampaignStatus::Active && self.starts_at <= now && now < self.ends_at
    }

    pub fn finished(&self, now: Timestamp, excluded: &[String]) -> bool {
        self.drops.iter().any(TimedDrop::complete)
            && !self.drops.iter().any(|d| d.earnable(now, excluded))
    }

    pub fn remaining_minutes(&self, now: Timestamp, excluded: &[String]) -> u32 {
        self.drops
            .iter()
            .filter(|d| d.earnable(now, excluded))
            .map(|d| d.minutes_left(now))
            .max()
            .unwrap_or(0)
    }

    // ! The minutes the campaign keeps the drop slot from now on: its rewards
    // progress together, and a repeated one only holds it for its open period.
    // `fitting`: only the rewards that still fit count.
    pub fn hold_minutes(
        &self,
        now: Timestamp,
        excluded: &[String],
        pauses: &Pauses,
        fitting: bool,
    ) -> u32 {
        self.drops
            .iter()
            .filter(|d| d.earnable(now, excluded) && d.active_at(now) && !d.earned_for_now(now))
            .filter(|d| !fitting || self.fits(d, now, pauses))
            .map(|d| {
                let window = pauses.watched(now, d.ends_at.min(self.ends_at)).as_mins();

                self.minutes_before(d)
                    .saturating_add(d.remaining_minutes())
                    .min(u32::try_from(window).unwrap_or(u32::MAX))
            })
            .max()
            .unwrap_or(0)
    }

    // ! Kept while one reward still fits in its window: the shorter ones are not lost.
    // A repeat whose periods each grant their own reward only needs its next
    // period to open and be watched before the end; one with a single final
    // reward (`after_all`) needs every remaining period to fit instead.
    pub fn can_finish(&self, now: Timestamp, excluded: &[String], pauses: &Pauses) -> bool {
        self.rewards_from(now, excluded, pauses) > 0
            || !self.drops.iter().any(|d| d.earnable(now, excluded))
    }

    // ! How many rewards still fit in their window for a watch that begins at `now`.
    pub fn rewards_from(&self, now: Timestamp, excluded: &[String], pauses: &Pauses) -> usize {
        self.drops
            .iter()
            .filter(|d| d.earnable(now, excluded) && self.fits(d, now, pauses))
            .count()
    }

    fn fits(&self, drop: &TimedDrop, now: Timestamp, pauses: &Pauses) -> bool {
        let open = !drop.claimed && !drop.waiting(now);
        let start = drop
            .starts_at
            .max(now)
            .max(drop.next_period_at.unwrap_or(now));
        let periods = if drop.repeat.is_some() && !drop.after_all {
            1
        } else {
            drop.periods().saturating_sub(drop.periods_done).max(1)
        };
        let last_start = match drop.repeat.and_then(|r| r.every()) {
            Some(every) => i32::try_from(periods - 1)
                .ok()
                .and_then(|n| every.checked_mul(n))
                .and_then(|span| start.checked_add(span).ok()),
            None => Some(start),
        };
        let Some(last_start) = last_start else {
            return false;
        };
        let last = if periods == 1 && open {
            drop.remaining_minutes()
        } else {
            drop.required_minutes
        };
        let window = pauses.watched(last_start, drop.ends_at.min(self.ends_at));

        i64::from(self.minutes_before(drop).saturating_add(last)) <= window.as_mins()
    }

    // ! The minutes of the rewards it waits for: they are watched one after the other, those of a
    // same step together.
    fn minutes_before(&self, drop: &TimedDrop) -> u32 {
        fn before(campaign: &Campaign, drop: &TimedDrop, steps: usize) -> u32 {
            campaign
                .drops
                .iter()
                .filter(|d| {
                    steps > 0 && !d.complete() && drop.precondition_drop_ids.contains(&d.id)
                })
                .map(|d| before(campaign, d, steps - 1).saturating_add(d.remaining_minutes()))
                .max()
                .unwrap_or(0)
        }

        before(self, drop, self.drops.len())
    }

    // ! Claimed, it no longer holds back the rewards that wait for it: what Twitch last said of
    // them is over, and `open` looks at the rewards they name.
    pub fn open_after(&mut self, drop_id: &str) {
        for drop in &mut self.drops {
            if drop.precondition_drop_ids.iter().any(|id| id == drop_id) {
                drop.preconditions_met = None;
            }
        }
    }

    // ! A watch moves it now: started, not earned for its period, the rewards before it earned.
    fn open(&self, drop: &TimedDrop, now: Timestamp, excluded: &[String]) -> bool {
        !drop.earned_for_now(now)
            && drop.active_at(now)
            && drop.minable(excluded)
            && drop.preconditions_met.unwrap_or(true)
            && drop
                .precondition_drop_ids
                .iter()
                .all(|id| self.drops.iter().any(|d| d.id == *id && d.complete()))
    }

    // ! A watch now brings a reward of that kind closer: it is open, or waits behind one that is,
    // the rewards on its way being its price.
    pub fn leads_to(&self, kind: BenefitKind, now: Timestamp, excluded: &[String]) -> bool {
        let mut way: Vec<&TimedDrop> = self
            .drops
            .iter()
            .filter(|d| d.gives(kind) && d.earnable(now, excluded))
            .collect();
        let mut at = 0;

        while let Some(&drop) = way.get(at) {
            if self.open(drop, now, excluded) {
                return true;
            }

            for before in &self.drops {
                if drop.precondition_drop_ids.contains(&before.id)
                    && before.earnable(now, excluded)
                    && !way.iter().any(|known| known.id == before.id)
                {
                    way.push(before);
                }
            }

            at += 1;
        }

        false
    }

    pub fn next_drop(
        &self,
        now: Timestamp,
        excluded: &[String],
        priority: &[BenefitKind],
    ) -> Option<&TimedDrop> {
        self.drops
            .iter()
            .filter(|d| self.open(d, now, excluded))
            .min_by_key(|d| {
                (
                    BenefitKind::rank_of(d.benefits.iter().map(|b| b.kind), priority),
                    d.required_minutes,
                    d.id.clone(),
                )
            })
    }

    pub fn gives_badge(&self, now: Timestamp, excluded: &[String]) -> bool {
        self.kind == CampaignKind::Quest
            || self
                .drops
                .iter()
                .any(|d| d.gives_badge() && d.earnable(now, excluded))
    }

    // ! A Twitch campaign of one category counts only on the channels Twitch offers it on.
    pub fn needs_offer(&self) -> bool {
        self.kind == CampaignKind::Quest && !self.sitewide
    }

    pub fn evolves(&self) -> bool {
        self.drops.iter().any(|d| d.evolution.is_some())
    }

    // ! What a watch or an event of the campaign is for: a quest, or the drop
    // when it gives a badge; without a drop, every drop of the campaign.
    pub fn mined_for_badge(&self, drop_id: Option<&str>) -> bool {
        self.kind == CampaignKind::Quest
            || match drop_id {
                Some(id) => self
                    .drops
                    .iter()
                    .find(|d| d.id == id)
                    .is_some_and(TimedDrop::gives_badge),
                None => !self.drops.is_empty() && self.drops.iter().all(TimedDrop::gives_badge),
            }
    }

    // ! Its page on ttv-alerts.com: the badge a drop gives, else its game's, as the public
    // catalogue addresses it, else as the site writes a game's name. The site lists no channel's
    // own badge.
    pub fn site_page(&self, drop_id: Option<&str>) -> Option<String> {
        if self.of_creator() {
            return None;
        }

        let badge = drop_id
            .and_then(|id| self.drops.iter().find(|d| d.id == id))
            .and_then(|drop| {
                drop.benefits
                    .iter()
                    .find(|benefit| benefit.kind == BenefitKind::Badge)
            })
            .and_then(|benefit| match benefit.badges.as_slice() {
                [badge] => Some(badge),
                _ => None,
            });

        if let Some(badge) = badge {
            return Some(format!(
                "/badges/{}",
                crate::slugs::badge_slug(&badge.set_id, &badge.version)
            ));
        }

        let game = self
            .web_url
            .as_deref()
            .and_then(|url| url::Url::parse(url).ok())
            .map(|url| url.path().to_owned())
            .filter(|path| path.starts_with(GAME_PAGES))
            .unwrap_or_else(|| {
                format!(
                    "{GAME_PAGES}{}",
                    crate::slugs::site_slug(&self.category.name)
                )
            });

        Some(game)
    }

    pub fn played(&self) -> impl Iterator<Item = &Category> {
        std::iter::once(&self.category).chain(
            self.categories
                .iter()
                .filter(move |category| category.id != self.category.id),
        )
    }

    pub fn plays(&self, category: &Category) -> bool {
        std::iter::once(&self.category)
            .chain(&self.categories)
            .any(|g| {
                g.id == category.id
                    || (!g.name.is_empty() && g.name.eq_ignore_ascii_case(&category.name))
            })
    }

    pub fn accepts_channel(&self, channel_id: &str) -> bool {
        self.allowed_channels.is_empty() || self.allowed_channels.iter().any(|c| c.id == channel_id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SearchCategoryType")]
pub struct SearchCategory {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub box_art_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SearchChannelType")]
pub struct SearchChannel {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub live: bool,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "ChannelType")]
pub struct Channel {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub live: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub broadcast_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub viewers: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<Category>,
    // ! The live title, read with the stream: the channel points side of an
    // excluded word skips a channel whose title holds it as a whole word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default)]
    pub drops_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "PointsStateType")]
pub struct PointsState {
    pub balance: i64,
    // ! Twitch answered without a balance and none was known: `balance` says nothing yet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub balance_unknown: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub earned_session: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub streak: Option<WatchStreak>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_bonus_at: Option<Timestamp>,
    #[serde(default)]
    pub subscribed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub look: Option<PointsLook>,
}

// ! What a channel calls its points and the icon it draws them with, each where it chose its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "PointsLookType")]
pub struct PointsLook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "WatchStreakType")]
pub struct WatchStreak {
    pub count: u32,
    #[serde(default)]
    pub missed_streams: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub expires_at: Option<Timestamp>,
    #[serde(skip)]
    pub extended_at: Option<Timestamp>,
    // ! The broadcasts of each missed stream: one cut and started again has several.
    #[serde(skip)]
    pub missed: Vec<Vec<String>>,
}

// ! Where saving a streak whose stream was missed stands: on the channel's row, and in the journal
// once it is settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum StreakSave {
    // ! A clip or the replay of the missed stream: being watched, or what saved the streak.
    Clip,
    Replay,
    // ! « Protect » or « Save the watch streak » is off on the channel.
    Off,
    // ! A streak of one stream: Twitch never lets it be saved.
    TooShort,
    // ! An exclusion covers the channel on the channel points side.
    Excluded,
    // ! Every place watches something else, now and until the end.
    WaitingPlace,
    NoPlace,
    NoRecording,
    // ! No clip, and a replay that cannot be watched for long enough.
    ReplayTooShort,
    SubscribersOnly,
    NoTime,
    // ! Twitch goes on counting the stream as missed after a clip or its replay was watched.
    StillMissed,
    // ! Its clips were not read, or a report was not taken: a network that blocks it, or an outage.
    Unreachable,
}

impl StreakSave {
    // ! In the view of a channel: a recording is being watched right now.
    pub fn watching(self) -> bool {
        matches!(self, Self::Clip | Self::Replay)
    }

    pub fn describe(self) -> &'static str {
        match self {
            Self::Clip => "a clip of the missed stream",
            Self::Replay => "the replay of the missed stream",
            Self::Off => "saving it is off on the channel",
            Self::TooShort => "a streak of one stream cannot be saved",
            Self::Excluded => "the channel is excluded from channel points",
            Self::WaitingPlace => "no watching place is free yet",
            Self::NoPlace => "no watching place was free within the 24 hours",
            Self::NoRecording => "neither a clip nor the replay of the missed stream",
            Self::ReplayTooShort => "no clip, and the replay lasts less than 5 minutes",
            Self::SubscribersOnly => "no clip, and the replay is for subscribers only",
            Self::NoTime => "the 24 hours end before 5 minutes of the replay",
            Self::StillMissed => "Twitch still counts the stream as missed",
            Self::Unreachable => "Twitch could not be reached",
        }
    }
}

const STREAK_RISK_WINDOW: jiff::SignedDuration = jiff::SignedDuration::from_hours(6);

impl WatchStreak {
    pub fn at_risk(&self, now: Timestamp) -> bool {
        self.missed_streams > 0
            || self.expires_at.is_some_and(|expires| {
                expires > now && expires.duration_since(now) < STREAK_RISK_WINDOW
            })
    }
}
