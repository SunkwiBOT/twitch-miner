use std::collections::BTreeSet;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use super::hermes::{self, HermesSession};
use super::pubsub::{self, PubSubEvent, PubSubSession, HERMES_RETRY};
use super::socket::{Socket, SocketPlace, SocketSession, WARN_AFTER_TRIES};
use super::TwitchClient;
use crate::error::{Error, Result};

// ! One shard's topics: over Hermes, or over the legacy PubSub once Hermes refused a topic or
// failed as many times in a row as a socket takes before it warns.
pub(super) struct ShardSession {
    login: String,
    events: mpsc::Sender<PubSubEvent>,
    hermes: HermesSession,
    pubsub: PubSubSession,
    hermes_at: Option<Instant>,
}

impl ShardSession {
    pub(super) fn new(login: &str, events: mpsc::Sender<PubSubEvent>) -> Self {
        Self {
            login: login.to_owned(),
            hermes: HermesSession::new(events.clone()),
            pubsub: PubSubSession::new(events.clone()),
            events,
            hermes_at: None,
        }
    }

    fn on_hermes(&self) -> bool {
        self.hermes_at.is_none()
    }

    async fn fall_back(&mut self, reason: String) {
        self.hermes_at = Some(Instant::now() + HERMES_RETRY);
        tracing::warn!(
            account = %self.login,
            %reason,
            retry_in_min = HERMES_RETRY.as_secs() / 60,
            "Hermes failed; this socket's topics go over PubSub until Hermes is tried again"
        );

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
            tracing::info!(account = %self.login, "trying Hermes again");
        }
    }

    async fn hermes_ended(&mut self) {
        if let Some(refusal) = self.hermes.refusal.take() {
            self.fall_back(format!("topic refused: {refusal}")).await;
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
        let Some(hermes_at) = self.hermes_at else {
            let result = self.hermes.run(client, socket, desired, reconnected).await;

            self.hermes_ended().await;

            return result;
        };

        tokio::select! { biased;
            result = self.pubsub.run(client, socket, desired, reconnected) => result,
            _ = tokio::time::sleep_until(hermes_at) => Ok(()),
        }
    }

    async fn refused(&mut self, client: &TwitchClient) -> Duration {
        if self.on_hermes() {
            self.hermes.refused(client).await
        } else {
            self.pubsub.refused(client).await
        }
    }

    async fn failed(&mut self, error: &Error, failures: u32) -> bool {
        if !self.on_hermes() || failures < WARN_AFTER_TRIES {
            return false;
        }

        self.fall_back(format!("{} failed connections: {error}", failures + 1))
            .await;

        true
    }
}
