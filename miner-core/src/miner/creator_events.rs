// ! The badge events of the channels the accounts list or follow, read once for all of them: an
// event is the same for every account, only its progress is each one's own.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use super::twitch_api::TwitchApi;
use crate::api::CreatorEventsRead;
use crate::error::{Error, Result};
use crate::twitch::creator_badges::{CreatorEvent, EventState, BADGED_AT_ONCE};
use miner_kit::sync::locked;

pub(crate) const EVENTS_INTERVAL: Duration = Duration::from_secs(5 * 60);

// ! Twitch lists the events of live channels alone. An offline one's are found by its badges, a
// heavy read: a few channels at each pass, each one again only after this long.
const BADGED_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

// ! One Twitch left out of its answer, itself or one of its events: behind the others until then.
const BADGED_RETRY: Duration = Duration::from_secs(30 * 60);

// ! A channel no account asks for any more.
const FORGOTTEN_AFTER: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Default)]
pub(crate) struct CreatorEvents(Arc<Shared>);

#[derive(Default)]
struct Shared {
    reading: tokio::sync::Mutex<()>,
    known: Mutex<Known>,
}

#[derive(Default)]
struct Known {
    channels: HashMap<String, ChannelState>,
    events: HashMap<String, CreatorEvent>,
    badges_failed: bool,
}

struct ChannelState {
    asked_at: Instant,
    listed_at: Option<Instant>,
    badges_due: Option<Instant>,
    // ! Its badges were read, and every event they name with them. One Twitch does not know has
    // none to read.
    badges_asked: bool,
    // ! Its events known to be over: its badges keep naming them.
    over: HashSet<String>,
}

impl Known {
    fn ask(&mut self, channels: &[String], now: Instant) {
        for id in channels {
            self.channels
                .entry(id.clone())
                .or_insert_with(|| ChannelState {
                    asked_at: now,
                    listed_at: None,
                    badges_due: None,
                    badges_asked: false,
                    over: HashSet::new(),
                })
                .asked_at = now;
        }

        self.channels
            .retain(|_, reads| now.duration_since(reads.asked_at) < FORGOTTEN_AFTER);
        self.events
            .retain(|_, event| self.channels.contains_key(&event.channel.id));
    }

    fn due_channels(&self, channels: &[String], now: Instant, by_hand: bool) -> Vec<String> {
        channels
            .iter()
            .filter(|id| {
                by_hand
                    || self.channels[*id]
                        .listed_at
                        .is_none_or(|at| now.duration_since(at) >= EVENTS_INTERVAL)
            })
            .cloned()
            .collect()
    }

    // ! Those never read first, in the order asked.
    fn due_badges(&self, channels: &[String], now: Instant, by_hand: bool) -> Vec<String> {
        let mut waiting: Vec<&String> = channels
            .iter()
            .filter(|id| {
                let reads = &self.channels[*id];

                (by_hand && !reads.badges_asked) || reads.badges_due.is_none_or(|due| due <= now)
            })
            .collect();

        waiting.sort_by_key(|id| self.channels[*id].badges_due);
        waiting.truncate(BADGED_AT_ONCE);

        waiting.into_iter().cloned().collect()
    }

    // ! The events whose state is unknown, each with its channel: the ones the live channels no
    // longer list (over, or their channel offline) and the ones only a channel's badges name.
    fn unsettled(
        &self,
        channels: &[String],
        live: &[CreatorEvent],
        badged: &HashMap<String, Option<Vec<String>>>,
    ) -> BTreeMap<String, String> {
        let read: HashSet<&str> = channels.iter().map(String::as_str).collect();
        let listed: HashSet<&str> = live.iter().map(|event| event.id.as_str()).collect();
        let unlisted = self
            .events
            .values()
            .filter(|event| read.contains(event.channel.id.as_str()))
            .map(|event| (&event.id, &event.channel.id));
        let named = badged.iter().flat_map(|(channel, events)| {
            events
                .iter()
                .flatten()
                .filter(|id| {
                    self.channels
                        .get(channel)
                        .is_none_or(|reads| !reads.over.contains(*id))
                })
                .map(move |id| (id, channel))
        });

        unlisted
            .chain(named)
            .filter(|(id, _)| !listed.contains(id.as_str()))
            .map(|(id, channel)| (id.clone(), channel.clone()))
            .collect()
    }

    fn end(&mut self, event_id: &str, channel_id: &str) {
        self.events.remove(event_id);

        if let Some(reads) = self.channels.get_mut(channel_id) {
            reads.over.insert(event_id.to_owned());
        }
    }

    fn run(&mut self, event: CreatorEvent) {
        if let Some(reads) = self.channels.get_mut(&event.channel.id) {
            reads.over.remove(&event.id);
        }

        self.events.insert(event.id.clone(), event);
    }
}

impl CreatorEvents {
    // ! `false` while another account reads them: this one takes the answer at its next pass.
    // `by_hand`: asked for by the user, whatever was read a moment ago. `now`: the start of the
    // account's own pass, the instant it waits its five minutes from.
    pub async fn read(
        &self,
        client: &impl TwitchApi,
        channels: &[String],
        by_hand: bool,
        now: Instant,
    ) -> Result<bool> {
        let Ok(_reading) = self.0.reading.try_lock() else {
            return Ok(false);
        };

        let (listed, badges) = {
            let mut known = locked(&self.0.known);

            known.ask(channels, now);

            (
                known.due_channels(channels, now, by_hand),
                known.due_badges(channels, now, by_hand),
            )
        };

        if listed.is_empty() {
            return Ok(true);
        }

        let live = client.creator_events(&listed).await?;
        let badged = if badges.is_empty() {
            Some(HashMap::new())
        } else {
            match client.badged_channels(&badges).await {
                Ok(badged) => Some(badged),
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) => {
                    tracing::debug!(%error, "the channels' badges were not read: the events of offline channels wait for another pass");

                    None
                }
            }
        };

        let failed = badged.is_none();
        let badged = badged.unwrap_or_default();
        let unsettled = locked(&self.0.known).unsettled(&listed, &live, &badged);
        let states = if unsettled.is_empty() {
            HashMap::new()
        } else {
            let ids: Vec<String> = unsettled.keys().cloned().collect();

            client.creator_event_states(&ids).await?
        };
        let untold: HashSet<&String> = unsettled
            .iter()
            .filter(|(id, _)| !states.contains_key(*id))
            .map(|(_, channel)| channel)
            .collect();
        let mut known = locked(&self.0.known);

        if !badges.is_empty() {
            known.badges_failed = failed;
        }

        for id in &badges {
            let Some(reads) = known.channels.get_mut(id) else {
                continue;
            };
            let answer = badged.get(id);
            let wait = if failed {
                EVENTS_INTERVAL
            } else if matches!(answer, Some(Some(_))) && !untold.contains(id) {
                BADGED_INTERVAL
            } else {
                BADGED_RETRY
            };

            reads.badges_asked |= !failed && !matches!(answer, Some(None)) && !untold.contains(id);
            reads.badges_due = Some(now + wait);
        }

        for (id, state) in states {
            match (state, unsettled.get(&id)) {
                (EventState::Running(event), _) => known.run(*event),
                (EventState::Over, Some(channel)) => known.end(&id, channel),
                // ! One only its channel's badges name may not have started yet.
                (EventState::Unknown, Some(channel)) if known.events.contains_key(&id) => {
                    known.end(&id, channel);
                }
                (EventState::Over | EventState::Unknown, _) => {}
            }
        }

        for event in live {
            known.run(event);
        }

        for id in &listed {
            if let Some(reads) = known.channels.get_mut(id) {
                reads.listed_at = Some(now);
            }
        }

        Ok(true)
    }

    // ! What an empty list of events means for these channels: nothing runs only once all of them
    // were asked about.
    pub fn state(&self, channels: &[String]) -> CreatorEventsRead {
        let known = locked(&self.0.known);
        let all = channels.iter().all(|id| {
            known
                .channels
                .get(id)
                .is_some_and(|reads| reads.badges_asked)
        });

        match (all, known.badges_failed) {
            (true, _) => CreatorEventsRead::Read,
            (false, true) => CreatorEventsRead::Failed,
            (false, false) => CreatorEventsRead::Unread,
        }
    }

    pub fn running(&self, channels: &[String], now: Timestamp) -> Vec<CreatorEvent> {
        let asked: HashSet<&str> = channels.iter().map(String::as_str).collect();

        locked(&self.0.known)
            .events
            .values()
            .filter(|event| event.ends_at > now && asked.contains(event.channel.id.as_str()))
            .cloned()
            .collect()
    }

    pub fn over(&self, event: &CreatorEvent, now: Timestamp) -> bool {
        event.ends_at <= now
            || locked(&self.0.known)
                .channels
                .get(&event.channel.id)
                .is_some_and(|reads| reads.over.contains(&event.id))
    }
}
