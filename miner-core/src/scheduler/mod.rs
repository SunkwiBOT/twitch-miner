mod filters;
mod queue;
mod rank;
mod rescue;
mod spread;
mod streams;
mod takeover;

pub use filters::*;
pub use queue::*;
pub use rank::*;
pub use spread::spread_start_index;
pub use streams::*;
pub use takeover::*;

use miner_kit::rescue::{rescue, shift, Rescue};
use rescue::{hold, waiting_block, FarmQueue};

use std::collections::HashMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::SlotsMode;
use crate::domain::{Campaign, CampaignKind, Category, Channel};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "SlotPurposeType")]
pub enum SlotPurpose {
    Drop {
        campaign_id: String,
        drop_id: String,
    },
    Points {
        reason: PointsReason,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SlotPurposeKind {
    Drop,
    Points,
}

impl SlotPurpose {
    pub fn kind(&self) -> SlotPurposeKind {
        match self {
            Self::Drop { .. } => SlotPurposeKind::Drop,
            Self::Points { .. } => SlotPurposeKind::Points,
        }
    }

    pub fn same_watch(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Drop {
                    campaign_id: mine, ..
                },
                Self::Drop {
                    campaign_id: theirs,
                    ..
                },
            ) => mine == theirs,
            (Self::Points { reason: mine }, Self::Points { reason: theirs }) => mine == theirs,
            _ => false,
        }
    }

    pub fn keeps_stream(&self, next: &Self) -> bool {
        match (self, next) {
            (
                Self::Drop {
                    campaign_id: mine, ..
                },
                Self::Drop {
                    campaign_id: theirs,
                    ..
                },
            ) => mine == theirs,
            _ => true,
        }
    }
}

// ! What a watched stream sends Twitch. Twitch credits two watch sessions
// per account, carried by the minute beacon; a Drop's minutes also come from
// the video alone (measured). Splitting the two lets the account
// earn points on its two best channels while a third stream carries the
// Drop: the Drop channel then gets the video only, never the beacon, or
// Twitch drops one points channel and halves the Drop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum WatchSignals {
    #[default]
    Full,
    BeaconOnly,
    VideoOnly,
}

impl WatchSignals {
    pub fn beacon(self) -> bool {
        self != Self::VideoOnly
    }

    pub fn video(self) -> bool {
        self != Self::BeaconOnly
    }
}

// ! The watch sessions Twitch credits at once per account, one per beacon.
pub const SPADE_SESSIONS: usize = crate::config::MAX_WATCHED_CHANNELS as usize;

// ! Why an account went back to its two streams for this broadcast: Twitch
// stopped crediting one of the points channels, or slowed the Drop down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum BesideFallback {
    PointsFlat,
    DropSlow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub channel: Channel,
    pub purpose: SlotPurpose,
    pub signals: WatchSignals,
}

// ! What currently keeps a campaign from being tried right now: its own
// set-aside retry, or (once this account's Drops are held) everything but
// the single probe campaign.
pub struct Holds<'a> {
    pub aside: &'a HashMap<String, Timestamp>,
    pub drops_held: bool,
}

// ! What the slots watch when the plan is made: the Drop being mined, and the login the single
// channel slot watches for points, only read to give its pending streak bonus a window before a
// Drop reclaims the slot (`SlotsMode::SingleChannel`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Watching<'a> {
    pub drop: Option<CurrentDrop<'a>>,
    pub points: Option<&'a str>,
}

// ! `SlotsMode::SingleChannel` hysteresis: a Drop this close to done finishes
// before the slot changes side, and (the other way) a points channel with a
// pending streak bonus keeps it for that long before a Drop takes it back.
const SINGLE_HYSTERESIS_FINISH_MINUTES: u32 = 5;

pub fn plan(
    input: &FarmInput<'_>,
    campaigns: &[Campaign],
    holds: &Holds,
    live_by_campaign: &HashMap<String, Vec<Channel>>,
    streamers: &[StreamerState<'_>],
    watching: Watching<'_>,
    now: Timestamp,
) -> Plan {
    let Watching {
        drop: current,
        points: watched_points,
    } = watching;
    let settings = input.settings;
    let own_channel = input.own_channel;
    let is_own = |channel: &Channel| own_channel == Some(channel.id.as_str());
    let aside = holds.aside;
    let slots = settings.slots();
    let mut plan = Plan {
        capacity: slots as u32,
        ..Plan::default()
    };
    let mut used: Vec<String> = Vec::new();

    let (mut ranked, left_out) = rank_standings(input, campaigns, now);
    // ! The single probe campaign kept while Drops are held (`DropsHold`):
    // every other classic campaign is forced out of the queue instead of
    // being tried in turn.
    let probe_id: Option<&str> = holds
        .drops_held
        .then(|| {
            ranked
                .iter()
                .find(|(c, _, _)| c.kind == CampaignKind::Drops)
                .map(|(c, _, _)| c.id.as_str())
        })
        .flatten();

    // ! `SingleChannel` with channel points first: whether a live, unpaused points channel is
    // actually there to take the one slot right now, decided once before the campaign block runs
    // so campaigns below are blocked by it instead of silently racing it for the same slot.
    let points_first = settings.slots_mode == SlotsMode::SingleChannel
        && settings.farms_points()
        && settings.single_priority_first() == SlotPurposeKind::Points;
    // ! The channel the points side would take the single slot with, not the one it watches now:
    // once a Drop holds the slot nothing is watched for points, and comparing against that would
    // hand the slot back and forth on every plan.
    let points_channel = points_first
        .then(|| {
            rank_streamers(input, campaigns, streamers, now)
                .into_iter()
                // ! DropsAlerts and followed channels are fillers only, tried once nothing on the
                // account's own list is farmable: they never take the single channel from Drops.
                .filter(|(channel, reason)| {
                    !matches!(reason, PointsReason::Followed | PointsReason::Support)
                        && !is_own(channel)
                })
                .find(|(channel, _)| {
                    points_pause(settings, campaigns, channel, input.offers, now).is_none()
                })
                .map(|(channel, _)| channel.login.as_str())
        })
        .flatten();
    // ! `SingleChannel` the other way: no Drop is mining yet, and the channel the single slot
    // currently watches for points has a streak bonus pending that this account farms: it keeps
    // the slot for that bonus's window before a Drop reclaims it, whichever side
    // `single_priority` favors.
    let streak_bonus_remaining_minutes = (settings.slots_mode == SlotsMode::SingleChannel
        && settings.farms_points()
        && settings.channel_points.streak_priority
        && current.is_none())
    .then(|| {
        watched_points.and_then(|login| {
            streamers
                .iter()
                .find(|s| {
                    s.settings.login == login
                        && s.settings.watch_streak
                        && s.tier != WatchTier::PointsOff
                })
                .and_then(|s| s.streak_bonus)
                .and_then(|bonus| bonus.remaining_minutes())
        })
    })
    .flatten();
    let points_hysteresis = streak_bonus_remaining_minutes.is_some();
    let single_channel_takeover = points_channel.is_some() || points_hysteresis;
    // ! Never against the Drop's own channel when it is the one the points side would watch:
    // nothing is lost switching its purpose there, the stream keeps playing and still earns points.
    let points_take = |login: &str| {
        points_channel.is_some_and(|points| points != login)
            || (points_hysteresis && watched_points != Some(login))
    };

    plan.left_out = left_out;

    let subscribed: Vec<&str> = streamers
        .iter()
        .filter(|s| s.points.subscribed)
        .map(|s| s.settings.login.as_str())
        .collect();

    let watching = |campaign: &Campaign| {
        current
            .filter(|current| current.campaign_id == campaign.id)
            .map(|current| current.channel_id)
    };
    let minable = |campaign: &Campaign| {
        let live = live_by_campaign
            .get(&campaign.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        !aside.contains_key(&campaign.id)
            && campaign
                .next_drop(
                    now,
                    &campaign_ignored(input, campaign, now),
                    &input.priority,
                )
                .is_some()
            && pick_channel(input, campaign, live, None, &subscribed, now).is_some()
    };

    let natural: Vec<(&Campaign, Standing)> = ranked.iter().map(|(c, _, s)| (*c, *s)).collect();

    // ! The campaign being mined goes ahead of the ones of equal standing: an automatic order
    // changing, or another campaign of its category, never interrupts it, not even while it is
    // farmed ahead of its turn.
    if let Some(current) = current {
        let viable = ranked
            .iter()
            .position(|(c, _, _)| c.id == current.campaign_id)
            .filter(|&index| {
                let campaign = ranked[index].0;
                let live = live_by_campaign
                    .get(&campaign.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);

                !aside.contains_key(current.campaign_id)
                    && pick_channel(input, campaign, live, watching(campaign), &subscribed, now)
                        .is_some()
            });

        if let Some(index) = viable {
            let standing = ranked[index].2;
            let to = ranked[..index]
                .iter()
                .rposition(|(c, _, above)| *above < standing && minable(c))
                .map_or(0, |above| above + 1);
            let item = ranked.remove(index);

            ranked.insert(to, item);
            shift(
                plan.left_out.iter_mut().map(|left| &mut left.position),
                Rescue { from: index, to },
            );
        }
    }

    let rescued = if settings.farm.rescue_ending {
        let order: Vec<&Campaign> = natural.iter().map(|(campaign, _)| *campaign).collect();
        let queue = FarmQueue {
            input,
            farmed: current.map(|current| current.campaign_id),
            ready: |campaign: &Campaign| {
                minable(campaign)
                    && (campaign.kind != CampaignKind::Drops
                        || probe_id.is_none_or(|id| id == campaign.id))
            },
            now,
        };

        rescue(
            &queue,
            &mut ranked,
            &order,
            |(campaign, _, _)| *campaign,
            |step| {
                shift(
                    plan.left_out.iter_mut().map(|left| &mut left.position),
                    step,
                );
            },
        )
    } else {
        Vec::new()
    };

    let mut mining = false;
    let mut held: u32 = 0;

    for (campaign, reason, _) in ranked {
        let live = live_by_campaign
            .get(&campaign.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let ignored = &campaign_ignored(input, campaign, now);
        let for_sides = farmed_for(
            settings,
            campaign,
            CampaignSides::of(campaign, now, &input.ignored),
        );
        let mut item = QueueItem {
            campaign_id: campaign.id.clone(),
            name: campaign.name.clone(),
            category: campaign.category.clone(),
            reason,
            farmed_for: for_sides,
            drops_unlinked: for_sides == Some(FarmedFor::Badges)
                && drops_unlinked(settings, campaign),
            rescued: rescued.contains(&campaign.id),
            followed_channel: false,
            live_channels: live.iter().filter(|c| c.live).count(),
            remaining_minutes: campaign.remaining_minutes(now, ignored),
            ends_at: campaign.ends_at,
            linked: campaign.linked,
            blocked: None,
            set_aside_until: None,
            set_aside_stall_minutes: None,
            expected_start: None,
            single_channel_finish_in: None,
            streak_bonus_finish_in: None,
        };

        if campaign.kind == CampaignKind::Drops && probe_id.is_some_and(|id| id != campaign.id) {
            item.blocked = Some(QueueBlock::DropsHeld);
            plan.queue.push(item);

            continue;
        }

        if let Some(retry_at) = aside.get(&campaign.id).copied() {
            item.blocked = Some(QueueBlock::SetAside);
            item.set_aside_until = Some(retry_at);
            plan.queue.push(item);

            continue;
        }

        if let Some(own) = live
            .iter()
            .find(|channel| channel.live && is_own(channel) && streams_for(campaign, channel))
        {
            plan.own_channel_skipped = Some(own.login.clone());
        }

        let chosen = pick_channel(input, campaign, live, watching(campaign), &subscribed, now);

        // ! This Drop is already mining and this close to done: single-channel hysteresis
        // finishes it before the slot changes side, whichever side would otherwise take it.
        let finishing = watching(campaign).is_some_and(|_| {
            campaign
                .next_drop(now, ignored, &input.priority)
                .is_some_and(|drop| drop.remaining_minutes() <= SINGLE_HYSTERESIS_FINISH_MINUTES)
        });

        match (
            mining,
            chosen,
            campaign.next_drop(now, ignored, &input.priority),
        ) {
            (false, Some(channel), Some(_))
                if !finishing && points_take(channel.login.as_str()) =>
            {
                // ! The single slot's channel-points side already has something live and
                // unpaused, or still holds a pending streak bonus: it takes the slot this
                // time, same as `OneCampaignAtATime` below for a later campaign once one is
                // mining, but for the whole single slot instead of a campaign.
                mining = true;
                held = hold(input, campaign, ignored, now);
                item.blocked = Some(QueueBlock::SinglePointsPriority);
                item.streak_bonus_finish_in = streak_bonus_remaining_minutes;
            }
            (false, Some(channel), Some(drop)) => {
                mining = true;
                held = hold(input, campaign, ignored, now);
                used.push(channel.id.clone());
                item.followed_channel = taken_as_followed(input, campaign, &subscribed, channel);

                if single_channel_takeover && finishing {
                    item.single_channel_finish_in = Some(drop.remaining_minutes());
                }

                if let Some(watched) = watching(campaign).filter(|id| *id != channel.id) {
                    plan.switch = Some(channel_switch(
                        input,
                        campaign,
                        live,
                        watched,
                        channel,
                        &subscribed,
                    ));
                }

                plan.slots.push(Slot {
                    channel: channel.clone(),
                    purpose: SlotPurpose::Drop {
                        campaign_id: campaign.id.clone(),
                        drop_id: drop.id.clone(),
                    },
                    signals: WatchSignals::Full,
                });
            }
            (true, Some(_), _) => {
                let start = input
                    .pauses
                    .after(now, jiff::SignedDuration::from_mins(i64::from(held)));
                let in_time = campaign.rewards_from(start, ignored, &input.pauses) > 0;

                item.blocked = Some(waiting_block(
                    &rescued,
                    &natural,
                    &plan.slots,
                    campaign,
                    in_time,
                ));
                item.expected_start = Some(start);
                held = held.saturating_add(hold(input, campaign, ignored, now));
            }
            (_, None, _) if input.offer_block(&campaign.id).is_some() => {
                item.blocked = input.offer_block(&campaign.id);
            }
            (true, None, _) => item.blocked = Some(QueueBlock::OneCampaignAtATime),
            (false, _, _) => item.blocked = Some(QueueBlock::NoLiveChannel),
        }

        plan.queue.push(item);
    }

    let mined = plan.slots.iter().find_map(|slot| match &slot.purpose {
        SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id.as_str()),
        SlotPurpose::Points { .. } => None,
    });

    // ! Only a campaign of a higher standing is told: those of equal standing wait their turn by design.
    if let Some(mined) = mined.and_then(|id| natural.iter().find(|(c, _)| c.id == id)) {
        plan.passed_over = natural
            .iter()
            .filter(|(c, standing)| standing < &mined.1 && live_by_campaign.contains_key(&c.id))
            .map(|(c, _)| PassedOver {
                campaign_id: c.id.clone(),
                block: if c.kind == CampaignKind::Drops && probe_id.is_some_and(|id| id != c.id) {
                    QueueBlock::DropsHeld
                } else if aside.contains_key(&c.id) {
                    QueueBlock::SetAside
                } else if minable(c) {
                    plan.queue
                        .iter()
                        .find(|item| item.campaign_id == c.id)
                        .and_then(|item| item.blocked)
                        .unwrap_or(QueueBlock::OneCampaignAtATime)
                } else {
                    input
                        .offer_block(&c.id)
                        .unwrap_or(QueueBlock::NoLiveChannel)
                },
            })
            .collect();
    }

    if settings.farms_points() {
        let drop_slot = plan.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => {
                Some((campaign_id.clone(), slot.channel.id.clone()))
            }
            SlotPurpose::Points { .. } => None,
        });
        // ! Only a classic Drop was measured on the video alone: a quest
        // keeps both signals on its channel.
        let beside = settings.beside_drop()
            && slots >= SPADE_SESSIONS
            && drop_slot.as_ref().is_some_and(|(campaign_id, _)| {
                campaigns
                    .iter()
                    .any(|c| &c.id == campaign_id && c.kind == CampaignKind::Drops)
            });
        let mut points_channels = 0;
        let mut drop_counted = false;

        if let Some(own) = streamers
            .iter()
            .filter(|s| s.settings.enabled)
            .filter_map(|s| s.channel)
            .find(|channel| channel.live && is_own(channel))
        {
            plan.own_channel_skipped = Some(own.login.clone());
        }

        plan.points_paused
            .extend(
                streamers
                    .iter()
                    .filter(|s| s.settings.enabled)
                    .filter_map(|s| {
                        let channel = s.channel.filter(|channel| {
                            channel.live && !is_own(channel) && !used.contains(&channel.id)
                        })?;
                        let pause = match tier_on_air(settings, s, channel) {
                            WatchTier::PointsOff => PointsPause::PointsOff,
                            WatchTier::StreakSettled => PointsPause::StreakOnly,
                            _ => return None,
                        };

                        Some(PausedStreamer {
                            login: channel.login.clone(),
                            campaign_id: None,
                            pause,
                            excluded_by: None,
                            matched: None,
                        })
                    }),
            );

        for (channel, reason) in rank_streamers(input, campaigns, streamers, now) {
            let full = if beside {
                points_channels >= SPADE_SESSIONS
            } else {
                plan.slots.len() >= slots
            };

            if is_own(channel) {
                continue;
            }

            if full {
                break;
            }

            if used.contains(&channel.id) {
                // ! The Drop's own channel is one of the best points
                // channels: it keeps both signals and counts as one of them.
                if drop_slot.as_ref().is_some_and(|(_, id)| *id == channel.id) {
                    points_channels += 1;
                    drop_counted = true;
                }

                continue;
            }

            if let Some(paused) = points_pause(settings, campaigns, channel, input.offers, now) {
                plan.points_paused.push(paused);

                continue;
            }

            used.push(channel.id.clone());
            points_channels += 1;
            plan.slots.push(Slot {
                channel: channel.clone(),
                purpose: SlotPurpose::Points { reason },
                signals: WatchSignals::Full,
            });
        }

        // ! Next to a Drop, two points channels make three watched streams,
        // two when the Drop's own channel counts as one of them.
        if beside {
            plan.capacity = (SPADE_SESSIONS + usize::from(!drop_counted)) as u32;
        }

        let points_slots = plan
            .slots
            .iter()
            .filter(|slot| slot.purpose.kind() == SlotPurposeKind::Points)
            .count();
        // ! With fewer points channels than Twitch credits, the Drop's channel
        // keeps its beacon and earns points itself, as without the split.
        let split = beside && points_slots == SPADE_SESSIONS;

        // ! Twitch hands the account's single Drops session to whichever
        // watched stream fetches video for an eligible campaign: while a Drop
        // is mined, only its own channel fetches video.
        if drop_slot.is_some() {
            for slot in &mut plan.slots {
                slot.signals = match slot.purpose {
                    SlotPurpose::Drop { .. } if split => WatchSignals::VideoOnly,
                    SlotPurpose::Drop { .. } => WatchSignals::Full,
                    SlotPurpose::Points { .. } => WatchSignals::BeaconOnly,
                };
            }
        }
    }

    plan
}
