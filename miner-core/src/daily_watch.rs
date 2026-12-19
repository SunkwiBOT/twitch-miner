// ! A badge Twitch gives for watching any stream some minutes a day on several days, with no Drops
// campaign behind it (the Twitch Recap's Purple and Gold): the badge availability data names the
// minutes, the days and the badge to own first. Twitch shows no progress for it, so the miner
// counts the days it watched and keeps watching each day until Twitch gives the badge: the days
// the data names are shown, never a reason to stop (Twitch's own help can ask for more of them).

use std::collections::HashMap;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::badges::{GlobalBadge, OwnedBadges};
use crate::domain::{BadgeRef, Evolution};

// ! Beacons go out once a minute per watched channel: two within this gap are the same minute.
const SAME_MINUTE: SignedDuration = SignedDuration::from_secs(55);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "DailyWatchGoalType")]
pub struct DailyWatchGoal {
    pub badge: BadgeRef,
    // ! The badge to own first, never to wear: nothing is equipped for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub evolution: Option<Evolution>,
    pub required_minutes: u32,
    // ! At least that many: shown only, the watch goes on until the badge is owned.
    pub days: u32,
    pub days_done: u32,
    // ! Today's, UTC.
    pub current_minutes: u32,
    // ! Set once today's minutes are in: the next day it may count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_day_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ends_at: Option<Timestamp>,
    // ! The badge to own first is not earned by watching: Twitch's own page for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unlock_url: Option<String>,
}

impl DailyWatchGoal {
    pub fn key(&self) -> String {
        self.badge.key()
    }

    // ! Counted only once the badge to own first is, evolutions on, while today still asks minutes.
    pub fn watching(&self, evolutions: bool) -> bool {
        self.evolution
            .as_ref()
            .is_none_or(|evolution| evolutions && evolution.ready())
            && self.next_day_at.is_none()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayCount {
    pub counted: Vec<Date>,
    pub day: Option<Date>,
    pub minutes: u32,
    // ! The last day told as out of reach: told once, a restart included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missed: Option<Date>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyWatchProgress {
    pub badges: HashMap<String, DayCount>,
    #[serde(skip)]
    last_minute_at: Option<Timestamp>,
}

pub fn store_key(account_id: &str) -> String {
    format!("daily_watch/{account_id}")
}

fn day_of(now: Timestamp) -> Date {
    now.to_zoned(TimeZone::UTC).date()
}

fn next_day_at(day: Date) -> Option<Timestamp> {
    day.tomorrow()
        .ok()?
        .to_zoned(TimeZone::UTC)
        .ok()
        .map(|at| at.timestamp())
}

// ! A badge with no campaign of its own whose availability names a daily watch, open now and not
// owned. Its badge to own first is unknown when the list does not have it.
pub fn goals(
    badges: &[GlobalBadge],
    owned: &OwnedBadges,
    progress: &DailyWatchProgress,
    now: Timestamp,
) -> Vec<DailyWatchGoal> {
    let today = day_of(now);

    badges
        .iter()
        .filter(|badge| badge.requirement.is_none() && !owned.has_key(&badge.key()))
        .filter_map(|badge| {
            let availability = badge.availability.as_ref().filter(|a| a.open_at(now))?;
            let watch = availability.watch?;
            let from = availability
                .evolves_from
                .as_deref()
                .map(|key| badges.iter().find(|b| b.key() == key));
            let count = progress.badges.get(&badge.key());
            let days_done = count.map_or(0, |c| c.counted.len());
            let current_minutes = count
                .filter(|c| c.day == Some(today))
                .map_or(0, |c| c.minutes);
            let done_today = count.is_some_and(|c| c.counted.contains(&today));
            let unlock_url = from
                .flatten()
                .filter(|from| !owned.has_key(&from.key()) && !earned_by_watching(from))
                .and_then(|from| from.click_url.clone());

            Some(DailyWatchGoal {
                badge: badge.to_ref(),
                evolution: from.map(|from| Evolution {
                    from: from.map(GlobalBadge::to_ref),
                    owned: from.is_some_and(|from| owned.has_key(&from.key())),
                }),
                required_minutes: watch.minutes,
                days: watch.days,
                days_done: u32::try_from(days_done).unwrap_or(u32::MAX),
                current_minutes: if done_today {
                    watch.minutes
                } else {
                    current_minutes
                },
                next_day_at: done_today.then(|| next_day_at(today)).flatten(),
                ends_at: availability.ends_at,
                unlock_url,
            })
        })
        .collect()
}

fn earned_by_watching(badge: &GlobalBadge) -> bool {
    badge.requirement.is_some()
        || badge
            .availability
            .as_ref()
            .is_some_and(|a| a.watch.is_some())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayWatched {
    pub badge: BadgeRef,
    pub days_done: u32,
    pub days: u32,
}

impl DailyWatchProgress {
    // ! One minute watched on any stream: it counts for each goal being watched, once per minute
    // however many channels are watched. A day is counted once its minutes are in.
    pub fn note_minute(
        &mut self,
        goals: &[DailyWatchGoal],
        evolutions: bool,
        now: Timestamp,
    ) -> Vec<DayWatched> {
        if self
            .last_minute_at
            .is_some_and(|at| now.duration_since(at) < SAME_MINUTE)
        {
            return Vec::new();
        }

        self.last_minute_at = Some(now);

        let today = day_of(now);
        let mut watched = Vec::new();

        for goal in goals.iter().filter(|goal| goal.watching(evolutions)) {
            let count = self.badges.entry(goal.key()).or_default();

            if count.counted.contains(&today) {
                continue;
            }

            if count.day != Some(today) {
                count.day = Some(today);
                count.minutes = 0;
            }

            count.minutes += 1;

            if count.minutes >= goal.required_minutes {
                count.counted.push(today);
                watched.push(DayWatched {
                    badge: goal.badge.clone(),
                    days_done: u32::try_from(count.counted.len()).unwrap_or(u32::MAX),
                    days: goal.days,
                });
            }
        }

        watched
    }

    // ! Each goal whose minutes still asked today no longer fit before the next UTC day, once a
    // day: the day is marked here, to be stored.
    pub fn missed_today(
        &mut self,
        goals: &[DailyWatchGoal],
        evolutions: bool,
        now: Timestamp,
    ) -> Vec<DailyWatchGoal> {
        let today = day_of(now);
        let Some(day_end) = next_day_at(today) else {
            return Vec::new();
        };
        let minutes_left = day_end.duration_since(now).as_mins();

        goals
            .iter()
            .filter(|goal| goal.watching(evolutions))
            .filter(|goal| {
                let count = self.badges.entry(goal.key()).or_default();
                let watched = if count.day == Some(today) {
                    count.minutes
                } else {
                    0
                };
                let short = i64::from(goal.required_minutes.saturating_sub(watched)) > minutes_left;

                if !short || count.missed == Some(today) {
                    return false;
                }

                count.missed = Some(today);

                true
            })
            .cloned()
            .collect()
    }
}

// ! Some goal still asks minutes today.
pub fn due(goals: &[DailyWatchGoal], evolutions: bool) -> bool {
    goals.iter().any(|goal| goal.watching(evolutions))
}
