use super::*;

// ! One real minute of Drops progress, accumulated from playback polls that
// returned segments: independent of the beacon timer, which can back off to
// once every 10 minutes while still blocked.
pub(super) const WATCHED_MINUTE: Duration = Duration::from_secs(60);

pub(super) struct ElsewhereRead {
    channel_id: String,
    minutes: u32,
    // ! When its counter last moved: only a moving counter is a watch going on now.
    moved_at: tokio::time::Instant,
}

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) fn next_slot_at(&self) -> Option<tokio::time::Instant> {
        self.slots
            .iter()
            .flat_map(|slot| {
                [
                    slot.signals.beacon().then_some(slot.next_beacon),
                    slot.signals.video().then_some(slot.next_playback),
                ]
            })
            .flatten()
            .chain(self.streak_saves.next_at())
            .min()
    }

    pub(super) async fn pump_slots(&mut self) -> bool {
        let now = tokio::time::Instant::now();
        let mut errors: Vec<Error> = Vec::new();
        let mut timeouts: Vec<Error> = Vec::new();
        let mut minutes = 0u64;

        for index in 0..self.slots.len() {
            if self.slots[index].next_playback <= now {
                let mut progressed = false;
                let mut failed = false;

                if let Some(mut playback) = self.slots[index].playback.take() {
                    match self.client.poll_playback(&mut playback).await {
                        Ok(count) => {
                            progressed = count > 0;
                            self.slots[index].not_found_streak = 0;
                            self.playback_works(index);
                        }
                        Err(Error::Status(status)) if status == StatusCode::NOT_FOUND => {
                            self.slots[index].not_found_streak += 1;

                            // ! A lone 404 can be a passing hiccup of the video, not the
                            // broadcast ending: only a second one in a row ends the watch.
                            if self.slots[index].not_found_streak >= 2 {
                                self.slots[index].channel.live = false;
                            }
                        }
                        Err(Error::Unauthorized) => errors.push(Error::Unauthorized),
                        Err(error) => {
                            failed = true;
                            self.playback_failed(index, &error);
                        }
                    }

                    self.slots[index].playback = Some(playback);
                }

                let poll_interval = playback_wait(self.slots[index].playback_failures);

                self.slots[index].next_playback =
                    after(self.slots[index].next_playback, poll_interval, now);

                if progressed {
                    self.slots[index].playback_accumulated += poll_interval;
                }

                if failed {
                    self.slots[index].failed_playback += poll_interval;
                }

                while self.slots[index].failed_playback >= WATCHED_MINUTE {
                    self.slots[index].failed_playback -= WATCHED_MINUTE;
                    self.record_stalled_minute(index);
                }

                // ! Counted from accumulated playback polls that returned segments,
                // not from the beacon timer: a DNS-blocked beacon still lets Drops
                // progress through the video playlist, and that timer can back off
                // to once every 10 minutes.
                while self.slots[index].playback_accumulated >= WATCHED_MINUTE {
                    self.slots[index].playback_accumulated -= WATCHED_MINUTE;

                    // ! Without a beacon, the video is what makes the minute.
                    if !self.slots[index].signals.beacon() {
                        minutes += 1;
                        self.share_minute(index);
                    }

                    self.record_stalled_minute(index);
                }
            }

            if self.slots[index].signals.beacon() && self.slots[index].next_beacon <= now {
                let mut retry_soon = false;
                let mut counted = false;

                if self.slots[index].beacon.is_none() {
                    match self
                        .client
                        .resolve_beacon(&self.slots[index].channel.login)
                        .await
                    {
                        Ok(url) => self.slots[index].beacon = Some(url),
                        Err(error) => {
                            self.slots[index].beacon_failures += 1;

                            // ! Without its beacon a slot earns no points: a page Twitch changed must show, not be read again every minute.
                            if self.slots[index].beacon_failures >= BEACON_UNREACHABLE_AFTER {
                                self.beacon_silent = Some(beacon_silence(&error));
                                errors.push(error);
                            } else {
                                tracing::debug!(account = %self.login, %error, "beacon lookup failed");
                            }
                        }
                    }
                }

                if let Some(beacon) = self.slots[index].beacon.clone() {
                    match self
                        .client
                        .send_minute_watched(&beacon, &self.slots[index].channel)
                        .await
                    {
                        Ok(true) => {
                            counted = true;
                            self.slots[index].last_beacon_at = Some(Timestamp::now());
                            self.slots[index].beacon_failures = 0;
                            self.beacon_connect_failures = 0;
                            self.beacon_problem = None;
                            self.beacon_silent = None;
                            self.streak_watch_counted(index);
                            minutes += 1;
                            self.share_minute(index);
                        }
                        Ok(false) => {
                            self.slots[index].beacon_failures += 1;

                            if self.slots[index].beacon_failures >= BEACON_UNREACHABLE_AFTER {
                                self.slots[index].beacon = None;
                                self.beacon_silent = Some(ErrorCode::BeaconUnreachable);
                            }
                        }
                        Err(Error::Transport(NetworkErrorKind::Connect)) => {
                            self.slots[index].beacon_failures += 1;
                            self.beacon_connect_failures += 1;
                            self.beacon_unreachable(&beacon).await;
                            // ! Only a DNS block stays until the user acts; any other refused connection is retried every minute so the banner clears soon after the network is back.
                            retry_soon = self.beacon_problem != Some(ErrorCode::BeaconBlocked);
                        }
                        Err(error @ Error::Transport(NetworkErrorKind::Timeout)) => {
                            self.slots[index].beacon_failures += 1;

                            if self.slots[index].beacon_failures >= BEACON_UNREACHABLE_AFTER {
                                self.beacon_silent = Some(beacon_silence(&error));
                                timeouts.push(error);
                            } else {
                                tracing::debug!(account = %self.login, %error, "beacon timed out, retried next minute");
                            }
                        }
                        Err(error) => {
                            self.slots[index].beacon_failures += 1;
                            retry_soon = true;

                            if self.slots[index].beacon_failures >= BEACON_UNREACHABLE_AFTER {
                                self.beacon_silent = Some(beacon_silence(&error));
                            }

                            errors.push(error);
                        }
                    }
                }

                let backoff = if self.slots[index].beacon_failures >= BEACON_UNREACHABLE_AFTER
                    && !retry_soon
                {
                    BEACON_INTERVAL * 10
                } else {
                    BEACON_INTERVAL
                };

                self.slots[index].next_beacon = after(self.slots[index].next_beacon, backoff, now);
                self.beacon_result(index, counted);
            }
        }

        self.stats.minutes_watched += minutes;

        if minutes > 0 {
            self.count_daily_minute().await;
        }

        for error in errors {
            self.handle_error(error).await;
        }

        for error in timeouts {
            self.report(error, false);
        }

        let mut index = 0;
        let mut removed = false;

        while index < self.slots.len() {
            if !self.slots[index].channel.live {
                let slot = self.slots.remove(index);
                removed = true;

                self.look_up_again();
                self.listed.read_again(&slot.channel.login, Duration::ZERO);
                // ! Compared against a list's own server-stamped read time:
                // measured on the servers' clock too.
                self.left_channels.insert(
                    slot.channel.id.clone(),
                    LeftChannel {
                        at: self.context.clock.corrected_now(),
                        ended: slot.channel.broadcast_id.clone(),
                    },
                );

                if let Some(channel) = self.streamer_channels.get_mut(&slot.channel.login) {
                    channel.live = false;
                }

                for list in self.live_by_campaign.values_mut() {
                    list.retain(|c| c.id != slot.channel.id);
                }

                self.followed_live.retain(|c| c.id != slot.channel.id);
                self.followed_on_air.retain(|c| c.id != slot.channel.id);
                self.creators.went_offline(&slot.channel.id);

                let event = self
                    .emit(
                        EventKind::WatchStopped,
                        format!("{} went offline", slot.channel.display_name),
                    )
                    .context(EventContext {
                        avatar: slot.channel.avatar_url.clone(),
                        miner: Some(miner_of(&slot.purpose, &self.campaigns)),
                        badgeless_quest: self.badgeless_watch(&slot.purpose),
                        ..EventContext::channel(&slot.channel.login)
                    });

                self.publish(event);
            } else {
                index += 1;
            }
        }

        if self.slots.is_empty() {
            self.beacon_problem = None;
            self.beacon_connect_failures = 0;
        }

        if !self
            .slots
            .iter()
            .any(|slot| slot.playback_failures >= PLAYBACK_PROBLEM_AFTER)
        {
            self.video_told = false;
        }

        if let Some(code) = self.beacon_problem {
            self.problem = Some(code);
        } else if self.video_told {
            self.problem = Some(ErrorCode::VideoUnavailable);
        }

        let progressed = self.read_drop_session(now).await;
        let rotated = self.rotate_stalled_channel(Timestamp::now());
        let fell_back = self.check_beside().await;

        removed || progressed || rotated || fell_back
    }

    // ! Twitch's own counter for the watched drop, once a minute: it covers a
    // progress message pubsub left out, and names the drop Twitch credits when
    // several campaigns share a category. A failed read changes nothing and
    // waits its minute like any other.
    pub(super) async fn read_drop_session(&mut self, now: tokio::time::Instant) -> bool {
        if self
            .drop_session_at
            .is_some_and(|at| now.duration_since(at) < DROP_SESSION_INTERVAL)
        {
            return false;
        }

        let watched = self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. }
                if self
                    .campaigns
                    .get(campaign_id)
                    .is_some_and(|campaign| campaign.kind == CampaignKind::Drops) =>
            {
                Some((slot.channel.id.clone(), campaign_id.clone()))
            }
            _ => None,
        });
        let Some((channel_id, campaign_id)) = watched else {
            return false;
        };

        self.drop_session_at = Some(now);

        let progressed = match self.client.drop_session(&channel_id).await {
            Ok(Some(session)) => match session.channel_id.clone() {
                Some(credited) if credited != channel_id => {
                    self.credited_elsewhere(&channel_id, &campaign_id, credited, &session, now);

                    false
                }
                _ => {
                    if self.session_elsewhere.take().is_some() {
                        tracing::info!(
                            account = %self.login,
                            channel = %self.slot_name(&channel_id),
                            "Twitch credits Drops on the channel watched for them again",
                        );
                    }

                    self.elsewhere_read = None;

                    if self.drops_watched_elsewhere.take().is_some() {
                        // ! The elsewhere session is gone: the stall clock restarts
                        // fresh from now, so the time spent blocked is never
                        // itself counted as a stall the moment it lifts.
                        self.drop_credit_at = Timestamp::now();

                        let event = self
                            .emit(
                                EventKind::Info,
                                "Twitch credits your Drops on the watched channel again",
                            )
                            .context(EventContext {
                                notice: Some(Notice::DropsWatchedElsewhereEnded),
                                ..EventContext::campaign(&campaign_id)
                            });

                        self.publish(event);
                    }

                    self.beside_drop_read(
                        &channel_id,
                        &session.drop_id,
                        session.current_minutes,
                        session.required_minutes,
                    );

                    self.drop_progress(
                        &session.drop_id,
                        session.current_minutes,
                        session.required_minutes,
                        Some(&channel_id),
                    )
                }
            },
            Ok(None) => {
                self.probe_other_slots(&channel_id, &campaign_id).await;

                false
            }
            Err(error) => {
                tracing::debug!(account = %self.login, %error, "drop session read failed");

                false
            }
        };

        self.expire_watched_elsewhere(now);

        progressed
    }

    // ! A watch elsewhere moves its session counter every minute: one that stopped moving, or
    // that Twitch no longer answers, ended. The slot's own stall clock runs again from now.
    fn expire_watched_elsewhere(&mut self, now: tokio::time::Instant) {
        let moving = self
            .elsewhere_read
            .as_ref()
            .is_some_and(|read| now.duration_since(read.moved_at) < ELSEWHERE_STALE);

        if moving || self.drops_watched_elsewhere.take().is_none() {
            return;
        }

        self.drop_credit_at = Timestamp::now();

        tracing::info!(
            account = %self.login,
            "Twitch no longer credits Drops on a watch elsewhere",
        );
    }

    // ! A new Drop watch starts with nothing seen elsewhere: a watch there proves itself again.
    pub(super) fn forget_watched_elsewhere(&mut self) {
        self.drops_watched_elsewhere = None;
        self.elsewhere_read = None;
        self.session_elsewhere = None;
    }

    // ! The session query names one channel: an empty answer for the Drop
    // slot's own says nothing about the account's other watched channel,
    // so that one is asked too. A quest's session answers for any channel
    // of its categories and a fresh watch has none yet: neither says where
    // Twitch credits the account's classic Drops.
    pub(super) async fn probe_other_slots(&mut self, watched: &str, campaign_id: &str) {
        let settled = self.slots.iter().any(|slot| {
            slot.channel.id == watched
                && Timestamp::now().duration_since(slot.since) >= jiff::SignedDuration::from_mins(5)
        });

        if !settled {
            return;
        }

        let others: Vec<String> = self
            .slots
            .iter()
            .filter(|slot| slot.channel.id != watched)
            .map(|slot| slot.channel.id.clone())
            .collect();

        for other in others {
            let Ok(Some(session)) = self.client.drop_session(&other).await else {
                continue;
            };
            let Some(drop) = self
                .campaigns
                .values()
                .filter(|campaign| campaign.kind == CampaignKind::Drops)
                .find_map(|campaign| {
                    campaign
                        .drops
                        .iter()
                        .find(|drop| drop.id == session.drop_id)
                        .map(|drop| format!("{} ({})", drop.name, campaign.name))
                })
            else {
                continue;
            };
            let credited = session.channel_id.clone().unwrap_or(other);

            if self.session_elsewhere.as_deref() != Some(credited.as_str()) {
                tracing::info!(
                    account = %self.login,
                    drop = %drop,
                    minutes = session.current_minutes,
                    "Twitch's Drops session is on another watched channel",
                );
            }

            self.credited_elsewhere(
                watched,
                campaign_id,
                credited,
                &session,
                tokio::time::Instant::now(),
            );

            return;
        }
    }

    // ! The session may be one left from an earlier watch on another channel:
    // only its counter moving between two reads proves a watch going on now.
    // A channel another slot watches explains the Drop slot's stall (Twitch
    // credits one stream at a time).
    pub(super) fn credited_elsewhere(
        &mut self,
        watched: &str,
        campaign_id: &str,
        credited: String,
        session: &crate::twitch::drops::DropSession,
        now: tokio::time::Instant,
    ) {
        let competing = self.slots.iter().any(|slot| slot.channel.id == credited);

        if competing {
            self.stall_explained.insert(campaign_id.to_owned());
        }

        let moved = match &mut self.elsewhere_read {
            Some(read) if read.channel_id == credited => {
                let moved = session.current_minutes > read.minutes;

                read.minutes = session.current_minutes;

                if moved {
                    read.moved_at = now;
                }

                moved
            }
            _ => {
                self.elsewhere_read = Some(ElsewhereRead {
                    channel_id: credited.clone(),
                    minutes: session.current_minutes,
                    moved_at: now,
                });

                false
            }
        };
        let name = session
            .channel_name
            .clone()
            .unwrap_or_else(|| self.slot_name(&credited));

        if self.session_elsewhere.as_deref() != Some(credited.as_str()) {
            tracing::info!(
                account = %self.login,
                watched = %self.slot_name(watched),
                credited = %name,
                competing,
                "Twitch credits Drops on another channel than the one watched for them",
            );
        }

        if competing {
            self.drops_watched_elsewhere = None;
        } else if moved {
            if self.drops_watched_elsewhere.is_none() {
                // ! The account itself is watching this Drop's stream elsewhere
                // (browser, phone, TV): the credit is real, just not through this
                // slot. Blocked minutes are not stalled and the channel is not
                // rotated while it lasts; told once, in the Journal too.
                let title =
                    format!("Twitch credits your Drops on {name} that you are watching elsewhere");
                let event = self.emit(EventKind::Info, title).context(EventContext {
                    notice: Some(Notice::DropsWatchedElsewhere),
                    campaign_id: Some(campaign_id.to_owned()),
                    channel: session
                        .channel_login
                        .clone()
                        .or_else(|| self.known_login(&credited)),
                    channel_name: session.channel_name.clone(),
                    ..EventContext::default()
                });

                self.publish(event);
            }

            self.drops_watched_elsewhere = Some(credited.clone());
        }

        self.session_elsewhere = Some(credited);
    }

    pub(super) fn slot_name(&self, channel_id: &str) -> String {
        self.slots
            .iter()
            .find(|slot| slot.channel.id == channel_id)
            .map_or_else(
                || channel_id.to_owned(),
                |slot| slot.channel.display_name.clone(),
            )
    }

    // ! A channel this account knows by id, beyond its own slots: a login to
    // put in an event's `channel`, resolved to its display name the same way
    // every other notification's channel is.
    fn known_login(&self, channel_id: &str) -> Option<String> {
        self.streamer_channels
            .values()
            .chain(self.live_by_campaign.values().flatten())
            .chain(self.followed_live.iter())
            .find(|channel| channel.id == channel_id)
            .map(|channel| channel.login.clone())
    }

    // ! A Drop slot's watched minute, counted toward setting its campaign aside until Twitch
    // moves its progress.
    fn record_stalled_minute(&mut self, index: usize) {
        let SlotPurpose::Drop { campaign_id, .. } = &self.slots[index].purpose else {
            return;
        };
        let credited = self
            .campaigns
            .get(campaign_id)
            .is_some_and(|campaign| scheduler::credits_drops(&self.slots[index].channel, campaign));

        // ! The account's own session elsewhere is already earning this drop's
        // minutes: not stalled, so never counted again here.
        if credited && self.drops_watched_elsewhere.is_none() {
            setaside::record_minute(&mut self.set_aside, campaign_id);
        }
    }

    fn playback_works(&mut self, index: usize) {
        let failures = std::mem::take(&mut self.slots[index].playback_failures);

        self.slots[index].failed_playback = Duration::ZERO;

        if failures >= PLAYBACK_PROBLEM_AFTER {
            tracing::info!(
                account = %self.login,
                channel = %self.slots[index].channel.display_name,
                "the watched video plays again"
            );
        }
    }

    // ! A video Twitch keeps refusing (its token query or its playlist) is the account's
    // problem once it lasts: told once per episode, with Drops stopped meanwhile.
    fn playback_failed(&mut self, index: usize, error: &Error) {
        let slot = &mut self.slots[index];

        slot.playback_failures = slot.playback_failures.saturating_add(1);

        if slot.playback_failures < PLAYBACK_PROBLEM_AFTER || self.video_told {
            tracing::debug!(account = %self.login, %error, failures = slot.playback_failures, "playback poll failed");

            return;
        }

        self.video_told = true;

        let channel = slot.channel.login.clone();

        tracing::warn!(account = %self.login, %channel, %error, "the watched video cannot be loaded");

        let event = self
            .emit(
                EventKind::Error,
                format!("Twitch does not serve the video of {channel} to this account ({error}): Drops do not progress meanwhile"),
            )
            .context(EventContext {
                error_code: Some(ErrorCode::VideoUnavailable),
                ..EventContext::channel(channel)
            });

        self.publish(event);
    }

    // ! Channel points are not credited while the beacon is blocked or
    // unreachable; drops still progress, through the video playlist.
    pub(super) async fn beacon_unreachable(&mut self, beacon: &Url) {
        let spade = BeaconHost::Spade.name();
        let (code, message) = match self.client.beacon_blocked_by(beacon).await {
            Some(address) => (
                ErrorCode::BeaconBlocked,
                format!(
                    "{spade} is blocked by your DNS (it answers {address}): allowing {spade} alone is not enough, also allow the names it points to ({} and {}), otherwise channel points are not credited",
                    BeaconHost::SpadeScience.name(),
                    BeaconHost::ScienceEdge.name(),
                ),
            ),
            None if self.beacon_connect_failures >= BEACON_UNREACHABLE_AFTER => (
                ErrorCode::BeaconUnreachable,
                format!(
                    "{spade} could not be reached {BEACON_UNREACHABLE_AFTER} times in a row: check this account's proxy, your firewall or your connection, otherwise channel points are not credited"
                ),
            ),
            None => {
                tracing::debug!(
                    account = %self.login,
                    failures = self.beacon_connect_failures,
                    "beacon connection failed, retried next minute"
                );

                return;
            }
        };

        self.beacon_problem = Some(code);

        if self.beacon_reported.insert(code) {
            let event = self.emit(EventKind::Error, message).context(EventContext {
                error_code: Some(code),
                ..EventContext::default()
            });

            self.publish(event);
        }
    }

    pub(super) async fn stop_all_slots(&mut self, reason: &str) {
        let stopped: Vec<(String, EventContext)> = self
            .slots
            .iter()
            .map(|s| {
                (
                    s.channel.display_name.clone(),
                    EventContext {
                        miner: Some(miner_of(&s.purpose, &self.campaigns)),
                        badgeless_quest: self.badgeless_watch(&s.purpose),
                        ..EventContext::channel(&s.channel.login)
                    },
                )
            })
            .collect();

        self.slots.clear();

        for (name, context) in stopped {
            let event = self
                .emit(
                    EventKind::WatchStopped,
                    format!("Stopped watching {name} ({reason})"),
                )
                .context(context);

            self.publish(event);
        }

        if let Some(pubsub) = &mut self.pubsub {
            pubsub.set_topics(Vec::new());
        }

        if let Some(chat) = &self.chat {
            chat.set_channels(BTreeSet::new());
        }
    }

    // ! Checked after each drop session read, once a minute: a classic Drops
    // watch with no credited minute for `CHANNEL_STALL_MINUTES` gives way to
    // another live channel of the campaign. The campaign itself is only set
    // aside at `PROGRESS_STALL_MINUTES`, after every other channel had its
    // turn. A sitewide quest counts on any stream and is never rotated; one of
    // a single category is, its minutes seen at each read of the quests.
    pub(super) fn rotate_stalled_channel(&mut self, now: Timestamp) -> bool {
        // ! The account's own session elsewhere explains the stall: rotating
        // channels would not help and only loses the one Twitch already credits.
        if self.drops_watched_elsewhere.is_some() {
            return false;
        }

        let stalled = now.duration_since(self.drop_credit_at).as_mins();

        if stalled < i64::from(CHANNEL_STALL_MINUTES) {
            return false;
        }

        let Some((campaign_id, channel)) = self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => {
                Some((campaign_id.clone(), slot.channel.clone()))
            }
            SlotPurpose::Points { .. } => None,
        }) else {
            return false;
        };
        let Some(campaign) = self
            .campaigns
            .get(&campaign_id)
            .filter(|campaign| campaign.kind == CampaignKind::Drops || campaign.needs_offer())
        else {
            return false;
        };

        // ! The minutes of a quest not read say nothing of its channel.
        if campaign.needs_offer()
            && (self.quests_unread > 0 || self.quests_left_out.contains(&campaign_id))
        {
            return false;
        }

        let another = self.live_by_campaign.get(&campaign_id).is_some_and(|list| {
            list.iter().any(|other| {
                other.id != channel.id
                    && other.live
                    && campaign.accepts_channel(&other.id)
                    && scheduler::credits_drops(other, campaign)
                    && !self.kept_off(&other.id)
                    && !self
                        .cooled_channels
                        .contains_key(&(campaign_id.clone(), other.id.clone()))
            })
        });

        if !another {
            return false;
        }

        tracing::info!(
            account = %self.login,
            channel = %channel.display_name,
            campaign = %campaign.name,
            minutes = stalled,
            "Rotating off a channel that credits no Drops minutes",
        );
        self.cooled_channels
            .insert((campaign_id, channel.id), now + CHANNEL_COOLDOWN);
        self.drop_credit_at = now;

        true
    }
}

// ! The regular poll, then twice as long after each failure past the one that told it.
fn playback_wait(failures: u32) -> Duration {
    let Some(doublings) = failures.checked_sub(PLAYBACK_PROBLEM_AFTER - 1) else {
        return playback::POLL_INTERVAL;
    };

    playback::POLL_INTERVAL
        .saturating_mul(1 << doublings.min(8))
        .min(PLAYBACK_BACKOFF_MAX)
}

fn beacon_silence(error: &Error) -> ErrorCode {
    match error {
        Error::Transport(_) => ErrorCode::NetworkError,
        _ => ErrorCode::BeaconUnreachable,
    }
}
