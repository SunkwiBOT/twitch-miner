use super::*;

use std::cmp::Reverse;

use miner_kit::balances::{KeptBalances, LiveBalance};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{
    AccountSettings, ExclusionList, ExclusionSide, PointsRule, StreamerSettings, SUPPORT_LOGIN,
};
use crate::domain::{Campaign, CampaignKind, Channel, PointsState};

// ! Declared in rank order: the derived `Ord` ranks the reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PointsReason {
    StreakAtRisk,
    StreakBonus,
    // ! A goal under way there: a community goal, or the user's own.
    Goal,
    Subscribed,
    Balance,
    ListOrder,
    // ! A listed streamer one of whose reached milestones lowers it.
    MilestoneReached,
    // ! A followed channel, only for a slot no listed streamer takes.
    Followed,
    // ! DropsAlerts at the end of the list: after everything else.
    Support,
    // ! Nothing else to watch, while a badge Twitch gives for watching any stream asks today's
    // minutes: never ranked, the account's own fallback.
    DailyWatch,
}

impl PointsReason {
    pub fn describe(self) -> &'static str {
        match self {
            Self::StreakAtRisk => "streak at risk",
            Self::StreakBonus => "streak bonus",
            Self::Goal => "goal under way",
            Self::Subscribed => "subscribed",
            Self::Balance => "channel points balance",
            Self::ListOrder => "list order",
            Self::MilestoneReached => "milestone reached",
            Self::Followed => "followed channel",
            Self::Support => "supporting DropsAlerts",
            Self::DailyWatch => "daily badge",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PointsPause {
    // ! An exclusion's channel points side covers the stream: its category, a
    // whole word of its live title, or a campaign it streams that is ignored there.
    Excluded,
    // ! The account's own channel: Twitch credits neither points nor Drops on it.
    OwnChannel,
    // ! The channel turned its channel points off: watching it earns nothing.
    PointsOff,
    // ! Watched for its watch streak only, whose bonus is settled on this stream.
    StreakOnly,
}

impl PointsPause {
    pub fn describe(self) -> &'static str {
        match self {
            Self::Excluded => "an exclusion covers it on the channel points side",
            Self::OwnChannel => "it is the account's own channel",
            Self::PointsOff => "the channel turned its channel points off",
            Self::StreakOnly => "it is watched for its watch streak only, settled on this stream",
        }
    }
}

// ! A live points channel left unwatched for this plan only: it keeps its
// place in the list and comes back once its stream changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PausedStreamer {
    pub login: String,
    // ! The campaign the stream carries, when one is the cause.
    pub campaign_id: Option<String>,
    pub pause: PointsPause,
    // ! The exclusion behind an `EXCLUDED` pause.
    pub excluded_by: Option<ExcludedBy>,
    // ! The excluded category's name or word the stream matched.
    pub matched: Option<String>,
}

// ! Twitch pays the watch streak bonus a few minutes into the watch of a new
// broadcast.
pub const STREAK_BONUS_MINUTES: u32 = 10;

// ! For the watch streak, Twitch takes a stream cut for less than this as the same stream, though
// its broadcast is another.
const STREAM_CUT_MAX: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);

// ! Twitch counts each day of a stream that never ends as a stream of its own for the streak.
const STREAK_PERIOD: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreakBonus {
    pub broadcast_id: String,
    pub started_at: Option<Timestamp>,
    pub seen_live_at: Option<Timestamp>,
    pub watched_since: Option<Timestamp>,
    // ! The minutes Twitch took there since: a watch cut short goes on where it stopped.
    pub minutes: u32,
    pub paid_at: Option<Timestamp>,
    pub given_up: bool,
}

impl StreakBonus {
    pub fn new(broadcast_id: impl Into<String>) -> Self {
        Self {
            broadcast_id: broadcast_id.into(),
            started_at: None,
            seen_live_at: None,
            watched_since: None,
            minutes: 0,
            paid_at: None,
            given_up: false,
        }
    }

    pub fn on_air(&mut self, broadcast_id: &str, now: Timestamp) {
        if self.broadcast_id != broadcast_id {
            let next = Self::new(broadcast_id);
            let cut = self
                .seen_live_at
                .is_some_and(|at| now.duration_since(at) < STREAM_CUT_MAX);

            *self = if cut {
                Self {
                    started_at: self.started_at,
                    paid_at: self.paid_at,
                    ..next
                }
            } else {
                next
            };
        }

        self.seen_live_at = Some(now);
    }

    // ! `at` is when Twitch last extended the streak: since this stream began, it was for it.
    pub fn streak_extended(&mut self, at: Timestamp, now: Timestamp) {
        if self.started_at.is_some_and(|started| at >= started)
            && now.duration_since(at) < STREAK_PERIOD
        {
            self.paid_at = self.paid_at.max(Some(at));
        }
    }

    pub fn renew(&mut self, now: Timestamp) {
        let over = self
            .paid_at
            .or(self.watched_since)
            .is_some_and(|at| now.duration_since(at) >= STREAK_PERIOD);

        if over {
            self.watched_since = None;
            self.minutes = 0;
            self.paid_at = None;
            self.given_up = false;
        }
    }

    pub fn minute_counted(&mut self, now: Timestamp) {
        self.watched_since.get_or_insert(now);
        self.minutes = self.minutes.saturating_add(1);
    }

    pub fn window_passed(&self) -> bool {
        self.minutes >= STREAK_BONUS_MINUTES
    }

    pub fn pending(&self) -> bool {
        self.paid_at.is_none() && !self.window_passed()
    }

    // ! `None` once the bonus is paid or its window passed: nothing pending left to show a wait for.
    pub fn remaining_minutes(&self) -> Option<u32> {
        (self.pending() && self.watched_since.is_some())
            .then(|| STREAK_BONUS_MINUTES - self.minutes)
    }
}

// ! Where a channel stands in the points order: every listed streamer comes
// before a followed one, whatever its reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchTier {
    Listed,
    // ! A reached goal set to `LAST`: the « Goal reached » rule ranks it.
    Lowered,
    // ! A reached goal set to `ALONE`: watched only while no other
    // channel of the list is live.
    Alone,
    // ! A reached milestone set to `STOP`: not watched for its points.
    Stopped,
    // ! Its channel points are read as turned off: not watched for them.
    PointsOff,
    // ! « Only for the watch streak »: its bonus is settled on this stream.
    StreakSettled,
    Followed,
    Support,
}

#[derive(Debug, Clone)]
pub struct StreamerState<'a> {
    pub settings: &'a StreamerSettings,
    pub tier: WatchTier,
    pub channel: Option<&'a Channel>,
    pub points: &'a PointsState,
    pub streak_bonus: Option<&'a StreakBonus>,
    pub goal_pending: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct CurrentDrop<'a> {
    pub campaign_id: &'a str,
    pub channel_id: &'a str,
}

// ! Shared with the account's stall tracking (`slots.rs`): a channel only
// credits a campaign if Twitch marked it drops-enabled, or the campaign
// names its channels directly.
pub fn credits_drops(channel: &Channel, campaign: &Campaign) -> bool {
    channel.drops_enabled || !campaign.allowed_channels.is_empty()
}

// ! Twitch credits drop minutes on a stream of the campaign's categories, or
// on a channel of its allow list whose own offer lists the campaign (marked
// drops-enabled by the account), and a channel's own event whatever it streams.
pub(super) fn streams_for(campaign: &Campaign, channel: &Channel) -> bool {
    campaign.accepts_channel(&channel.id)
        && (campaign.of_creator()
            || channel.category.as_ref().is_some_and(|g| campaign.plays(g))
            || (!campaign.allowed_channels.is_empty() && channel.drops_enabled))
}

// ! Twitch's view, not the queue's: a Drops campaign or a quest set aside,
// excluded or held by the miner still takes the session while one of its
// drops is open.
fn takes_drops_session(
    campaign: &Campaign,
    channel: &Channel,
    offers: Option<&QuestOffers>,
    now: Timestamp,
) -> bool {
    campaign.active_at(now)
        && offers.is_none_or(|offers| offers.counts(campaign, channel))
        && streams_for(campaign, channel)
        && campaign
            .drops
            .iter()
            .any(|d| d.required_minutes > 0 && d.active_at(now) && !d.earned_for_now(now))
}

// ! Whether the channel points side keeps this channel's points unwatched for
// an exclusion: its category, a whole word of its live title, or a campaign
// it streams that is ignored there. Shared with predictions
// (`bets::place_due_bets`): a bet never goes where this side would not watch
// either.
pub fn channel_points_excluded<'a>(
    settings: &AccountSettings,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    channel: &Channel,
    offers: &QuestOffers,
    now: Timestamp,
) -> bool {
    stream_excluded(settings, channel).is_some()
        || campaigns.into_iter().any(|campaign| {
            takes_drops_session(campaign, channel, Some(offers), now)
                && ignored_on(settings, campaign, ExclusionSide::ChannelPoints)
        })
}

// ! Why a live points channel stays unwatched: an exclusion's channel points
// side covers its stream (its category, a whole word of its title, or a
// campaign it streams ignored there). Listed, followed or DropsAlerts alike.
pub(crate) fn points_pause(
    settings: &AccountSettings,
    campaigns: &[Campaign],
    channel: &Channel,
    offers: Option<&QuestOffers>,
    now: Timestamp,
) -> Option<PausedStreamer> {
    let paused = |campaign_id: Option<&str>, pause, by: Option<(ExclusionList, Option<&str>)>| {
        PausedStreamer {
            login: channel.login.clone(),
            campaign_id: campaign_id.map(str::to_owned),
            pause,
            excluded_by: by.map(|(list, _)| ExcludedBy {
                list,
                side: ExclusionSide::ChannelPoints,
            }),
            matched: by.and_then(|(_, matched)| matched.map(str::to_owned)),
        }
    };

    if let Some((list, matched)) = stream_excluded(settings, channel) {
        return Some(paused(
            None,
            PointsPause::Excluded,
            Some((list, Some(matched))),
        ));
    }

    // ! Every campaign this channel streams right now, the mined one
    // included: an exclusion covers it whether or not it is being farmed.
    let streaming = || {
        campaigns
            .iter()
            .filter(move |campaign| takes_drops_session(campaign, channel, offers, now))
    };

    streaming()
        .find(|campaign| ignored_on(settings, campaign, ExclusionSide::ChannelPoints))
        .map(|campaign| {
            paused(
                Some(&campaign.id),
                PointsPause::Excluded,
                Some((ExclusionList::Ignored, None)),
            )
        })
}

// ! Why the mined campaign's watch moves to another of its streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChannelSwitch {
    // ! The watched stream is no longer among the campaign's live channels.
    Gone,
    // ! A channel the account is subscribed to, for a reward behind subscriptions.
    Subscribed,
    // ! A channel of the streamer list, or one higher in it, with "My streamers first" on.
    Listed,
    // ! A channel the account follows, with « prefer a channel the account follows » on.
    Followed,
    Support,
    // ! Twitch marks the other stream drops-enabled, not the watched one.
    DropsEnabled,
}

struct ChannelFit<'a> {
    input: &'a FarmInput<'a>,
    campaign: &'a Campaign,
    subscribed: &'a [&'a str],
    behind_subs: bool,
    support: bool,
}

impl<'a> ChannelFit<'a> {
    fn new(input: &'a FarmInput<'a>, campaign: &'a Campaign, subscribed: &'a [&'a str]) -> Self {
        // ! A reward behind subscriptions is watched on a channel the account is
        // subscribed to, as far as the channel points already read tell.
        let behind_subs = campaign
            .drops
            .iter()
            .any(|d| d.required_subs > 0 && d.subs_counted() && !d.complete());

        Self {
            input,
            campaign,
            subscribed,
            behind_subs,
            support: input.settings.channel_points.support_enabled(),
        }
    }

    fn eligible(&self, channel: &Channel) -> bool {
        channel.live
            && self.input.own_channel != Some(channel.id.as_str())
            && streams_for(self.campaign, channel)
    }

    fn rank(&self, channel: &Channel) -> ChannelRank {
        let settings = self.input.settings;
        let marked = (self.campaign.kind == CampaignKind::Quest && self.campaign.sitewide)
            || credits_drops(channel, self.campaign);

        ChannelRank {
            subscriber: self.behind_subs && self.subscribed.contains(&channel.login.as_str()),
            listed: settings
                .channel_points
                .streamers
                .iter()
                .position(|s| s.enabled && s.login == channel.login)
                .filter(|_| settings.drops.streamers_first && marked)
                .map(Reverse),
            followed: settings.drops.followed_first
                && marked
                && channel.login != SUPPORT_LOGIN
                && self.input.followed.contains(channel.login.as_str()),
            support: self.support && marked && channel.login == SUPPORT_LOGIN,
            marked,
        }
    }
}

// ! What ranks a stream above another for a campaign, the strongest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ChannelRank {
    subscriber: bool,
    // ! Its place in the streamer list, the highest first: any enabled channel of it, the last one too.
    listed: Option<Reverse<usize>>,
    followed: bool,
    support: bool,
    marked: bool,
}

// ! Whether the campaign's channel was taken for being one the account follows.
pub(super) fn taken_as_followed(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    subscribed: &[&str],
    channel: &Channel,
) -> bool {
    let rank = ChannelFit::new(input, campaign, subscribed).rank(channel);

    rank.followed && !rank.subscriber && rank.listed.is_none()
}

// ! What a change of stream may cost: the minute under way, and the first one of the next stream.
const SWITCH_COST: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

// ! A reward that would no longer fit after a change of stream the campaign can do without.
fn missed_by_switching(input: &FarmInput<'_>, campaign: &Campaign, now: Timestamp) -> bool {
    let ignored = campaign_ignored(input, campaign, now);
    let rewards = |at| campaign.rewards_from(at, &ignored, &input.pauses);

    rewards(now + SWITCH_COST) < rewards(now)
}

// ! The watched stream stays while it is eligible and ranks as high as the
// best one: a stream of the same rank never takes its place. A higher one takes its
// place at once, but one higher in the streamer list: never at the cost of a reward.
pub(super) fn pick_channel<'a>(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    live: &'a [Channel],
    watching: Option<&str>,
    subscribed: &[&str],
    now: Timestamp,
) -> Option<&'a Channel> {
    let fit = ChannelFit::new(input, campaign, subscribed);
    let eligible: Vec<&Channel> = live.iter().filter(|c| fit.eligible(c)).collect();
    let best_rank = eligible.iter().map(|c| fit.rank(c)).max()?;
    let tied: Vec<&Channel> = eligible
        .iter()
        .copied()
        .filter(|c| fit.rank(c) == best_rank)
        .collect();
    let best = *tied.get(super::spread::spread_start_index(
        input.spread_rank,
        tied.len(),
    ))?;

    watching
        .and_then(|id| eligible.iter().copied().find(|c| c.id == id))
        .filter(|current| {
            let rank = fit.rank(current);
            let higher_in_list = rank.marked
                && rank.subscriber == best_rank.subscriber
                && rank.listed < best_rank.listed;

            rank == best_rank || (higher_in_list && missed_by_switching(input, campaign, now))
        })
        .or(Some(best))
}

pub(super) fn channel_switch(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    live: &[Channel],
    watched: &str,
    next: &Channel,
    subscribed: &[&str],
) -> ChannelSwitch {
    let fit = ChannelFit::new(input, campaign, subscribed);
    let Some(current) = live.iter().find(|c| c.id == watched && fit.eligible(c)) else {
        return ChannelSwitch::Gone;
    };
    let (now, then) = (fit.rank(current), fit.rank(next));

    if then.subscriber && !now.subscriber {
        ChannelSwitch::Subscribed
    } else if then.listed > now.listed {
        ChannelSwitch::Listed
    } else if then.followed && !now.followed {
        ChannelSwitch::Followed
    } else if then.support && !now.support {
        ChannelSwitch::Support
    } else {
        ChannelSwitch::DropsEnabled
    }
}

// ! The bonus of the stream on air, while it can still be paid.
fn pending_bonus<'a>(streamer: &StreamerState<'a>, channel: &Channel) -> Option<&'a StreakBonus> {
    streamer.streak_bonus.filter(|bonus| {
        channel.broadcast_id.as_deref() == Some(bonus.broadcast_id.as_str()) && bonus.pending()
    })
}

// ! The tier of a live channel, its watch streak counted: while its bonus can still be paid, a
// reached goal waits (never one of its streak's own, which leaves no bonus here); once it no longer
// can, a channel watched for its streak only is left.
pub(super) fn tier_on_air(
    settings: &AccountSettings,
    streamer: &StreamerState<'_>,
    channel: &Channel,
) -> WatchTier {
    let protected = streamer.settings.watch_streak;
    let pending = protected && pending_bonus(streamer, channel).is_some();

    match streamer.tier {
        WatchTier::Stopped | WatchTier::Alone | WatchTier::Lowered
            if pending && settings.channel_points.streak_priority =>
        {
            WatchTier::Listed
        }
        WatchTier::Listed | WatchTier::Lowered | WatchTier::Alone | WatchTier::Support
            if protected && streamer.settings.streak_only && !pending =>
        {
            WatchTier::StreakSettled
        }
        tier => tier,
    }
}

// ! The live channels of the list the rules rank, with their balances.
pub fn live_balances<'s>(
    settings: &'s AccountSettings,
    streamers: &'s [StreamerState<'_>],
) -> impl Iterator<Item = LiveBalance<'s>> + Clone {
    streamers.iter().filter_map(move |s| {
        let channel = s.channel.filter(|c| c.live && s.settings.enabled)?;

        matches!(
            tier_on_air(settings, s, channel),
            WatchTier::Listed | WatchTier::Lowered
        )
        .then(|| LiveBalance {
            login: &s.settings.login,
            broadcast_id: channel.broadcast_id.as_deref(),
            balance: (s.points.enabled && !s.points.balance_unknown).then_some(s.points.balance),
        })
    })
}

// ! A streak at risk first, then a bonus being watched for, then one that waits.
fn streak_rank(
    streamer: &StreamerState<'_>,
    bonus: Option<&StreakBonus>,
    now: Timestamp,
) -> (usize, Option<PointsReason>) {
    let at_risk = streamer
        .points
        .streak
        .as_ref()
        .is_some_and(|streak| streak.at_risk(now));

    match bonus {
        _ if at_risk => (0, Some(PointsReason::StreakAtRisk)),
        Some(bonus) => (
            1 + usize::from(bonus.watched_since.is_none()),
            Some(PointsReason::StreakBonus),
        ),
        None => (3, None),
    }
}

// ! Where a rule of the viewing order puts a channel of the list, lower first, and the reason it
// is watched for when the rule takes it. A channel its reached goal lowers is the
// `MilestoneReached` rule's alone: every other rule puts it last.
fn rule_rank(
    rule: PointsRule,
    settings: &AccountSettings,
    streamer: &StreamerState<'_>,
    tier: WatchTier,
    place: usize,
    balances: Option<&KeptBalances>,
    streak: (usize, Option<PointsReason>),
) -> (usize, Option<PointsReason>) {
    let points = &settings.channel_points;
    let lowered = tier == WatchTier::Lowered;

    match rule {
        PointsRule::Streak
            if !lowered && points.streak_priority && streamer.settings.watch_streak =>
        {
            streak
        }
        PointsRule::Goal if !lowered && points.goal_priority && streamer.goal_pending => {
            (0, Some(PointsReason::Goal))
        }
        PointsRule::Subscribed
            if !lowered && points.subscriber_priority && streamer.points.subscribed =>
        {
            (0, Some(PointsReason::Subscribed))
        }
        PointsRule::Balance if !lowered && points.balance_priority => balances
            .and_then(|kept| kept.rank(&streamer.settings.login, points.balance_order))
            .map_or((usize::MAX, None), |rank| {
                (rank, Some(PointsReason::Balance))
            }),
        PointsRule::ListOrder if !lowered => (place, Some(PointsReason::ListOrder)),
        PointsRule::MilestoneReached if lowered => (0, Some(PointsReason::MilestoneReached)),
        PointsRule::Streak => (3, None),
        PointsRule::Balance | PointsRule::ListOrder => (usize::MAX, None),
        PointsRule::Goal | PointsRule::Subscribed | PointsRule::MilestoneReached => (1, None),
    }
}

const RULES: usize = PointsRule::ALL.len();

// ! (the list's channels first, then each fallback; each rule's rank in the user's order; the list
// place).
type StreamerKey = (usize, [usize; RULES], usize);

// ! The live channels to watch for points, best first: the channels of the list compare rule by
// rule down `rule_order`, a rule deciding only between the channels every rule above it ties, and
// each is watched for the first rule that takes it. Followed channels, then DropsAlerts, come
// after every listed one.
pub fn rank_streamers<'a>(
    input: &FarmInput<'_>,
    campaigns: &[Campaign],
    streamers: &[StreamerState<'a>],
    now: Timestamp,
) -> Vec<(&'a Channel, PointsReason)> {
    let settings = input.settings;
    let order = &settings.channel_points.rule_order;
    let on_air: Vec<(usize, &StreamerState<'a>, &'a Channel, WatchTier)> = streamers
        .iter()
        .enumerate()
        .filter_map(|(index, s)| {
            let channel = s.channel.filter(|c| c.live && s.settings.enabled)?;

            Some((index, s, channel, tier_on_air(settings, s, channel)))
        })
        .collect();
    let alone = on_air
        .iter()
        .any(|(_, _, _, tier)| *tier == WatchTier::Alone);
    // ! One the account cannot watch leaves the place to a channel kept for when it is alone.
    let others_live = alone
        && on_air.iter().any(|(_, _, channel, tier)| {
            matches!(tier, WatchTier::Listed | WatchTier::Lowered)
                && input.own_channel != Some(channel.id.as_str())
                && points_pause(settings, campaigns, channel, input.offers, now).is_none()
        });
    let mut live: Vec<(StreamerKey, (&'a Channel, PointsReason))> = on_air
        .into_iter()
        .filter(|(_, _, _, tier)| match tier {
            WatchTier::Stopped | WatchTier::PointsOff | WatchTier::StreakSettled => false,
            WatchTier::Alone => !others_live,
            _ => true,
        })
        .map(|(index, s, channel, tier)| {
            let streak = streak_rank(s, pending_bonus(s, channel), now);

            let mut ranks = [0; RULES];
            let (group, reason) = match tier {
                WatchTier::Listed | WatchTier::Lowered => {
                    let mut reason = None;

                    for (rank, rule) in ranks.iter_mut().zip(order) {
                        let (at, takes) =
                            rule_rank(*rule, settings, s, tier, index, input.balances, streak);

                        *rank = at;
                        reason = reason.or(takes);
                    }

                    (0, reason.unwrap_or(PointsReason::ListOrder))
                }
                WatchTier::Alone
                | WatchTier::Stopped
                | WatchTier::PointsOff
                | WatchTier::StreakSettled => (1, PointsReason::MilestoneReached),
                WatchTier::Followed => (2, PointsReason::Followed),
                WatchTier::Support => (3, PointsReason::Support),
            };

            ((group, ranks, index), (channel, reason))
        })
        .collect();

    live.sort_unstable_by_key(|(key, _)| *key);

    live.into_iter().map(|(_, ranked)| ranked).collect()
}
