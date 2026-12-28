use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use jiff::Timestamp;
use serde_json::{json, Value};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::socket::{
    keep_open, send_text, text_frame, Heartbeat, Socket, SocketPlace, SocketSession,
};
use super::transport::ShardSession;
use super::{saturated, text, TwitchClient, PUBSUB_URL};
use crate::error::{Error, Result};
use crate::events::LiveUpdate;
use crate::requests::RequestKind;
use miner_kit::ids::random_hex;
use miner_kit::predictions::{PredictionEvent, PredictionOutcome};
use miner_kit::sync::{locked, sleep_until_some};

// ! Twitch PubSub takes at most 50 topics per socket. Hermes states no limit, but any shard may
// fall back to PubSub, so every socket keeps to PubSub's cap.
const TOPICS_PER_SOCKET: usize = 50;
const SHARDS: usize = 4;
pub const TOPICS_MAX: usize = SHARDS * TOPICS_PER_SOCKET;
// ! The rest of each socket is for the raids and moments of the channels that start.
const LASTING_PER_SOCKET: usize = 40;
// ! The first channels of the list are told their predictions before the stream too.
const FIRST_CHANNELS: usize = 46;
// ! A topic asked for longer ago than this without an answer is not followed.
const CONFIRMED_WITHIN: Duration = Duration::from_secs(30);
const OWN_TOPICS: [&str; 4] = [
    "community-points-user-v1",
    "user-drop-events",
    "predictions-user-v1",
    "viewer-milestones",
];
// ! Many channels may start at once: each socket asks for this many topics, then waits.
const SUBSCRIBE_AT_ONCE: usize = 10;
const SUBSCRIBE_PACE: Duration = Duration::from_secs(1);
const PING_INTERVAL: Duration = Duration::from_secs(240);
const REPLY_TIMEOUT: Duration = Duration::from_secs(10);
const LISTEN_RETRY: Duration = Duration::from_secs(60);
pub(super) const UNAUTHORIZED_PAUSE: Duration = Duration::from_secs(60);
// ! A Hermes outage or refusal outlasts any reconnect backoff: a shard on PubSub tries Hermes
// again after this long.
pub const HERMES_RETRY: Duration = Duration::from_secs(30 * 60);
// ! Twitch's prediction windows last 30 s to 30 min: a longer one in a message is a broken payload.
const PREDICTION_WINDOW_MAX_SECONDS: i64 = 3600;

pub const WATCH_STREAK_REASON: &str = "WATCH_STREAK";
// ! A bet won, and one given back.
pub const PREDICTION_REASONS: [&str; 2] = ["PREDICTION", "REFUND"];

pub(super) const PLACE: SocketPlace = SocketPlace {
    kind: RequestKind::Pubsub,
    address: PUBSUB_URL,
    name: "pubsub",
    label: "PubSub",
    reply_timeout: REPLY_TIMEOUT,
};

#[derive(Debug, Clone, PartialEq)]
pub enum PubSubEvent {
    StreamUp {
        channel_id: String,
    },
    StreamDown {
        channel_id: String,
    },
    ViewCount {
        channel_id: String,
        viewers: u64,
    },
    PointsEarned {
        channel_id: String,
        earned: i64,
        balance: Option<i64>,
        reason: String,
    },
    PointsSpent {
        channel_id: String,
        balance: i64,
    },
    ClaimAvailable {
        channel_id: String,
        claim_id: String,
        points: Option<i64>,
    },
    Raid {
        channel_id: String,
        raid_id: String,
        target_login: String,
    },
    Moment {
        channel_id: String,
        moment_id: String,
    },
    PredictionCreated(PredictionEvent),
    PredictionUpdated(PredictionEvent),
    PredictionMade {
        event_id: String,
        outcome_id: String,
        points: i64,
        channel_id: Option<String>,
    },
    PredictionResult {
        event_id: String,
        result: String,
        points_won: i64,
        channel_id: Option<String>,
    },
    DropProgress {
        drop_id: String,
        current_minutes: u32,
        required_minutes: u32,
        channel_id: Option<String>,
    },
    DropClaim {
        drop_id: String,
        instance_id: String,
    },
    StreakRecovered {
        channel_id: String,
    },
    Unauthorized,
    Reconnected,
    FellBackToPubSub {
        reason: String,
    },
    BackOnHermes,
    // ! Twitch refused, or took back, a topic of this kind.
    TopicRefused {
        update: LiveUpdate,
        code: String,
    },
    // ! Neither Hermes nor PubSub keeps this shard's socket.
    ConnectionFailed {
        reason: String,
    },
}

// ! Twitch repeats `raid_update_v2` every second of the countdown: a failed join waits this long before another.
pub const RAID_JOIN_RETRY: Duration = Duration::from_secs(10);

#[derive(Debug)]
struct RaidJoin {
    raid_id: String,
    joined: bool,
    tried_at: Instant,
}

#[derive(Debug, Default)]
pub struct RaidJoins(HashMap<String, RaidJoin>);

impl RaidJoins {
    pub fn due(&mut self, channel_id: &str, raid_id: &str, now: Instant) -> bool {
        if let Some(join) = self.0.get(channel_id) {
            let same = join.raid_id == raid_id;

            if same && (join.joined || now.duration_since(join.tried_at) < RAID_JOIN_RETRY) {
                return false;
            }
        }

        self.0.insert(
            channel_id.to_owned(),
            RaidJoin {
                raid_id: raid_id.to_owned(),
                joined: false,
                tried_at: now,
            },
        );

        true
    }

    pub fn joined(&mut self, channel_id: &str, raid_id: &str) {
        if let Some(join) = self.0.get_mut(channel_id) {
            if join.raid_id == raid_id {
                join.joined = true;
            }
        }
    }
}

// ! What an account wants told of one channel. Twitch opens raids and moments on a live channel
// only; a prediction can open before the stream.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChannelNeeds {
    pub channel_id: String,
    pub watched: bool,
    pub live: bool,
    pub raids: bool,
    pub moments: bool,
    pub predictions: bool,
}

pub(super) fn is_own(topic: &str) -> bool {
    topic
        .split('.')
        .next()
        .is_some_and(|kind| OWN_TOPICS.contains(&kind))
}

fn while_live(topic: &str) -> bool {
    topic.starts_with("raid.") || topic.starts_with("community-moments-channel-v1.")
}

fn start_topic(channel_id: &str) -> String {
    format!("video-playback-by-id.{channel_id}")
}

impl ChannelNeeds {
    fn on_air(&self) -> bool {
        self.watched || self.live
    }

    fn prediction_topic(&self) -> Option<String> {
        self.predictions
            .then(|| format!("predictions-channel-v1.{}", self.channel_id))
    }

    fn topics(&self) -> impl Iterator<Item = String> {
        let id = &self.channel_id;

        [
            Some(start_topic(id)),
            (self.raids && self.on_air()).then(|| format!("raid.{id}")),
            (self.moments && self.on_air()).then(|| format!("community-moments-channel-v1.{id}")),
            self.prediction_topic(),
        ]
        .into_iter()
        .flatten()
    }
}

// ! The topics an account follows, the most useful first, cut where its sockets are full: the
// account's own, all of a watched channel's, all of a live one's, the first others' starts and
// predictions, then the rest's starts and last their predictions.
pub fn topics_for(user_id: &str, channels: &[ChannelNeeds]) -> Vec<String> {
    let own = OWN_TOPICS.map(|topic| format!("{topic}.{user_id}"));
    let (first, rest) = channels.split_at(channels.len().min(FIRST_CHANNELS));
    let start = |channel: &ChannelNeeds| start_topic(&channel.channel_id);
    let mut known = HashSet::new();

    own.into_iter()
        .chain(
            channels
                .iter()
                .filter(|channel| channel.watched)
                .flat_map(ChannelNeeds::topics),
        )
        .chain(
            channels
                .iter()
                .filter(|channel| channel.live)
                .flat_map(ChannelNeeds::topics),
        )
        .chain(first.iter().flat_map(ChannelNeeds::topics))
        .chain(rest.iter().map(start))
        .chain(rest.iter().filter_map(ChannelNeeds::prediction_topic))
        .filter(|topic| known.insert(topic.clone()))
        .take(TOPICS_MAX)
        .collect()
}

// ! The channels that get live updates by `followed`: every topic of one on the air, the start of
// another.
pub fn served(channels: &[ChannelNeeds], followed: impl Fn(&String) -> bool) -> HashSet<String> {
    channels
        .iter()
        .filter(|channel| {
            if channel.on_air() {
                channel.topics().all(|topic| followed(&topic))
            } else {
                followed(&start_topic(&channel.channel_id))
            }
        })
        .map(|channel| channel.channel_id.clone())
        .collect()
}

#[derive(Debug, Default)]
struct Held {
    open: bool,
    topics: HashSet<String>,
}

// ! One shard's socket: whether it is open, and the topics Twitch confirmed on it.
#[derive(Debug, Clone, Default)]
pub(super) struct HeldTopics(Arc<Mutex<Held>>);

impl HeldTopics {
    pub(super) fn opened(&self) {
        locked(&self.0).open = true;
    }

    pub(super) fn closed(&self) {
        *locked(&self.0) = Held::default();
    }

    pub(super) fn add(&self, topics: impl IntoIterator<Item = String>) {
        locked(&self.0).topics.extend(topics);
    }

    pub(super) fn remove(&self, topic: &str) {
        locked(&self.0).topics.remove(topic);
    }

    fn has(&self, topic: &str) -> bool {
        locked(&self.0).topics.contains(topic)
    }

    fn is_open(&self) -> bool {
        locked(&self.0).open
    }
}

struct Shard {
    wanted: watch::Sender<BTreeSet<String>>,
    held: HeldTopics,
    asked_at: HashMap<String, Instant>,
}

impl Shard {
    fn connected(&self) -> bool {
        self.held.is_open()
    }
}

// ! Twitch's pubsub topics, carried by Hermes or, for a shard Hermes failed, by the legacy PubSub.
pub struct PubSub {
    shards: Vec<Shard>,
    cancel: CancellationToken,
    tasks: JoinSet<()>,
}

impl PubSub {
    pub fn start(
        client: TwitchClient,
        events: mpsc::Sender<PubSubEvent>,
        cancel: CancellationToken,
    ) -> Self {
        let mut tasks = JoinSet::new();
        let shards = (0..SHARDS)
            .map(|_| {
                let (wanted, receive) = watch::channel(BTreeSet::new());
                let held = HeldTopics::default();

                tasks.spawn(keep_open(
                    client.clone(),
                    receive,
                    cancel.clone(),
                    ShardSession::new(&client.login, events.clone(), held.clone()),
                ));

                Shard {
                    wanted,
                    held,
                    asked_at: HashMap::new(),
                }
            })
            .collect();

        Self {
            shards,
            cancel,
            tasks,
        }
    }

    // ! Whether Twitch would tell now that the channel starts or stops.
    pub fn hears(&self, channel_id: &str) -> bool {
        let topic = start_topic(channel_id);

        self.shards.iter().any(|shard| shard.held.has(&topic))
    }

    // ! Whether Twitch sends the topic's messages, one just asked for on an open socket included.
    pub fn follows(&self, topic: &str) -> bool {
        self.shards.iter().any(|shard| {
            shard.held.has(topic)
                || (shard.connected()
                    && shard
                        .asked_at
                        .get(topic)
                        .is_some_and(|at| at.elapsed() < CONFIRMED_WITHIN))
        })
    }

    pub fn any_connected(&self) -> bool {
        self.shards.iter().any(Shard::connected)
    }

    pub fn connected(&self) -> bool {
        self.shards
            .iter()
            .all(|shard| shard.wanted.borrow().is_empty() || shard.connected())
    }

    // ! At most `TOPICS_MAX`. A topic stays on its socket: one coming or going never moves the
    // others. A new one fills the first socket with room, so an account opens no more of them than
    // it needs; what comes and goes with each stream finds some room kept beside the rest.
    pub fn set_topics(&mut self, topics: Vec<String>) {
        let mut desired: Vec<BTreeSet<String>> = vec![BTreeSet::new(); self.shards.len()];
        let mut new = Vec::new();

        for topic in topics {
            let held_by = self
                .shards
                .iter()
                .position(|shard| shard.wanted.borrow().contains(&topic));

            match held_by {
                Some(shard) => {
                    desired[shard].insert(topic);
                }
                None => new.push(topic),
            }
        }

        let now = Instant::now();

        for topic in new {
            let free = |topics: &BTreeSet<String>| topics.len() < TOPICS_PER_SOCKET;
            let roomy = |topics: &BTreeSet<String>| {
                let lasting = topics.iter().filter(|topic| !while_live(topic)).count();

                free(topics) && (while_live(&topic) || lasting < LASTING_PER_SOCKET)
            };
            let place = desired
                .iter()
                .position(roomy)
                .or_else(|| desired.iter().position(free));

            if let Some(place) = place {
                self.shards[place].asked_at.insert(topic.clone(), now);
                desired[place].insert(topic);
            }
        }

        for (shard, desired) in self.shards.iter_mut().zip(desired) {
            shard.asked_at.retain(|topic, _| desired.contains(topic));
            shard.wanted.send_if_modified(|current| {
                if *current == desired {
                    false
                } else {
                    *current = desired;
                    true
                }
            });
        }
    }

    pub async fn close(&mut self) {
        self.cancel.cancel();

        while self.tasks.join_next().await.is_some() {}
    }
}

pub(super) struct PubSubSession {
    events: mpsc::Sender<PubSubEvent>,
    held: HeldTopics,
}

impl PubSubSession {
    pub(super) fn new(events: mpsc::Sender<PubSubEvent>, held: HeldTopics) -> Self {
        Self { events, held }
    }
}

// ! Topics asked a few at a time, the account's own first and the stream starts, which a read of
// the channel also tells, last.
#[derive(Default)]
pub(super) struct Asking {
    pub(super) next_at: Option<Instant>,
    pub(super) all_asked: bool,
}

impl Asking {
    pub(super) fn next(&mut self, mut missing: Vec<String>) -> Vec<String> {
        let now = Instant::now();

        if self.next_at.is_some_and(|at| at > now) {
            self.all_asked = missing.is_empty();

            return Vec::new();
        }

        self.all_asked = missing.len() <= SUBSCRIBE_AT_ONCE;
        self.next_at = (!missing.is_empty()).then(|| now + SUBSCRIBE_PACE);
        missing.sort_by_key(|topic| (!is_own(topic), topic.starts_with("video-playback-by-id.")));
        missing.truncate(SUBSCRIBE_AT_ONCE);

        missing
    }
}

impl SocketSession for PubSubSession {
    fn place(&mut self) -> &'static SocketPlace {
        &PLACE
    }

    async fn run(
        &mut self,
        client: &TwitchClient,
        socket: &mut Socket,
        desired: &mut watch::Receiver<BTreeSet<String>>,
        reconnected: bool,
    ) -> Result<()> {
        connection(
            client,
            socket,
            desired,
            &self.events,
            &self.held,
            reconnected,
        )
        .await
    }

    async fn refused(&mut self, _client: &TwitchClient) -> Duration {
        let _ = self.events.send(PubSubEvent::Unauthorized).await;

        UNAUTHORIZED_PAUSE
    }
}

async fn send(socket: &mut Socket, value: Value) -> Result<()> {
    send_text(socket, &PLACE, value.to_string()).await
}

async fn listen(
    socket: &mut Socket,
    verb: &'static str,
    topics: Vec<String>,
    per_message: usize,
    token: &str,
    pending: &mut HashMap<String, (&'static str, Vec<String>)>,
) -> Result<()> {
    for chunk in topics.chunks(per_message) {
        let nonce = random_hex(16);

        send(
            socket,
            json!({"type": verb, "nonce": nonce, "data": {"topics": chunk, "auth_token": token}}),
        )
        .await?;
        pending.insert(nonce, (verb, chunk.to_vec()));
    }

    Ok(())
}

async fn connection(
    client: &TwitchClient,
    socket: &mut Socket,
    desired: &mut watch::Receiver<BTreeSet<String>>,
    events: &mpsc::Sender<PubSubEvent>,
    held: &HeldTopics,
    reconnected: bool,
) -> Result<()> {
    let token = client.token().await;
    let mut subscribed: BTreeSet<String> = BTreeSet::new();
    let mut refused: BTreeSet<String> = BTreeSet::new();
    let mut retrying: BTreeSet<String> = BTreeSet::new();
    let mut retry_at: Option<Instant> = None;
    let mut pending: HashMap<String, (&'static str, Vec<String>)> = HashMap::new();
    let mut heartbeat = Heartbeat::new(&PLACE, PING_INTERVAL, Instant::now());
    let mut announce = reconnected;
    let mut asking = Asking::default();

    held.opened();

    loop {
        if retry_at.is_some_and(|at| at <= Instant::now()) {
            retrying = std::mem::take(&mut refused);
            retry_at = None;
        }

        let wanted = desired.borrow().clone();
        let missing: Vec<String> = wanted
            .difference(&subscribed)
            .filter(|topic| !refused.contains(*topic))
            .cloned()
            .collect();
        let to_add = asking.next(missing);
        let to_remove: Vec<String> = subscribed.difference(&wanted).cloned().collect();

        refused.retain(|topic| wanted.contains(topic));

        // ! Out before in: the socket never holds more than its 50 topics.
        if !to_remove.is_empty() {
            listen(
                socket,
                "UNLISTEN",
                to_remove.clone(),
                10,
                &token,
                &mut pending,
            )
            .await?;

            for topic in to_remove {
                subscribed.remove(&topic);
                held.remove(&topic);
            }
        }

        if !to_add.is_empty() {
            // ! Twitch refuses a whole message for one bad topic: a refused topic is asked alone, or it would hold back the others for good.
            let (alone, grouped): (Vec<String>, Vec<String>) = to_add
                .iter()
                .cloned()
                .partition(|topic| retrying.contains(topic));

            listen(socket, "LISTEN", grouped, 10, &token, &mut pending).await?;
            listen(socket, "LISTEN", alone, 1, &token, &mut pending).await?;
            for topic in &to_add {
                retrying.remove(topic);
            }

            subscribed.extend(to_add);
        }

        if announce && asking.all_asked {
            announce = false;
            if events.send(PubSubEvent::Reconnected).await.is_err() {
                return Ok(());
            }
        }

        if subscribed.is_empty() && refused.is_empty() {
            return Ok(());
        }

        tokio::select! { biased;
            changed = desired.changed() => {
                if changed.is_err() { return Ok(()); }
            }
            _ = sleep_until_some(retry_at) => {}
            _ = sleep_until_some(asking.next_at) => {}
            beat = heartbeat.due() => {
                beat?;
                send(socket, json!({"type": "PING"})).await?;
                heartbeat.pinged();
            }
            message = socket.next() => {
                let Some(payload) = text_frame(socket, &PLACE, message).await? else { continue };
                let value: Value = match serde_json::from_str(&payload) { Ok(v) => v, Err(_) => continue };

                match value["type"].as_str().unwrap_or("") {
                    "PONG" => heartbeat.ponged(),
                    "RECONNECT" => return Err(Error::Network("pubsub asked to reconnect".into())),
                    "RESPONSE" => {
                        let (verb, asked) = value["nonce"].as_str().and_then(|nonce| pending.remove(nonce)).unwrap_or_default();

                        match value["error"].as_str().unwrap_or("") {
                            "" if verb == "LISTEN" => {
                                held.add(asked.into_iter().filter(|topic| subscribed.contains(topic)));
                            }
                            "" => {}
                            "ERR_BADAUTH" => return Err(Error::Unauthorized),
                            other => {
                                tracing::warn!(
                                    account = %client.login,
                                    error = other,
                                    topics = %topic_kinds(&asked),
                                    "PubSub {verb} refused"
                                );

                                if verb == "LISTEN" {
                                    // ! One bad topic refuses its whole message: only a topic asked alone is known refused.
                                    if let [topic] = asked.as_slice() {
                                        tell_refused(events, topic, other).await;
                                    }

                                    for topic in asked {
                                        subscribed.remove(&topic);
                                        refused.insert(topic);
                                    }

                                    retry_at.get_or_insert(Instant::now() + LISTEN_RETRY);
                                }
                            }
                        }
                    }
                    "MESSAGE" => {
                        tracing::debug!(
                            account = %client.login,
                            topic = value["data"]["topic"].as_str().and_then(|topic| topic.split('.').next()).unwrap_or_default(),
                            "notification over PubSub"
                        );

                        if let Some(event) = parse_message(&value["data"]) {
                            if events.send(event).await.is_err() { return Ok(()); }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

pub(super) fn topic_update(topic: &str) -> Option<LiveUpdate> {
    Some(match topic.split('.').next()? {
        "video-playback-by-id" => LiveUpdate::Starts,
        "raid" => LiveUpdate::Raids,
        "community-moments-channel-v1" => LiveUpdate::Moments,
        "predictions-channel-v1" | "predictions-user-v1" => LiveUpdate::Predictions,
        "community-points-user-v1" => LiveUpdate::Points,
        "user-drop-events" => LiveUpdate::Drops,
        "viewer-milestones" => LiveUpdate::Streaks,
        _ => return None,
    })
}

pub(super) async fn tell_refused(events: &mpsc::Sender<PubSubEvent>, topic: &str, code: &str) {
    if let Some(update) = topic_update(topic) {
        let _ = events
            .send(PubSubEvent::TopicRefused {
                update,
                code: code.to_owned(),
            })
            .await;
    }
}

pub(super) fn topic_kinds(topics: &[String]) -> String {
    topics
        .iter()
        .filter_map(|topic| topic.split('.').next())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(",")
}

fn topic_channel(topic: &str) -> Option<String> {
    topic
        .rsplit('.')
        .next()
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

pub fn parse_message(data: &Value) -> Option<PubSubEvent> {
    parse_event(data["topic"].as_str()?, data["message"].as_str()?)
}

pub(super) fn parse_event(topic: &str, message: &str) -> Option<PubSubEvent> {
    let message: Value = serde_json::from_str(message).ok()?;
    let kind = message["type"].as_str().unwrap_or("");
    let body = &message["data"];
    let prefix = topic.split('.').next().unwrap_or("");

    match prefix {
        "video-playback-by-id" => {
            let channel_id = topic_channel(topic)?;

            match kind {
                "stream-up" => Some(PubSubEvent::StreamUp { channel_id }),
                "stream-down" => Some(PubSubEvent::StreamDown { channel_id }),
                "viewcount" => Some(PubSubEvent::ViewCount {
                    channel_id,
                    viewers: message["viewers"].as_u64()?,
                }),
                _ => None,
            }
        }
        "community-points-user-v1" => match kind {
            "points-earned" => Some(PubSubEvent::PointsEarned {
                channel_id: text(&body["channel_id"])?,
                earned: body["point_gain"]["total_points"].as_i64()?,
                balance: body["balance"]["balance"].as_i64(),
                reason: text(&body["point_gain"]["reason_code"]).unwrap_or_default(),
            }),
            "points-spent" => Some(PubSubEvent::PointsSpent {
                channel_id: text(&body["balance"]["channel_id"])?,
                balance: body["balance"]["balance"].as_i64()?,
            }),
            "claim-available" => Some(PubSubEvent::ClaimAvailable {
                channel_id: text(&body["claim"]["channel_id"])?,
                claim_id: text(&body["claim"]["id"])?,
                points: body["claim"]["point_gain"]["total_points"].as_i64(),
            }),
            _ => None,
        },
        "raid" => {
            if kind != "raid_update_v2" && kind != "raid_update" {
                return None;
            }

            let raid = &message["raid"];

            Some(PubSubEvent::Raid {
                channel_id: topic_channel(topic)?,
                raid_id: text(&raid["id"])?,
                target_login: text(&raid["target_login"]).unwrap_or_default(),
            })
        }
        "community-moments-channel-v1" => {
            if kind != "active" {
                return None;
            }

            Some(PubSubEvent::Moment {
                channel_id: topic_channel(topic)?,
                moment_id: text(&body["moment_id"])?,
            })
        }
        "predictions-channel-v1" => {
            let event = parse_prediction(&body["event"], &topic_channel(topic)?)?;

            match kind {
                "event-created" => Some(PubSubEvent::PredictionCreated(event)),
                "event-updated" => Some(PubSubEvent::PredictionUpdated(event)),
                _ => None,
            }
        }
        "predictions-user-v1" => {
            let prediction = &body["prediction"];

            match kind {
                "prediction-made" => Some(PubSubEvent::PredictionMade {
                    event_id: text(&prediction["event_id"])?,
                    outcome_id: text(&prediction["outcome_id"])?,
                    points: prediction["points"].as_i64().unwrap_or(0),
                    channel_id: text(&prediction["channel_id"]),
                }),
                "prediction-result" => Some(PubSubEvent::PredictionResult {
                    event_id: text(&prediction["event_id"])?,
                    result: text(&prediction["result"]["type"]).unwrap_or_default(),
                    points_won: prediction["result"]["points_won"].as_i64().unwrap_or(0),
                    channel_id: text(&prediction["channel_id"]),
                }),
                _ => None,
            }
        }
        "user-drop-events" => match kind {
            "drop-progress" => Some(PubSubEvent::DropProgress {
                drop_id: text(&body["drop_id"])?,
                current_minutes: saturated(body["current_progress_min"].as_u64().unwrap_or(0)),
                required_minutes: saturated(body["required_progress_min"].as_u64().unwrap_or(0)),
                channel_id: text(&body["channel_id"]),
            }),
            "drop-claim" => Some(PubSubEvent::DropClaim {
                drop_id: text(&body["drop_id"])?,
                instance_id: text(&body["drop_instance_id"])?,
            }),
            _ => None,
        },
        "viewer-milestones" => {
            if kind != "streak-recovered" {
                return None;
            }

            Some(PubSubEvent::StreakRecovered {
                channel_id: text(&body["channel_id"]).unwrap_or_default(),
            })
        }
        _ => None,
    }
}

fn parse_prediction(event: &Value, channel_id: &str) -> Option<PredictionEvent> {
    let outcomes = event["outcomes"]
        .as_array()?
        .iter()
        .filter_map(|o| {
            let top_bets = || {
                o["top_predictors"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p["points"].as_i64())
            };

            Some(PredictionOutcome {
                id: text(&o["id"])?,
                title: text(&o["title"]).unwrap_or_default(),
                color: text(&o["color"]).unwrap_or_default(),
                total_users: o["total_users"].as_i64().unwrap_or(0),
                total_points: o["total_points"].as_i64().unwrap_or(0),
                top_points: top_bets().max().unwrap_or(0),
                top_sum: top_bets().sum(),
                percentage_users: 0.0,
                odds: 0.0,
                odds_percentage: 0.0,
            })
        })
        .collect();
    let time = |key: &str| text(&event[key]).and_then(|v| v.parse::<Timestamp>().ok());
    let mut prediction = PredictionEvent {
        id: text(&event["id"])?,
        channel_id: text(&event["channel_id"]).unwrap_or_else(|| channel_id.to_owned()),
        title: text(&event["title"]).unwrap_or_default(),
        status: text(&event["status"]).unwrap_or_default(),
        created_at: time("created_at").unwrap_or_else(Timestamp::now),
        window_seconds: event["prediction_window_seconds"]
            .as_i64()
            .unwrap_or(0)
            .clamp(0, PREDICTION_WINDOW_MAX_SECONDS),
        outcomes,
        locked_at: time("locked_at"),
        ended_at: time("ended_at"),
        winning_outcome_id: text(&event["winning_outcome_id"]),
    };

    prediction.update_outcomes();

    Some(prediction)
}
