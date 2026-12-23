use std::collections::BTreeSet;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use super::hermes::{self, HermesSession};
use super::pubsub::{self, HeldTopics, PubSubEvent, PubSubSession, HERMES_RETRY};
use super::socket::{LogOnce, Socket, SocketPlace, SocketSession, STEADY_AFTER, WARN_AFTER_TRIES};
use super::TwitchClient;
use crate::error::{Error, Result};

static FELL_BACK: LogOnce = LogOnce::new();

// ! One shard's topics: over Hermes, or over the legacy PubSub once Hermes refused one of the
// account's own or failed as many times in a row as a socket takes before it warns. A fallback is only a Hermes
// failure once PubSub opens: when PubSub cannot connect either, the network is down and the
// shard goes back to Hermes under the same backoff.
pub(super) struct ShardSession {
    login: String,
    events: mpsc::Sender<PubSubEvent>,
    hermes: HermesSession,
    pubsub: PubSubSession,
    held: HeldTopics,
    hermes_at: Option<Instant>,
    // ! Why the shard left Hermes, until a PubSub socket opens and confirms it.
    unconfirmed: Option<String>,
    // ! Hermes itself turned one of the account's own topics away: PubSub failing too changes nothing to that.
    refused: bool,
    tries: u32,
}

impl ShardSession {
    pub(super) fn new(login: &str, events: mpsc::Sender<PubSubEvent>, held: HeldTopics) -> Self {
        Self {
            login: login.to_owned(),
            hermes: HermesSession::new(events.clone(), held.clone()),
            pubsub: PubSubSession::new(events.clone(), held.clone()),
            held,
            events,
            hermes_at: None,
            unconfirmed: None,
            refused: false,
            tries: 0,
        }
    }

    fn on_hermes(&self) -> bool {
        self.hermes_at.is_none()
    }

    fn fall_back(&mut self, reason: String) {
        self.hermes_at = Some(Instant::now() + HERMES_RETRY);
        self.unconfirmed = Some(reason);
        self.tries = 0;
    }

    pub(super) async fn pubsub_opened(&mut self) {
        let Some(reason) = self.unconfirmed.take() else {
            return;
        };

        if FELL_BACK.due(HERMES_RETRY) {
            tracing::warn!(
                account = %self.login,
                %reason,
                retry_in_min = HERMES_RETRY.as_secs() / 60,
                "Hermes failed; live updates go over PubSub until Hermes is tried again"
            );
        }

        if !std::mem::replace(&mut self.hermes.returning, true) {
            let _ = self
                .events
                .send(PubSubEvent::FellBackToPubSub { reason })
                .await;
        }
    }

    fn hermes_due(&mut self) {
        if self.hermes_at.is_some_and(|at| at <= Instant::now()) {
            self.hermes_at = None;
            self.unconfirmed = None;
            self.refused = false;
            tracing::info!(account = %self.login, "trying Hermes again");
        }
    }

    async fn connection_failed(&self, error: &Error) {
        let _ = self
            .events
            .send(PubSubEvent::ConnectionFailed {
                reason: error.to_string(),
            })
            .await;
    }

    pub(super) fn hermes_ended(&mut self) {
        if let Some(refusal) = self.hermes.refusal.take() {
            self.fall_back(format!("topic refused: {refusal}"));
            self.refused = true;
        }
    }
}

impl SocketSession for ShardSession {
    fn place(&mut self) -> &'static SocketPlace {
        self.hermes_due();

        if self.on_hermes() {
            &hermes::PLACE
        } else {
            &pubsub::PLACE
        }
    }

    fn address(&mut self, client: &TwitchClient) -> Option<String> {
        if self.on_hermes() {
            self.hermes.address(client)
        } else {
            self.pubsub.address(client)
        }
    }

    async fn run(
        &mut self,
        client: &TwitchClient,
        socket: &mut Socket,
        desired: &mut watch::Receiver<BTreeSet<String>>,
        reconnected: bool,
    ) -> Result<()> {
        let started = Instant::now();
        let result = match self.hermes_at {
            None => {
                let result = self.hermes.run(client, socket, desired, reconnected).await;

                self.hermes_ended();

                result
            }
            Some(hermes_at) => {
                self.pubsub_opened().await;

                tokio::select! { biased;
                    result = self.pubsub.run(client, socket, desired, reconnected) => result,
                    _ = tokio::time::sleep_until(hermes_at) => Ok(()),
                }
            }
        };

        self.held.closed();

        if started.elapsed() > STEADY_AFTER {
            self.tries = 0;
        }

        result
    }

    async fn refused(&mut self, client: &TwitchClient) -> Duration {
        if self.on_hermes() {
            self.hermes.refused(client).await
        } else {
            self.pubsub.refused(client).await
        }
    }

    // ! The backoff keeps growing across a switch: an outage that fails both transports is
    // asked no more often than one that fails Hermes alone.
    async fn failed(&mut self, error: &Error) -> bool {
        if self.on_hermes() {
            self.tries = self.tries.saturating_add(1);

            if self.tries <= WARN_AFTER_TRIES {
                return false;
            }

            self.fall_back(format!("{} failed connections: {error}", self.tries));

            return true;
        }

        if self.refused || self.unconfirmed.is_none() {
            self.tries = self.tries.saturating_add(1);

            if self.tries == WARN_AFTER_TRIES {
                self.connection_failed(error).await;
            }

            return false;
        }

        tracing::debug!(account = %self.login, %error, "PubSub cannot connect either; back to Hermes");
        self.hermes_at = None;
        self.unconfirmed = None;
        self.tries = 0;
        self.connection_failed(error).await;

        false
    }
}
