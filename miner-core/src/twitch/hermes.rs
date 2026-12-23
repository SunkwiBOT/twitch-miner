use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::time::Duration;

use futures_util::StreamExt;
use jiff::Timestamp;
use serde_json::{json, Value};
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;
use url::Url;

use super::pubsub::{
    is_own, parse_event, tell_refused, topic_kinds, Asking, HeldTopics, PubSubEvent, HERMES_RETRY,
    UNAUTHORIZED_PAUSE,
};
use super::socket::{send_text, text_frame, Frame, Socket, SocketPlace, SocketSession};
use super::{text, TwitchClient, HERMES_URL};
use crate::error::{Error, Result};
use crate::requests::RequestKind;
use miner_kit::http::trusted_host;
use miner_kit::sync::sleep_until_some;

const REPLY_TIMEOUT: Duration = Duration::from_secs(10);
// ! Twitch's own reconnect and recovery addresses are used as received:
// accepted only as a `wss://` address on this suffix, defence in
// depth should a man in the middle or a parsing bug hand back something
// else; `authenticate` below still sends the OAuth token to whatever
// `address()` resolves.
const TRUSTED_SUFFIXES: [&str; 1] = ["twitch.tv"];

fn trusted_hermes_url(url: String) -> Option<String> {
    Url::parse(&url)
        .ok()
        .filter(|parsed| trusted_host(parsed, "wss", &TRUSTED_SUFFIXES))
        .map(|_| url)
}

const SUBSCRIBE_RETRY: Duration = Duration::from_secs(60);
// ! The site's own client drops a socket with no welcome after 10 s or one silent for 3 s
// past `keepaliveSec`, and resumes the session only within 60 s of a drop.
const WELCOME_TIMEOUT: Duration = Duration::from_secs(10);
const KEEPALIVE_GRACE: Duration = Duration::from_secs(3);
const RECOVERY_WINDOW: Duration = Duration::from_secs(60);
// ! The site's wait for a subscribe answer: past it, the connection report counts it unanswered.
const SUBSCRIBE_TIMEOUT: Duration = Duration::from_secs(30);
// ! A resumed session can replay messages: the site drops the ids among its last 1000.
const SEEN_IDS: usize = 1000;
// ! The site's message and subscription ids: 21 characters of nanoid's URL-safe alphabet.
const ID_ALPHABET: &[u8; 64] = b"useandom-26T198340PX75pxJACKVERYMINDBUSHWOLF_GQZbfghjklqvwyzrict";
const ID_LENGTH: usize = 21;
// ! The site retries these authenticate errors; any other one means the token was refused.
const AUTH_RETRIED: [&str; 2] = ["ERR001", "ERR002"];
const SUBSCRIPTION_EXISTS: &str = "SUB004";

pub(super) const PLACE: SocketPlace = SocketPlace {
    kind: RequestKind::Hermes,
    address: HERMES_URL,
    name: "hermes",
    label: "Hermes",
    reply_timeout: REPLY_TIMEOUT,
};

#[derive(Debug, PartialEq)]
pub(super) struct Envelope {
    pub(super) id: Option<String>,
    pub(super) message: Incoming,
}

#[derive(Debug, PartialEq)]
pub(super) enum Incoming {
    Welcome {
        session_id: String,
        keepalive: Duration,
        recovery_url: Option<String>,
    },
    Reconnect {
        url: String,
    },
    Authenticated {
        parent_id: String,
        error: Option<String>,
    },
    Subscribed {
        subscription_id: String,
        error: Option<String>,
        existing_id: Option<String>,
    },
    Revoked {
        subscription_id: String,
        reason: String,
    },
    Notification {
        subscription_id: String,
        pubsub: String,
    },
    Other,
}

pub(super) fn parse_envelope(payload: &str) -> Option<Envelope> {
    let value: Value = serde_json::from_str(payload).ok()?;
    let kind = value["type"].as_str()?;
    let body = &value[kind];
    let message = match kind {
        "welcome" => Incoming::Welcome {
            session_id: text(&body["sessionId"])?,
            keepalive: Duration::from_secs(body["keepaliveSec"].as_u64()?),
            recovery_url: text(&body["recoveryUrl"]),
        },
        "reconnect" => Incoming::Reconnect {
            url: text(&body["url"])?,
        },
        "authenticateResponse" => Incoming::Authenticated {
            parent_id: text(&value["parentId"])?,
            error: refusal(body),
        },
        "subscribeResponse" => Incoming::Subscribed {
            subscription_id: text(&body["subscription"]["id"])?,
            error: refusal(body),
            existing_id: text(&body[SUBSCRIPTION_EXISTS]["existingSubscriptionId"]),
        },
        "subscriptionRevocation" => Incoming::Revoked {
            subscription_id: text(&body["subscription"]["id"])?,
            reason: text(&body["reasonCode"])
                .or_else(|| text(&body["reason"]))
                .unwrap_or_default(),
        },
        "notification" if body["type"] == "pubsub" => Incoming::Notification {
            subscription_id: text(&body["subscription"]["id"])?,
            pubsub: text(&body["pubsub"])?,
        },
        _ => Incoming::Other,
    };

    Some(Envelope {
        id: text(&value["id"]),
        message,
    })
}

fn refusal(body: &Value) -> Option<String> {
    if body["result"] == "ok" {
        return None;
    }

    Some(text(&body["errorCode"]).unwrap_or_else(|| "unknown".to_owned()))
}

fn message_id() -> String {
    let mut bytes = [0u8; ID_LENGTH];

    rand::fill(&mut bytes);

    bytes
        .iter()
        .map(|byte| char::from(ID_ALPHABET[usize::from(byte & 63)]))
        .collect()
}

async fn send(socket: &mut Socket, mut value: Value) -> Result<()> {
    value["timestamp"] = json!(format!("{:.3}", Timestamp::now()));

    send_text(socket, &PLACE, value.to_string()).await
}

#[derive(Default)]
struct SeenIds {
    order: VecDeque<String>,
    ids: HashSet<String>,
}

impl SeenIds {
    fn insert(&mut self, id: &str) -> bool {
        if self.ids.contains(id) {
            return false;
        }

        if self.order.len() == SEEN_IDS {
            if let Some(oldest) = self.order.pop_front() {
                self.ids.remove(&oldest);
            }
        }

        self.order.push_back(id.to_owned());
        self.ids.insert(id.to_owned());

        true
    }
}

#[derive(Default)]
struct Tally {
    kept: usize,
    accepted: usize,
}

impl Tally {
    fn report(&self, client: &TwitchClient, resumed: bool, unanswered: usize) {
        tracing::info!(
            account = %client.login,
            resumed,
            kept = self.kept,
            accepted = self.accepted,
            unanswered,
            "Connected to Hermes"
        );
    }
}

pub(super) struct HermesSession {
    events: mpsc::Sender<PubSubEvent>,
    held: HeldTopics,
    session_id: Option<String>,
    // ! Keyed by subscription id: notifications name only that.
    subscriptions: HashMap<String, String>,
    // ! Asked, not answered yet: a socket that drops meanwhile asks for them again.
    pending: HashSet<String>,
    recovery_url: Option<String>,
    last_message_id: Option<String>,
    dropped_at: Option<Instant>,
    reconnect_url: Option<String>,
    resuming: bool,
    seen: SeenIds,
    // ! One of the account's own topics refused ends the socket: the shard carries on over PubSub.
    pub(super) refusal: Option<String>,
    // ! Set while the shard is on PubSub: the account hears when Hermes takes the topics again.
    pub(super) returning: bool,
}

impl HermesSession {
    pub(super) fn new(events: mpsc::Sender<PubSubEvent>, held: HeldTopics) -> Self {
        Self {
            events,
            held,
            session_id: None,
            subscriptions: HashMap::new(),
            pending: HashSet::new(),
            recovery_url: None,
            last_message_id: None,
            dropped_at: None,
            reconnect_url: None,
            resuming: false,
            seen: SeenIds::default(),
            refusal: None,
            returning: false,
        }
    }

    fn resume_address(&mut self) -> Option<String> {
        if let Some(url) = self.reconnect_url.take() {
            return Some(url);
        }

        if self.dropped_at.take()?.elapsed() >= RECOVERY_WINDOW {
            return None;
        }

        let mut url = Url::parse(self.recovery_url.as_deref()?).ok()?;

        if let Some(id) = &self.last_message_id {
            url.query_pairs_mut().append_pair("lastMessageId", id);
        }

        Some(url.into())
    }

    async fn envelope(
        &mut self,
        socket: &mut Socket,
        frame: Option<Frame>,
    ) -> Result<Option<Envelope>> {
        let Some(payload) = text_frame(socket, &PLACE, frame).await? else {
            return Ok(None);
        };
        let Some(envelope) = parse_envelope(&payload) else {
            return Ok(None);
        };

        if let Some(id) = &envelope.id {
            if !self.seen.insert(id) {
                return Ok(None);
            }

            self.last_message_id = Some(id.clone());
        }

        Ok(Some(envelope))
    }

    async fn next_envelope(
        &mut self,
        socket: &mut Socket,
        by: Instant,
        awaited: &str,
    ) -> Result<Envelope> {
        loop {
            let frame = tokio::select! { biased;
                _ = tokio::time::sleep_until(by) => {
                    return Err(Error::Network(format!("hermes {awaited} timeout")));
                }
                frame = socket.next() => frame,
            };

            if let Some(envelope) = self.envelope(socket, frame).await? {
                return Ok(envelope);
            }
        }
    }

    async fn authenticate(&mut self, client: &TwitchClient, socket: &mut Socket) -> Result<()> {
        let id = message_id();
        let token = client.token().await;

        send(
            socket,
            json!({"id": id, "type": "authenticate", "authenticate": {"token": token.as_str()}}),
        )
        .await?;

        let by = Instant::now() + REPLY_TIMEOUT;

        loop {
            let envelope = self.next_envelope(socket, by, "authenticate").await?;
            let Incoming::Authenticated { parent_id, error } = envelope.message else {
                continue;
            };

            if parent_id != id {
                continue;
            }

            return match error {
                None => Ok(()),
                Some(code) if AUTH_RETRIED.contains(&code.as_str()) => Err(Error::Network(
                    format!("hermes authenticate failed: {code}"),
                )),
                Some(_) => Err(Error::Unauthorized),
            };
        }
    }

    async fn connection(
        &mut self,
        client: &TwitchClient,
        socket: &mut Socket,
        desired: &mut watch::Receiver<BTreeSet<String>>,
        reconnected: bool,
    ) -> Result<()> {
        let welcome_by = Instant::now() + WELCOME_TIMEOUT;
        let (session_id, keepalive) = loop {
            let envelope = self.next_envelope(socket, welcome_by, "welcome").await?;

            if let Incoming::Welcome {
                session_id,
                keepalive,
                recovery_url,
            } = envelope.message
            {
                self.recovery_url = recovery_url.and_then(trusted_hermes_url);

                break (session_id, keepalive);
            }
        };
        let resumed = self.resuming && self.session_id.as_deref() == Some(session_id.as_str());
        let mut announce = !resumed && (reconnected || self.resuming);

        if !resumed {
            self.subscriptions.clear();
            self.session_id = None;
            self.authenticate(client, socket).await?;
            self.session_id = Some(session_id);
        }

        for id in std::mem::take(&mut self.pending) {
            self.subscriptions.remove(&id);
        }

        self.held.opened();
        self.held.add(self.subscriptions.values().cloned());

        let mut tally = Tally {
            kept: self.subscriptions.len(),
            ..Tally::default()
        };
        // ! Channel topics Hermes ended or refused, asked for again later, further apart each time.
        let mut revoked: BTreeSet<String> = BTreeSet::new();
        let mut retry_at: Option<Instant> = None;
        let mut retry_wait = SUBSCRIBE_RETRY;
        let mut report_at = Some(Instant::now() + SUBSCRIBE_TIMEOUT);
        let mut alive_until = Instant::now() + keepalive + KEEPALIVE_GRACE;
        let mut asking = Asking::default();

        loop {
            if retry_at.is_some_and(|at| at <= Instant::now()) {
                revoked.clear();
                retry_at = None;
                retry_wait = (retry_wait * 2).min(HERMES_RETRY);
            } else if retry_at.is_none() && self.pending.is_empty() && asking.all_asked {
                retry_wait = SUBSCRIBE_RETRY;
            }

            let wanted = desired.borrow().clone();

            revoked.retain(|topic| wanted.contains(topic));

            let missing: Vec<String> = {
                let held: HashSet<&String> = self.subscriptions.values().collect();

                wanted
                    .iter()
                    .filter(|topic| !held.contains(topic) && !revoked.contains(*topic))
                    .cloned()
                    .collect()
            };
            let to_add = asking.next(missing);
            let to_remove: Vec<String> = self
                .subscriptions
                .iter()
                .filter(|(_, topic)| !wanted.contains(*topic))
                .map(|(id, _)| id.clone())
                .collect();

            for id in to_remove {
                send(
                    socket,
                    json!({"type": "unsubscribe", "id": message_id(), "unsubscribe": {"id": id}}),
                )
                .await?;
                self.pending.remove(&id);

                if let Some(topic) = self.subscriptions.remove(&id) {
                    self.held.remove(&topic);
                }
            }

            for topic in to_add {
                let id = message_id();

                send(
                    socket,
                    json!({
                        "type": "subscribe",
                        "id": message_id(),
                        "subscribe": {"id": id, "type": "pubsub", "pubsub": {"topic": topic}},
                    }),
                )
                .await?;
                self.pending.insert(id.clone());
                self.subscriptions.insert(id, topic);
            }

            if announce && asking.all_asked {
                announce = false;
                if self.events.send(PubSubEvent::Reconnected).await.is_err() {
                    return Ok(());
                }
            }

            if self.pending.is_empty() && asking.all_asked && report_at.take().is_some() {
                tally.report(client, resumed, 0);

                if std::mem::take(&mut self.returning)
                    && self.events.send(PubSubEvent::BackOnHermes).await.is_err()
                {
                    return Ok(());
                }
            }

            if self.subscriptions.is_empty() && revoked.is_empty() {
                return Ok(());
            }

            tokio::select! { biased;
                changed = desired.changed() => {
                    if changed.is_err() { return Ok(()); }
                }
                _ = sleep_until_some(retry_at) => {}
                _ = sleep_until_some(asking.next_at) => {}
                _ = sleep_until_some(report_at) => {
                    report_at = None;
                    tally.report(client, resumed, self.pending.len());
                }
                _ = tokio::time::sleep_until(alive_until) => {
                    return Err(Error::Network("hermes keepalive timeout".into()));
                }
                frame = socket.next() => {
                    alive_until = Instant::now() + keepalive + KEEPALIVE_GRACE;

                    let Some(envelope) = self.envelope(socket, frame).await? else { continue };

                    match envelope.message {
                        Incoming::Reconnect { url } => {
                            tracing::info!(account = %client.login, "Hermes asked to reconnect; resuming the session");
                            self.reconnect_url = trusted_hermes_url(url);

                            return Ok(());
                        }
                        Incoming::Subscribed { subscription_id, error, existing_id } => {
                            if !self.pending.remove(&subscription_id) { continue; }

                            let Some(error) = error else {
                                tally.accepted += 1;
                                self.held.add(self.subscriptions.get(&subscription_id).cloned());
                                continue;
                            };
                            let Some(topic) = self.subscriptions.remove(&subscription_id) else { continue };

                            match existing_id.filter(|_| error == SUBSCRIPTION_EXISTS) {
                                Some(existing) => {
                                    tally.accepted += 1;
                                    self.held.add([topic.clone()]);
                                    self.subscriptions.insert(existing, topic);
                                }
                                // ! A channel's topic refused costs that topic alone: its socket
                                // holds others, and a read of the channel tells its start.
                                None if !is_own(&topic) => {
                                    if retry_at.is_none() {
                                        tracing::warn!(
                                            account = %client.login,
                                            %error,
                                            topics = %topic_kinds(std::slice::from_ref(&topic)),
                                            retry_in_s = retry_wait.as_secs(),
                                            "Hermes refused a channel's topic"
                                        );
                                    }

                                    tell_refused(&self.events, &topic, &error).await;
                                    revoked.insert(topic);
                                    retry_at.get_or_insert(Instant::now() + retry_wait);
                                }
                                None => {
                                    tracing::warn!(
                                        account = %client.login,
                                        %error,
                                        topics = %topic_kinds(std::slice::from_ref(&topic)),
                                        "Hermes subscribe refused"
                                    );
                                    self.refusal = Some(format!(
                                        "{error} ({})",
                                        topic_kinds(std::slice::from_ref(&topic))
                                    ));

                                    return Ok(());
                                }
                            }
                        }
                        Incoming::Revoked { subscription_id, reason } => {
                            let Some(topic) = self.subscriptions.remove(&subscription_id) else { continue };

                            self.pending.remove(&subscription_id);
                            self.held.remove(&topic);
                            tracing::warn!(
                                account = %client.login,
                                %reason,
                                topics = %topic_kinds(std::slice::from_ref(&topic)),
                                "Hermes subscription revoked"
                            );
                            tell_refused(&self.events, &topic, &reason).await;
                            revoked.insert(topic);
                            retry_at.get_or_insert(Instant::now() + retry_wait);
                        }
                        Incoming::Notification { subscription_id, pubsub } => {
                            let Some(topic) = self.subscriptions.get(&subscription_id) else { continue };

                            tracing::debug!(
                                account = %client.login,
                                topic = %topic_kinds(std::slice::from_ref(topic)),
                                "notification over Hermes"
                            );

                            if let Some(event) = parse_event(topic, &pubsub) {
                                if self.events.send(event).await.is_err() { return Ok(()); }
                            }
                        }
                        Incoming::Welcome { .. } | Incoming::Authenticated { .. } | Incoming::Other => {}
                    }
                }
            }
        }
    }
}

impl SocketSession for HermesSession {
    fn place(&mut self) -> &'static SocketPlace {
        &PLACE
    }

    fn address(&mut self, client: &TwitchClient) -> Option<String> {
        let resume = self.resume_address();

        self.resuming = resume.is_some();

        resume.or_else(|| {
            Url::parse_with_params(
                HERMES_URL,
                [("clientId", client.identity.client_id.as_str())],
            )
            .ok()
            .map(String::from)
        })
    }

    async fn run(
        &mut self,
        client: &TwitchClient,
        socket: &mut Socket,
        desired: &mut watch::Receiver<BTreeSet<String>>,
        reconnected: bool,
    ) -> Result<()> {
        let result = self.connection(client, socket, desired, reconnected).await;

        if result.is_err() {
            self.dropped_at = Some(Instant::now());
        }

        result
    }

    async fn refused(&mut self, _client: &TwitchClient) -> Duration {
        self.dropped_at = None;
        let _ = self.events.send(PubSubEvent::Unauthorized).await;

        UNAUTHORIZED_PAUSE
    }
}
