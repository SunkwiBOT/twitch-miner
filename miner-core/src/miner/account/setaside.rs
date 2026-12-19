use std::collections::{HashMap, HashSet};

use jiff::Timestamp;

use crate::domain::Campaign;

use super::{
    PROGRESS_STALL_MINUTES, SET_ASIDE_ENDING_SOON, SET_ASIDE_RETRY, SET_ASIDE_RETRY_ENDING_SOON,
};

pub(super) type SetAside = HashMap<String, CampaignWatch>;

// ! The retry wait doubles with every consecutive stall that still shows no
// progress, capped here; a real progress resets it back to `SET_ASIDE_RETRY`.
const SET_ASIDE_RETRY_CAP: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);
const SET_ASIDE_BACKOFF_MAX: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CampaignWatch {
    fingerprint: Option<(String, u32)>,
    minutes_without_progress: u32,
    watched_since_observed: u32,
    set_aside_until: Option<Timestamp>,
    pending_retry: bool,
    // ! How many consecutive stalls this campaign has gone through since its
    // last real progress: 0 waits `SET_ASIDE_RETRY`, doubling up to the cap.
    backoff_level: u32,
    // ! A notification was already sent for the stall streak in progress: a
    // later retry attempt still failing is set aside again, silently.
    notified: bool,
}

impl CampaignWatch {
    fn record_minute(&mut self) {
        self.watched_since_observed = self.watched_since_observed.saturating_add(1);
    }

    // ! A lift (natural expiry, fresh progress, or a finished sibling of the
    // same category) flags a pending retry: the next time this campaign
    // gets a Drop slot, that slot assignment clears the flag and announces
    // the retry, however many plans it waited behind another campaign first.
    fn lift(&mut self) {
        if self.set_aside_until.take().is_some() {
            self.pending_retry = true;
        }
    }

    // ! A change in the drop or its minutes is real progress: it clears a
    // pending or active set-aside and resets the stall count and backoff.
    fn observe(
        &mut self,
        drop_id: &str,
        current_minutes: u32,
        ends_at: Timestamp,
        now: Timestamp,
    ) -> Option<(Timestamp, bool)> {
        let fingerprint = Some((drop_id.to_owned(), current_minutes));
        let watched = std::mem::take(&mut self.watched_since_observed);

        if self.fingerprint != fingerprint {
            self.fingerprint = fingerprint;
            self.minutes_without_progress = 0;
            self.backoff_level = 0;
            self.notified = false;
            self.lift();

            return None;
        }

        if self.set_aside_until.is_some_and(|at| at > now) {
            return None;
        }

        self.lift();
        self.minutes_without_progress += watched;

        if self.minutes_without_progress < PROGRESS_STALL_MINUTES {
            return None;
        }

        let retry_at = retry_time(ends_at, now, self.backoff_level)?;
        let notify = !self.notified;

        self.set_aside_until = Some(retry_at);
        self.minutes_without_progress = 0;
        self.backoff_level = (self.backoff_level + 1).min(SET_ASIDE_BACKOFF_MAX);
        self.notified = true;

        Some((retry_at, notify))
    }
}

// ! Never past the campaign's end; a campaign already over has nothing left to retry.
pub(super) fn retry_time(
    ends_at: Timestamp,
    now: Timestamp,
    backoff_level: u32,
) -> Option<Timestamp> {
    let left = ends_at.duration_since(now);

    if left <= jiff::SignedDuration::ZERO {
        return None;
    }

    // ! A campaign in its last day starts its ladder lower, never without one: a campaign that is
    // never credited would otherwise take the slot back every hour until it ends.
    let base = if left <= SET_ASIDE_ENDING_SOON {
        SET_ASIDE_RETRY_ENDING_SOON
    } else {
        SET_ASIDE_RETRY
    };

    Some((now + set_aside_wait(base, backoff_level)).min(ends_at))
}

// ! Doubles the base wait with every consecutive stall, capped.
fn set_aside_wait(base: jiff::SignedDuration, backoff_level: u32) -> jiff::SignedDuration {
    let multiplier: i32 = 1 << backoff_level.min(SET_ASIDE_BACKOFF_MAX);

    (base * multiplier).min(SET_ASIDE_RETRY_CAP)
}

pub(super) fn record_minute(set_aside: &mut SetAside, campaign_id: &str) {
    set_aside
        .entry(campaign_id.to_owned())
        .or_default()
        .record_minute();
}

// ! Consumed once, by whichever plan first gives this campaign a Drop slot:
// a campaign still queued behind another one keeps the flag across every
// plan in between.
pub(super) fn take_pending_retry(set_aside: &mut SetAside, campaign_id: &str) -> bool {
    set_aside
        .get_mut(campaign_id)
        .is_some_and(|watch| std::mem::take(&mut watch.pending_retry))
}

// ! Every known campaign's own progress is watched here, not just the one
// currently mined: a repeated drop's period or a quest's window can move
// while this account briefly is not the one credited. `stale_quests` names
// quest campaigns whose quests were not freshly read this pass: their
// `watched_since_observed` accumulates instead of being judged on stale data.
pub(super) fn observe_all(
    set_aside: &mut SetAside,
    campaigns: &HashMap<String, Campaign>,
    excluded: &[String],
    priority: &[crate::domain::BenefitKind],
    stale_quests: &HashSet<String>,
    lifted_categories: &HashSet<String>,
    now: Timestamp,
) -> Vec<(String, String, Timestamp, bool)> {
    set_aside.retain(|id, _| campaigns.contains_key(id));

    // ! If Twitch credited a sibling campaign of the same category instead,
    // and that sibling just finished in this pass (a real transition, not
    // one still finished from before), there is nothing left for this one
    // to wait for: lift its set-aside now. Applied before the stall
    // evaluation below, so a set-aside just made in this very pass stays.
    for (campaign_id, watch) in set_aside.iter_mut() {
        if watch.set_aside_until.is_none() {
            continue;
        }

        let Some(campaign) = campaigns.get(campaign_id) else {
            continue;
        };

        if !lifted_categories.contains(&campaign.category.id) {
            continue;
        }

        watch.lift();
        watch.minutes_without_progress = 0;
    }

    let newly_set_aside: Vec<(String, String, Timestamp, bool)> =
        campaigns
            .values()
            .filter(|campaign| !stale_quests.contains(&campaign.id))
            .filter_map(|campaign| {
                let drop = campaign.next_drop(now, excluded, priority)?;
                let (retry_at, notify) = set_aside
                    .entry(campaign.id.clone())
                    .or_default()
                    .observe(&drop.id, drop.current_minutes, campaign.ends_at, now)?;

                Some((campaign.id.clone(), drop.id.clone(), retry_at, notify))
            })
            .collect();

    newly_set_aside
}

// ! Called from `apply_plan`, right before `active()` reads the live clock:
// a retry time already passed is lifted here, flagging a pending retry, so
// the very same plan that reclaims the slot also announces it. Without
// this, the slot could be reclaimed up to a tick (20 s) before the next
// inventory read (up to 5 min later) would otherwise call `lift()` through
// `observe()`, and the retry would surface late, on an unrelated plan.
pub(super) fn expire(set_aside: &mut SetAside, now: Timestamp) {
    for watch in set_aside.values_mut() {
        if watch.set_aside_until.is_some_and(|at| at <= now) {
            watch.lift();
        }
    }
}

// ! Filtered live by `now`: an expired entry stops blocking immediately,
// not at the next inventory read.
pub(super) fn active(set_aside: &SetAside, now: Timestamp) -> HashMap<String, Timestamp> {
    set_aside
        .iter()
        .filter_map(|(id, watch)| {
            watch
                .set_aside_until
                .filter(|at| *at > now)
                .map(|at| (id.clone(), at))
        })
        .collect()
}
