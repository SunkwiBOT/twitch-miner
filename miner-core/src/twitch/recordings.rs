use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use url::Url;

use super::operations::Operation;
use super::{spade, text, values, TwitchClient};
use crate::domain::Channel;
use crate::error::{Error, Result};

// ! A replay counts for a missed stream after 5 minutes of it.
const REPLAY_MINUTES: u64 = 5;
// ! Twitch's player reports its first minute of a replay this long after its start, then one a minute.
const FIRST_MINUTE: u64 = 14;
const CLIP_SECONDS: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecordingKind {
    Clip,
    Replay,
}

// ! A clip or the replay of a stream that is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording {
    pub kind: RecordingKind,
    pub id: String,
    pub slug: Option<String>,
    pub broadcast_id: String,
    pub seconds: u32,
    // ! Kept by the channel for its subscribers, which this account is not.
    pub restricted: bool,
}

impl Recording {
    // ! How long it is watched for the stream to count.
    pub fn watch_seconds(&self) -> u32 {
        match self.kind {
            RecordingKind::Clip => CLIP_SECONDS,
            RecordingKind::Replay => (FIRST_MINUTE + REPLAY_MINUTES * 60) as u32,
        }
    }

    pub fn long_enough(&self) -> bool {
        self.seconds >= self.watch_seconds()
    }

    // ! What Twitch's own player reports while it plays, and how many seconds after its start.
    pub fn reports(&self) -> Vec<(u64, PlayerReport)> {
        let mut reports = vec![(0, PlayerReport::Play), (5, PlayerReport::Seconds(5))];

        if self.kind == RecordingKind::Replay {
            reports.extend(
                (0..=REPLAY_MINUTES)
                    .map(|minute| (FIRST_MINUTE + minute * 60, PlayerReport::Minute)),
            );
        }

        reports
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerReport {
    Play,
    Seconds(u32),
    Minute,
}

impl PlayerReport {
    fn event(self) -> &'static str {
        match self {
            Self::Play => "video-play",
            Self::Seconds(_) => "n_second_play",
            Self::Minute => "minute-watched",
        }
    }
}

impl TwitchClient {
    // ! The clips made of the channel's streams in the last day and its latest replays.
    pub async fn recordings(&self, channel_id: &str) -> Result<Vec<Recording>> {
        let response = self
            .gql(
                Operation::MissedStreamRecordings,
                json!({"channelID": channel_id}),
            )
            .await?;
        let user = &response["data"]["user"];

        if !user.is_object() {
            return Err(Error::InvalidResponse(
                "the channel's clips and replays did not come".into(),
            ));
        }

        Ok(parse_recordings(user))
    }

    pub async fn report_recording(
        &self,
        beacon: &Url,
        channel: &Channel,
        recording: &Recording,
        session: &str,
        at: u64,
        report: PlayerReport,
    ) -> Result<bool> {
        let properties = report_properties(&self.user_id, channel, recording, session, at, report);

        spade::send(self, beacon, report.event(), properties).await
    }
}

fn parse_recordings(user: &Value) -> Vec<Recording> {
    let nodes = |list: &'static str| values(&user[list]["edges"]).map(|edge| &edge["node"]);
    let seconds = |value: &Value| value.as_u64().unwrap_or(0).try_into().unwrap_or(u32::MAX);
    let mut found: Vec<Recording> = Vec::new();

    for clip in nodes("recent").chain(nodes("popular")) {
        // ! A clip of no stream (an upload) names no broadcast.
        let (Some(id), Some(slug), Some(broadcast_id)) = (
            text(&clip["id"]),
            text(&clip["slug"]),
            text(&clip["broadcast"]["id"]),
        ) else {
            continue;
        };

        if found.iter().any(|known| known.id == id) {
            continue;
        }

        found.push(Recording {
            kind: RecordingKind::Clip,
            id,
            slug: Some(slug),
            broadcast_id,
            seconds: seconds(&clip["durationSeconds"]),
            restricted: false,
        });
    }

    found.extend(nodes("videos").filter_map(|video| {
        Some(Recording {
            kind: RecordingKind::Replay,
            id: text(&video["id"])?,
            slug: None,
            broadcast_id: text(&video["broadcastIdentifier"]["id"])?,
            seconds: seconds(&video["lengthSeconds"]),
            restricted: video["self"]["isRestricted"].as_bool().unwrap_or(false),
        })
    }));

    found
}

fn report_properties(
    user_id: &str,
    channel: &Channel,
    recording: &Recording,
    session: &str,
    at: u64,
    report: PlayerReport,
) -> Value {
    let (content_mode, vod_type, location, player) = match recording.kind {
        RecordingKind::Clip => ("clip", "clip", "clip_feed", "clips-viewing"),
        RecordingKind::Replay => ("vod", "archive", "vod", "site"),
    };
    let mut properties = json!({
        "channel": channel.login,
        "channel_id": channel.id,
        "client_time": format!("{:.6}", Timestamp::now()),
        "content_mode": content_mode,
        "game": channel.category.as_ref().map_or("", |g| g.name.as_str()),
        "game_id": channel.category.as_ref().map_or("", |g| g.id.as_str()),
        "hidden": false, "is_live": false, "live": false, "location": location,
        "logged_in": true,
        "minutes_logged": u32::from(report == PlayerReport::Minute),
        "muted": false, "platform": "web",
        "play_session_id": session,
        "player": player,
        "user_id": user_id.parse::<u64>().ok(),
        "vod_id": recording.id,
        "vod_timestamp": at,
        "vod_type": vod_type,
    });

    match &recording.slug {
        Some(slug) => properties["clip_slug"] = json!(slug),
        None => properties["vod"] = json!(recording.id),
    }

    match report {
        PlayerReport::Play => {}
        PlayerReport::Seconds(seconds) => properties["seconds_after_play"] = json!(seconds),
        PlayerReport::Minute => properties["seconds_offset"] = json!(at),
    }

    properties
}
