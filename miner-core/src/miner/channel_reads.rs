use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::Notify;
use tokio::time::Instant;

use super::twitch_api::TwitchApi;
use crate::domain::Channel;
use crate::error::Result;
use crate::twitch::channels::LOOKUP_BATCH;
use miner_kit::sync::locked;

// ! Another account's read is waited for this long at most, then the account reads by itself.
const WAIT: Duration = Duration::from_secs(5);
const KEPT: Duration = Duration::from_secs(10 * 60);

// ! A channel an account asks for: any read made after `since` will do.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ask {
    pub(crate) login: String,
    pub(crate) since: Instant,
}

// ! `channel`: none when Twitch knows no channel of this login.
#[derive(Debug, Clone)]
pub(crate) struct Answer {
    pub(crate) login: String,
    pub(crate) read_at: Instant,
    pub(crate) channel: Option<Channel>,
}

#[derive(Default)]
struct Shared {
    read: Option<(Instant, Option<Channel>)>,
    reading: Option<Instant>,
}

#[derive(Default)]
struct Reads {
    channels: Mutex<HashMap<String, Shared>>,
    done: Notify,
}

// ! The channels as Twitch last told them, whichever account asked: the accounts listing the same
// channel share one read of it.
#[derive(Clone, Default)]
pub(crate) struct ChannelReads(Arc<Reads>);

struct Sorted {
    known: Vec<Answer>,
    awaited: Vec<Ask>,
    ours: Vec<String>,
    // ! The mark `ours` bear while they are read.
    started: Instant,
}

// ! Ends its reads however the request ends, cancelled included.
struct Reading<'a> {
    reads: &'a Reads,
    logins: Vec<String>,
    started: Instant,
}

impl Drop for Reading<'_> {
    fn drop(&mut self) {
        let mut channels = locked(&self.reads.channels);

        for login in &self.logins {
            if let Some(shared) = channels.get_mut(login) {
                if shared.reading == Some(self.started) {
                    shared.reading = None;
                }
            }
        }

        drop(channels);
        self.reads.done.notify_waiters();
    }
}

impl ChannelReads {
    // ! The channels asked for, but the ones Twitch left unread. Twitch answers many channels in
    // one request: `spare` ones fill the free places of a request sent anyway.
    pub(crate) async fn read(
        &self,
        client: &impl TwitchApi,
        asks: Vec<Ask>,
        spare: Vec<String>,
    ) -> Result<Vec<Answer>> {
        let deadline = Instant::now() + WAIT;
        let mut asks = asks;
        let mut spare = spare;
        let mut answers = Vec::new();

        while !asks.is_empty() {
            let done = self.0.done.notified();

            tokio::pin!(done);
            done.as_mut().enable();

            let waits = Instant::now() < deadline;
            let sorted = self.sort(asks, waits);

            answers.extend(sorted.known);
            asks = sorted.awaited;

            if !sorted.ours.is_empty() {
                let mut logins = sorted.ours;
                let free = logins.len().next_multiple_of(LOOKUP_BATCH) - logins.len();

                logins.extend(std::mem::take(&mut spare).into_iter().take(free));
                answers.extend(self.fetch(client, logins, sorted.started).await?);
            } else if !asks.is_empty() {
                let _ = tokio::time::timeout_at(deadline, done).await;
            }
        }

        Ok(answers)
    }

    fn sort(&self, asks: Vec<Ask>, waits: bool) -> Sorted {
        let now = Instant::now();
        let mut channels = locked(&self.0.channels);
        let mut sorted = Sorted {
            known: Vec::new(),
            awaited: Vec::new(),
            ours: Vec::new(),
            started: now,
        };

        channels.retain(|_, shared| {
            shared.reading.is_some()
                || shared
                    .read
                    .as_ref()
                    .is_some_and(|(at, _)| now.duration_since(*at) < KEPT)
        });

        for ask in asks {
            let shared = channels.entry(ask.login.clone()).or_default();

            if let Some((read_at, channel)) = shared.read.as_ref().filter(|(at, _)| *at > ask.since)
            {
                sorted.known.push(Answer {
                    login: ask.login,
                    read_at: *read_at,
                    channel: channel.clone(),
                });
            } else if waits && shared.reading.is_some_and(|started| started > ask.since) {
                sorted.awaited.push(ask);
            } else {
                shared.reading = Some(now);
                sorted.ours.push(ask.login);
            }
        }

        sorted
    }

    async fn fetch(
        &self,
        client: &impl TwitchApi,
        logins: Vec<String>,
        started: Instant,
    ) -> Result<Vec<Answer>> {
        let reading = Reading {
            reads: &self.0,
            logins,
            started,
        };
        let read = client.channels(&reading.logins).await?;
        let mut found: HashMap<String, Channel> = read
            .channels
            .into_iter()
            .map(|channel| (channel.login.clone(), channel))
            .collect();
        let mut channels = locked(&self.0.channels);
        let mut answers = Vec::new();

        for login in &reading.logins {
            if read.unchecked.contains(login) {
                continue;
            }

            let channel = found.remove(login);

            channels.entry(login.clone()).or_default().read = Some((started, channel.clone()));

            answers.push(Answer {
                login: login.clone(),
                read_at: started,
                channel,
            });
        }

        drop(channels);

        Ok(answers)
    }
}
