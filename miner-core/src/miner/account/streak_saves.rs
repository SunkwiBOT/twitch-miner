use super::*;

use serde::{Deserialize, Serialize};

use crate::domain::StreakSave;
use crate::twitch::recordings::{Recording, RecordingKind};
use miner_kit::ids::random_hex;

// ! A streak of one stream is over with the stream missed.
const STREAK_MIN: u32 = 2;
const RETRY_GAP: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);
const TRIES_MAX: u32 = 2;
// ! How long after the watch Twitch is asked whether the stream still counts as missed: its answer
// follows by a few seconds, sometimes more.
const CHECKS: [Duration; 2] = [Duration::from_secs(30), Duration::from_secs(3 * 60)];
// ! Kept free before the end of the 24 hours, for Twitch to take the watch.
const SPARE: jiff::SignedDuration = jiff::SignedDuration::from_secs(30);
const FORGOTTEN_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_hours(72);

pub(crate) fn store_key(account_id: &str) -> String {
    format!("streak_saves:{account_id}")
}

// ! Kept over restarts: a restart gives a missed stream no more tries.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct StreakSaves {
    // ! By channel id.
    pub(super) channels: HashMap<String, ChannelSave>,
    #[serde(skip)]
    watch: Option<RecordingWatch>,
    // ! The channel whose streak was last told as saved: Twitch may announce it itself afterwards.
    #[serde(skip)]
    told: Option<(String, Timestamp)>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ChannelSave {
    // ! The streak's length while it is at risk.
    count: u32,
    pub(super) missed: Vec<MissedStream>,
    seen_at: Timestamp,
    // ! The end of the 24 hours, as Twitch last gave it: no answer read later says « saved ».
    pub(super) expires_at: Option<Timestamp>,
    pub(super) tried_at: Option<Timestamp>,
    pub(super) watched: Option<Watched>,
    hindrance: Option<StreakSave>,
    // ! The journal told how it ended: nothing more is tried for these streams.
    settled: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(super) struct Watched {
    kind: RecordingKind,
    at: Timestamp,
    // ! The channel was live since: one more stream may come from that one.
    live_since: bool,
}

impl ChannelSave {
    fn over(&self, now: Timestamp) -> bool {
        self.expires_at.is_some_and(|expires| expires <= now)
    }

    // ! What saved a streak Twitch now gives as `count` streams long, one more once it counts the
    // stream just made up for.
    fn saved_by(
        &self,
        playing: Option<RecordingKind>,
        count: Option<u32>,
        now: Timestamp,
    ) -> Option<RecordingKind> {
        if self.over(now) || count.is_some_and(|count| count < self.count) {
            return None;
        }

        playing.or_else(|| {
            self.watched
                .filter(|watched| {
                    now.duration_since(watched.at) < RETRY_GAP
                        && (count == Some(self.count) || !watched.live_since)
                })
                .map(|watched| watched.kind)
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct MissedStream {
    broadcasts: Vec<String>,
    // ! The clips and the replay already watched for it.
    pub(super) watched: Vec<String>,
}

impl MissedStream {
    fn is(&self, broadcasts: &[String]) -> bool {
        self.broadcasts.iter().any(|id| broadcasts.contains(id))
    }

    fn tries_left(&self) -> bool {
        (self.watched.len() as u32) < TRIES_MAX
    }

    // ! A clip first, the other kind for a second try.
    fn best<'a>(
        &self,
        recordings: &'a [Recording],
        left: Option<jiff::SignedDuration>,
    ) -> std::result::Result<&'a Recording, StreakSave> {
        let of_stream = || {
            recordings
                .iter()
                .filter(|recording| self.broadcasts.contains(&recording.broadcast_id))
        };
        let replay = of_stream().find(|recording| recording.kind == RecordingKind::Replay);
        let mut watchable = of_stream()
            .filter(|recording| recording.long_enough() && !recording.restricted)
            .peekable();

        if watchable.peek().is_none() {
            return Err(match replay {
                Some(replay) if replay.restricted => StreakSave::SubscribersOnly,
                Some(_) => StreakSave::ReplayTooShort,
                None => StreakSave::NoRecording,
            });
        }

        watchable
            .filter(|recording| {
                left.is_none_or(|left| {
                    left >= SPARE
                        + jiff::SignedDuration::from_secs(i64::from(recording.watch_seconds()))
                })
            })
            .min_by_key(|recording| {
                (
                    self.watched.contains(&recording.id),
                    (recording.kind == RecordingKind::Replay) == self.watched.is_empty(),
                )
            })
            .ok_or(StreakSave::NoTime)
    }
}

#[derive(Debug)]
enum WatchStage {
    // ! The report sent next.
    Playing(usize),
    Checking(usize),
}

#[derive(Debug)]
struct RecordingWatch {
    channel: Channel,
    broadcasts: Vec<String>,
    recording: Recording,
    beacon: Url,
    session: String,
    stage: WatchStage,
    // ! When it started, then when it ended.
    since: tokio::time::Instant,
}

impl RecordingWatch {
    fn next_at(&self) -> tokio::time::Instant {
        self.since
            + match self.stage {
                WatchStage::Playing(step) => Duration::from_secs(self.recording.reports()[step].0),
                WatchStage::Checking(step) => CHECKS[step],
            }
    }

    fn playing(&self) -> bool {
        matches!(self.stage, WatchStage::Playing(_))
    }

    // ! The next step is dated from this one when it came late (a held loop, a machine that slept):
    // the steps missed are never all due at once.
    fn next_stage(&mut self, now: tokio::time::Instant, after: Duration, stage: WatchStage) {
        self.since = self.since.max(now - after);
        self.stage = stage;
    }
}

impl StreakSaves {
    pub(super) fn next_at(&self) -> Option<tokio::time::Instant> {
        self.watch.as_ref().map(RecordingWatch::next_at)
    }

    fn playing_on(&self, channel_id: &str) -> Option<RecordingKind> {
        self.watch
            .as_ref()
            .filter(|watch| watch.playing() && watch.channel.id == channel_id)
            .map(|watch| watch.recording.kind)
    }

    fn hinder(&mut self, channel_id: &str, hindrance: StreakSave) {
        if let Some(save) = self.channels.get_mut(channel_id) {
            save.hindrance = Some(hindrance);
        }
    }

    // ! An account paused, or an app closed, waits for no place: a streak lost meanwhile is not lost
    // for want of one.
    pub(super) fn wait_no_more(&mut self) {
        for save in self.channels.values_mut() {
            if save.hindrance == Some(StreakSave::WaitingPlace) {
                save.hindrance = None;
            }
        }
    }
}

fn saved_by(kind: RecordingKind) -> StreakSave {
    match kind {
        RecordingKind::Clip => StreakSave::Clip,
        RecordingKind::Replay => StreakSave::Replay,
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! The channel whose streak can be saved now, or what keeps it from being saved: nothing to
    // tell where there is no missed stream, and where watching it live is what saves it.
    fn streak_at_stake(
        &self,
        streamer: &StreamerSettings,
        now: Timestamp,
    ) -> std::result::Result<&Channel, Option<StreakSave>> {
        let streak = self
            .streamer_points
            .get(&streamer.login)
            .and_then(|points| points.streak.as_ref())
            .filter(|streak| !streak.missed.is_empty())
            .ok_or(None)?;
        let channel = self
            .streamer_channels
            .get(&streamer.login)
            .filter(|channel| channel.id != self.id && !self.banned_from(&channel.id))
            .ok_or(None)?;

        if !self.effectively_mining()
            || !self.settings.farms_points()
            || self.status == AccountStatus::LoginRequired
            || self.streak_goal_acts(streamer)
        {
            return Err(None);
        }

        // ! Farmed as one turned off, but by the exclusion, not by the user's switch.
        if self.excluded_on.contains_key(&streamer.login) {
            return Err(Some(StreakSave::Excluded));
        }

        if !streamer.enabled {
            return Err(None);
        }

        if !streamer.watch_streak || !streamer.save_streak {
            return Err(Some(StreakSave::Off));
        }

        if streak.count < STREAK_MIN {
            return Err(Some(StreakSave::TooShort));
        }

        if scheduler::points_pause(&self.settings, &[], channel, None, now).is_some() {
            return Err(Some(StreakSave::Excluded));
        }

        if channel.live {
            return Err(None);
        }

        Ok(channel)
    }

    pub(super) fn streak_save(
        &self,
        streamer: &StreamerSettings,
        now: Timestamp,
    ) -> Option<StreakSave> {
        let channel = match self.streak_at_stake(streamer, now) {
            Ok(channel) => channel,
            Err(hindrance) => return hindrance,
        };

        if let Some(kind) = self.streak_saves.playing_on(&channel.id) {
            return Some(saved_by(kind));
        }

        self.streak_saves
            .channels
            .get(&channel.id)
            .filter(|save| !save.settled || save.hindrance.is_some())
            .map(|save| save.hindrance.unwrap_or(StreakSave::WaitingPlace))
    }

    // ! Whether a recording takes one of the sessions Twitch pays is not known: it only ever gets
    // one nothing reports on. A Drop watched for its video alone takes none, and the third place of
    // a Drop beside two channels is not one more session.
    fn place_is_free(&self) -> bool {
        let sessions = self
            .slots
            .iter()
            .filter(|slot| slot.signals.beacon())
            .count();

        sessions < self.settings.slots()
    }

    // ! The account still farms the channel's points and wants its streak saved.
    fn streak_is_wanted(&self, channel: &Channel, now: Timestamp) -> bool {
        self.effectively_mining()
            && self.settings.farms_points()
            && self
                .settings
                .channel_points
                .streamers
                .iter()
                .any(|streamer| {
                    streamer.login == channel.login
                        && streamer.enabled
                        && streamer.watch_streak
                        && streamer.save_streak
                })
            && scheduler::points_pause(&self.settings, &[], channel, None, now).is_none()
    }

    // ! What Twitch just answered on the streaks of these channels.
    pub(super) fn follow_missed_streams(&mut self, logins: &[String]) {
        self.note_live_since();

        let now = self.context.clock.corrected_now();
        let mut ended: Vec<(Channel, u32, StreakSave)> = Vec::new();
        let mut saved: Vec<(String, String, u32, RecordingKind)> = Vec::new();
        let known = self.streak_saves.channels.len();

        for login in logins {
            let (Some(channel), Some(streak)) = (
                self.streamer_channels.get(login),
                self.streamer_points
                    .get(login)
                    .and_then(|points| points.streak.as_ref()),
            ) else {
                continue;
            };

            if streak.missed.is_empty() {
                let playing = self.streak_saves.playing_on(&channel.id);
                let Some(save) = self.streak_saves.channels.get(&channel.id) else {
                    continue;
                };

                // ! Past the 24 hours, only a shorter streak says how it ended.
                if !save.settled && save.over(now) && streak.count >= save.count {
                    continue;
                }

                if !save.settled {
                    if let Some(kind) = save.saved_by(playing, Some(streak.count), now) {
                        saved.push((login.clone(), channel.id.clone(), streak.count, kind));
                    } else if let Some(hindrance) =
                        save.hindrance.filter(|_| streak.count < save.count)
                    {
                        // ! None: never looked at by this account, it is not its business.
                        ended.push((channel.clone(), save.count, hindrance));
                    }
                }

                self.streak_saves.channels.remove(&channel.id);

                continue;
            }

            let save = self
                .streak_saves
                .channels
                .entry(channel.id.clone())
                .or_insert_with(|| ChannelSave {
                    count: streak.count,
                    missed: Vec::new(),
                    seen_at: now,
                    expires_at: None,
                    tried_at: None,
                    watched: None,
                    hindrance: None,
                    settled: false,
                });

            save.count = streak.count;
            save.seen_at = now;
            save.expires_at = streak.expires_at;
            save.missed
                .retain(|known| streak.missed.iter().any(|stream| known.is(stream)));

            for stream in &streak.missed {
                match save.missed.iter_mut().find(|known| known.is(stream)) {
                    Some(known) => known.broadcasts.clone_from(stream),
                    None => {
                        save.missed.push(MissedStream {
                            broadcasts: stream.clone(),
                            watched: Vec::new(),
                        });
                        save.hindrance = None;
                        save.settled = false;
                    }
                }
            }
        }

        self.streak_saves
            .channels
            .retain(|_, save| now.duration_since(save.seen_at) < FORGOTTEN_AFTER);

        if known > 0 || !self.streak_saves.channels.is_empty() {
            self.store_streak_saves();
        }

        for (channel, count, hindrance) in ended {
            let hindrance = match hindrance {
                StreakSave::WaitingPlace => StreakSave::NoPlace,
                other => other,
            };

            // ! Turned off or excluded meanwhile: the user knows.
            if self.streak_is_wanted(&channel, now) {
                self.tell_streak_unsaved(&channel.login, count, hindrance);
            }
        }

        for (login, channel_id, count, kind) in saved {
            self.tell_streak_saved(&login, &channel_id, count, kind);
        }
    }

    fn store_streak_saves(&self) {
        let stored = serde_json::to_string(&self.streak_saves)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the tries to save watch streaks could not be stored");
        }
    }

    // ! The channels whose turn it is to be tried, the streak that ends soonest first.
    fn streaks_to_save(&self, now: Timestamp) -> Vec<(Channel, Option<jiff::SignedDuration>)> {
        let mut due: Vec<(Channel, Option<jiff::SignedDuration>)> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter_map(|streamer| {
                let channel = self.streak_at_stake(streamer, now).ok()?;
                let save = self.streak_saves.channels.get(&channel.id)?;
                let left = self
                    .streamer_points
                    .get(&streamer.login)?
                    .streak
                    .as_ref()?
                    .expires_at
                    .map(|expires| expires.duration_since(now));

                (!save.settled
                    && save
                        .tried_at
                        .is_none_or(|at| now.duration_since(at) >= RETRY_GAP)
                    && save.missed.iter().any(MissedStream::tries_left)
                    && left.is_none_or(|left| left.is_positive()))
                .then(|| (channel.clone(), left))
            })
            .collect();

        due.sort_by_key(|(_, left)| left.unwrap_or(jiff::SignedDuration::MAX));

        due
    }

    fn note_live_since(&mut self) {
        let live: Vec<&str> = self
            .streamer_channels
            .values()
            .filter(|channel| channel.live)
            .map(|channel| channel.id.as_str())
            .collect();

        for (id, save) in &mut self.streak_saves.channels {
            if let Some(watched) = save.watched.as_mut() {
                watched.live_since |= live.contains(&id.as_str());
            }
        }
    }

    pub(super) async fn save_streaks(&mut self) {
        if self.streak_saves.watch.is_some() {
            return;
        }

        let now = self.context.clock.corrected_now();
        let due = self.streaks_to_save(now);

        if !self.place_is_free() {
            for (channel, _) in due {
                if let Some(save) = self.streak_saves.channels.get_mut(&channel.id) {
                    if matches!(save.hindrance, None | Some(StreakSave::Unreachable)) {
                        save.hindrance = Some(StreakSave::WaitingPlace);
                    }
                }
            }

            return;
        }

        let Some((channel, left)) = due.into_iter().next() else {
            return;
        };

        if let Some(save) = self.streak_saves.channels.get_mut(&channel.id) {
            save.tried_at = Some(now);
        }

        self.store_streak_saves();

        let recordings = match self.client.recordings(&channel.id).await {
            Ok(recordings) => recordings,
            Err(Error::Unauthorized) => return self.handle_error(Error::Unauthorized).await,
            Err(error) => {
                tracing::debug!(account = %self.login, channel = %channel.login, %error, "the clips and replays of the missed stream were not read");
                self.streak_saves
                    .hinder(&channel.id, StreakSave::Unreachable);

                return self.store_streak_saves();
            }
        };
        let Some(save) = self.streak_saves.channels.get_mut(&channel.id) else {
            return;
        };
        let Some(stream) = save.missed.iter().find(|stream| stream.tries_left()) else {
            return;
        };

        match stream.best(&recordings, left) {
            Ok(recording) => {
                let broadcasts = stream.broadcasts.clone();

                self.watch_recording(channel, broadcasts, recording.clone())
                    .await;
            }
            Err(hindrance) => {
                tracing::info!(
                    account = %self.login,
                    channel = %channel.login,
                    streak = save.count,
                    missed = ?stream.broadcasts,
                    "watch streak not saved for now: {}",
                    hindrance.describe(),
                );
                save.hindrance = Some(hindrance);
                self.settle_unsaved(&channel, left);
            }
        }
    }

    async fn watch_recording(
        &mut self,
        channel: Channel,
        broadcasts: Vec<String>,
        recording: Recording,
    ) {
        let beacon = match self.client.resolve_beacon(&channel.login).await {
            Ok(beacon) => beacon,
            Err(error) => {
                tracing::debug!(account = %self.login, channel = %channel.login, %error, "no recording watched: beacon lookup failed");
                self.streak_saves
                    .hinder(&channel.id, StreakSave::Unreachable);

                return self.store_streak_saves();
            }
        };

        tracing::info!(
            account = %self.login,
            channel = %channel.login,
            missed = ?broadcasts,
            recording = %recording.id,
            seconds = recording.watch_seconds(),
            watched_beside = self.slots.len(),
            "saving the watch streak with {}",
            saved_by(recording.kind).describe(),
        );

        self.streak_saves.watch = Some(RecordingWatch {
            channel,
            broadcasts,
            recording,
            beacon,
            session: random_hex(16),
            stage: WatchStage::Playing(0),
            since: tokio::time::Instant::now(),
        });
        self.advance_streak_save().await;
    }

    // ! The next step of the recording being watched, once due: `true` when what is shown changed.
    pub(super) async fn advance_streak_save(&mut self) -> bool {
        let now = tokio::time::Instant::now();

        if self.streak_saves.next_at().is_none_or(|at| at > now) {
            return false;
        }

        let Some(mut watch) = self.streak_saves.watch.take() else {
            return false;
        };

        match watch.stage {
            WatchStage::Playing(step) => {
                if let Err(hindrance) = self.recording_may_go_on(&watch.channel.login) {
                    self.recording_left(&watch, hindrance);

                    return true;
                }

                let reports = watch.recording.reports();
                let (at, report) = reports[step];
                let sent = self
                    .client
                    .report_recording(
                        &watch.beacon,
                        &watch.channel,
                        &watch.recording,
                        &watch.session,
                        at,
                        report,
                    )
                    .await;

                if sent != Ok(true) {
                    tracing::info!(account = %self.login, channel = %watch.channel.login, ?report, ?sent, "recording left before its end: Twitch did not take its report");
                    self.streak_saves
                        .hinder(&watch.channel.id, StreakSave::Unreachable);
                    self.store_streak_saves();

                    return true;
                }

                if step + 1 < reports.len() {
                    watch.next_stage(now, Duration::from_secs(at), WatchStage::Playing(step + 1));
                } else {
                    self.recording_watched(&watch);
                    watch.stage = WatchStage::Checking(0);
                    watch.since = tokio::time::Instant::now();
                }

                self.streak_saves.watch = Some(watch);

                step == 0 || step + 1 == reports.len()
            }
            WatchStage::Checking(step) => {
                if !self.streak_is_wanted(&watch.channel, self.context.clock.corrected_now()) {
                    return true;
                }

                let read = self.streak_read_again(&watch).await;

                if read == Some(false) || self.status == AccountStatus::LoginRequired {
                    return true;
                }

                if step + 1 < CHECKS.len() {
                    watch.next_stage(now, CHECKS[step], WatchStage::Checking(step + 1));
                    self.streak_saves.watch = Some(watch);

                    return false;
                }

                self.still_missed(&watch, read.is_some());

                true
            }
        }
    }

    // ! `Err`: what stops the recording, if there is still a streak to save.
    fn recording_may_go_on(&self, login: &str) -> std::result::Result<(), Option<StreakSave>> {
        let streamer = self
            .settings
            .channel_points
            .streamers
            .iter()
            .find(|streamer| streamer.login == login)
            .ok_or(None)?;

        self.streak_at_stake(streamer, self.context.clock.corrected_now())?;

        if self.place_is_free() {
            Ok(())
        } else {
            Err(Some(StreakSave::WaitingPlace))
        }
    }

    fn recording_left(&mut self, watch: &RecordingWatch, hindrance: Option<StreakSave>) {
        tracing::info!(
            account = %self.login,
            channel = %watch.channel.login,
            "recording left before its end: {}",
            hindrance.map_or(
                "nothing to save on the channel any more, or it is live",
                StreakSave::describe,
            ),
        );

        // ! What the settings hold back is read from them, never kept.
        if hindrance == Some(StreakSave::WaitingPlace) {
            self.streak_saves
                .hinder(&watch.channel.id, StreakSave::WaitingPlace);
            self.store_streak_saves();
        }
    }

    // ! Right after a plan, before what it adds reports anything.
    pub(super) fn leave_recording_in_the_way(&mut self) {
        let Some(watch) = self.streak_saves.watch.take_if(|watch| watch.playing()) else {
            return;
        };

        match self.recording_may_go_on(&watch.channel.login) {
            Ok(()) => self.streak_saves.watch = Some(watch),
            Err(hindrance) => self.recording_left(&watch, hindrance),
        }
    }

    fn recording_watched(&mut self, watch: &RecordingWatch) {
        let at = self.context.clock.corrected_now();

        if let Some(save) = self.streak_saves.channels.get_mut(&watch.channel.id) {
            save.watched = Some(Watched {
                kind: watch.recording.kind,
                at,
                live_since: false,
            });
            save.hindrance = Some(StreakSave::StillMissed);

            if let Some(stream) = save
                .missed
                .iter_mut()
                .find(|stream| stream.is(&watch.broadcasts))
            {
                stream.watched.push(watch.recording.id.clone());
            }
        }

        self.store_streak_saves();
    }

    // ! Only Twitch's own count says whether the streak is saved: `Some(true)` while it counts the
    // stream as missed, `None` without an answer.
    async fn streak_read_again(&mut self, watch: &RecordingWatch) -> Option<bool> {
        let login = watch.channel.login.clone();

        match self.client.watch_streak(&login, &watch.channel.id).await {
            Ok(streak) => {
                tracing::info!(
                    account = %self.login,
                    channel = %login,
                    streak = streak.as_ref().map(|streak| streak.count),
                    missed = ?streak.as_ref().map(|streak| &streak.missed),
                    "watch streak read again after the recording",
                );

                if let Some(points) = self.streamer_points.get_mut(&login) {
                    points.streak = streak;
                }

                self.follow_missed_streams(&[login]);
            }
            Err(error) => {
                tracing::debug!(account = %self.login, channel = %login, %error, "watch streak read failed");

                if error == Error::Unauthorized {
                    self.handle_error(error).await;
                }

                return None;
            }
        }

        let settled = self
            .streak_saves
            .channels
            .get(&watch.channel.id)
            .is_none_or(|save| save.settled);
        let missed = self
            .streamer_points
            .get(&watch.channel.login)
            .and_then(|points| points.streak.as_ref())
            .is_some_and(|streak| {
                streak
                    .missed
                    .iter()
                    .flatten()
                    .any(|id| watch.broadcasts.contains(id))
            });

        Some(missed && !settled)
    }

    fn still_missed(&mut self, watch: &RecordingWatch, answered: bool) {
        if !answered {
            return;
        }

        let left = self
            .streamer_points
            .get(&watch.channel.login)
            .and_then(|points| points.streak.as_ref()?.expires_at)
            .map(|expires| expires.duration_since(self.context.clock.corrected_now()));

        self.settle_unsaved(&watch.channel, left);
    }

    // ! Told once nothing more can be tried, however much the streak could still be saved by hand.
    fn settle_unsaved(&mut self, channel: &Channel, left: Option<jiff::SignedDuration>) {
        if let Some(save) = self.streak_saves.channels.get_mut(&channel.id) {
            let over = left.is_some_and(|left| left < RETRY_GAP)
                || !save.missed.iter().any(MissedStream::tries_left);

            if let Some(hindrance) = save.hindrance.filter(|_| over && !save.settled) {
                let count = save.count;

                save.settled = true;
                self.tell_streak_unsaved(&channel.login, count, hindrance);
            }
        }

        self.store_streak_saves();
    }

    // ! Twitch announcing a streak back: `true` when it is the one a recording just saved.
    pub(super) fn streak_saved_as_announced(&mut self, channel_id: &str) -> bool {
        let now = self.context.clock.corrected_now();

        if self
            .streak_saves
            .told
            .as_ref()
            .is_some_and(|(id, at)| id == channel_id && now.duration_since(*at) < RETRY_GAP)
        {
            return true;
        }

        let playing = self.streak_saves.playing_on(channel_id);

        self.streak_saves
            .watch
            .take_if(|watch| watch.channel.id == channel_id);

        let Some(save) = self
            .streak_saves
            .channels
            .get_mut(channel_id)
            .filter(|save| !save.settled)
        else {
            return false;
        };
        let count = save.count;
        let Some(kind) = save.saved_by(playing, None, now) else {
            return false;
        };

        save.settled = true;
        save.hindrance = None;
        self.store_streak_saves();

        let Some(login) = self.channel_login(channel_id) else {
            return false;
        };

        self.tell_streak_saved(&login, channel_id, count, kind);

        true
    }

    fn tell_streak_saved(&mut self, login: &str, channel_id: &str, count: u32, by: RecordingKind) {
        let by = saved_by(by);
        let name = self.channel_name(login);

        self.streak_saves.told = Some((channel_id.to_owned(), self.context.clock.corrected_now()));

        let event = self
            .emit(
                EventKind::StreakRecovered,
                format!(
                    "Watch streak of {count} streams saved on {name} thanks to {}",
                    by.describe()
                ),
            )
            .context(EventContext {
                count: Some(count),
                streak_save: Some(by),
                ..EventContext::channel(login)
            });

        self.publish(event);
    }

    fn tell_streak_unsaved(&mut self, login: &str, count: u32, hindrance: StreakSave) {
        let name = self.channel_name(login);
        let event = self
            .emit(
                EventKind::Info,
                format!(
                    "Watch streak of {count} streams not saved on {name}: {}",
                    hindrance.describe()
                ),
            )
            .context(EventContext {
                count: Some(count),
                streak_save: Some(hindrance),
                miner: Some(MinerKind::Points),
                ..EventContext::channel(login)
            });

        self.publish(event);
    }
}
