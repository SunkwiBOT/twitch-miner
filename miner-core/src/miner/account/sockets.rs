use super::*;

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) async fn handle_pubsub(&mut self, event: PubSubEvent) {
        match event {
            PubSubEvent::Unauthorized => self.handle_error(Error::Unauthorized).await,
            PubSubEvent::Reconnected => self.pubsub_reconnected(),
            PubSubEvent::FellBackToPubSub { reason } => self.pubsub_fell_back(&reason),
            PubSubEvent::BackOnHermes => self.pubsub_back_on_hermes(),
            PubSubEvent::TopicRefused { update, code } => self.live_update_refused(update, code),
            PubSubEvent::ConnectionFailed { reason } => self.live_connection_refused(&reason),
            PubSubEvent::StreamUp { channel_id } => self.stream_changed(&channel_id, true),
            PubSubEvent::StreamDown { channel_id } => self.stream_changed(&channel_id, false),
            PubSubEvent::ViewCount {
                channel_id,
                viewers,
            } => {
                self.viewers_counted(&channel_id, viewers);

                for channel in self
                    .streamer_channels
                    .values_mut()
                    .filter(|c| c.id == channel_id)
                {
                    channel.viewers = Some(viewers);
                }
            }
            PubSubEvent::PointsEarned {
                channel_id,
                earned,
                balance,
                reason,
            } => self.points_earned(&channel_id, earned, balance, reason),
            PubSubEvent::PointsSpent {
                channel_id,
                balance,
            } => self.points_spent(&channel_id, balance),
            PubSubEvent::ClaimAvailable {
                channel_id,
                claim_id,
                points,
            } => self.claim_bonus(&channel_id, &claim_id, points).await,
            PubSubEvent::Raid {
                channel_id,
                raid_id,
                target_login,
            } => self.join_raid(&channel_id, &raid_id, &target_login).await,
            PubSubEvent::Moment {
                channel_id,
                moment_id,
            } => self.claim_moment(&channel_id, &moment_id).await,
            PubSubEvent::PredictionCreated(event) | PubSubEvent::PredictionUpdated(event) => {
                self.consider_prediction(event);
            }
            PubSubEvent::PredictionMade {
                event_id,
                outcome_id,
                points,
                channel_id,
            } => {
                self.record_prediction(|store, account| {
                    store.record_prediction_made(account, &event_id, &outcome_id, points)
                });
                self.stake_confirmed(&event_id, points);

                self.predictions_seen
                    .insert(event_id.clone(), tokio::time::Instant::now());

                let placed = self
                    .predictions_placed
                    .remove(&event_id)
                    .unwrap_or_default();

                self.predictions_placed.insert(
                    event_id,
                    PlacedBet {
                        stake: points,
                        channel_id: placed.channel_id.or(channel_id),
                        ..placed
                    },
                );
            }
            PubSubEvent::PredictionResult {
                event_id,
                result,
                points_won,
                channel_id,
            } => self.prediction_result(&event_id, &result, points_won, channel_id.as_deref()),
            PubSubEvent::DropProgress {
                drop_id,
                current_minutes,
                required_minutes,
                channel_id,
            } => {
                self.drop_progress(
                    &drop_id,
                    current_minutes,
                    required_minutes,
                    channel_id.as_deref(),
                );
            }
            PubSubEvent::DropClaim {
                drop_id,
                instance_id,
            } => self.drop_claimable(&drop_id, &instance_id).await,
            PubSubEvent::StreakRecovered { channel_id } => self.streak_recovered(&channel_id),
        }
    }

    // ! The account's sockets leave Hermes one by one: the journal hears when the first one
    // leaves and when the last one comes back.
    pub(super) fn pubsub_fell_back(&mut self, reason: &str) {
        self.pubsub_fallbacks += 1;

        if self.pubsub_fallbacks == 1 {
            let minutes = pubsub::HERMES_RETRY.as_secs() / 60;
            let title = format!(
                "Hermes failed ({reason}): live updates go over PubSub, Hermes is tried again every {minutes} min"
            );
            let event = self
                .emit(EventKind::Info, title)
                .context(EventContext {
                    notice: Some(Notice::LiveUpdatesFallback),
                    required: u32::try_from(minutes).ok(),
                    ..EventContext::default()
                })
                .detail(reason);

            self.publish(event);
        }
    }

    pub(super) fn pubsub_back_on_hermes(&mut self) {
        self.pubsub_fallbacks = self.pubsub_fallbacks.saturating_sub(1);

        if self.pubsub_fallbacks == 0 {
            let event = self
                .emit(EventKind::Info, "Live updates go over Hermes again")
                .context(EventContext {
                    notice: Some(Notice::LiveUpdatesBack),
                    ..EventContext::default()
                });

            self.publish(event);
        }
    }

    // ! Told once per kind: a refused topic is asked again and again, and its channels are read.
    fn live_update_refused(&mut self, update: LiveUpdate, code: String) {
        if !self.updates_refused.insert(update) {
            return;
        }

        let event = self
            .emit(
                EventKind::Info,
                format!("Twitch refuses some live updates ({update:?}: {code})"),
            )
            .context(EventContext {
                notice: Some(Notice::LiveUpdatesRefused),
                live_update: Some(update),
                refusals: Some(vec![code]),
                ..EventContext::default()
            });

        self.publish(event);
    }

    // ! With every socket down, the network is; with one that holds, Twitch refuses the others.
    fn live_connection_refused(&mut self, reason: &str) {
        let refused = self
            .pubsub
            .as_ref()
            .is_some_and(|sockets| sockets.any_connected());

        if !refused || std::mem::replace(&mut self.connection_refused, true) {
            return;
        }

        let event = self
            .emit(
                EventKind::Info,
                format!("Twitch refuses one of this account's live connections ({reason})"),
            )
            .context(EventContext {
                notice: Some(Notice::LiveConnectionRefused),
                ..EventContext::default()
            })
            .detail(reason);

        self.publish(event);
    }

    // ! A bonus chest, a raid or a stream start may have gone by while a socket was down; the 4 sockets come back together, so the first one asks for all.
    pub(super) fn pubsub_reconnected(&mut self) {
        let now = tokio::time::Instant::now();
        if self
            .resynced_at
            .is_some_and(|at| now.duration_since(at) < RESYNC_GAP)
        {
            return;
        }

        self.resynced_at = Some(now);
        self.points_at.clear();
        self.listed.read_all();
        self.look_up_again();
    }

    // ! Twitch counts the viewers of a live channel every 30 s: a count for one known offline says
    // that its start was lost. A count of 0 proves less: it is checked by a read, no more often
    // than a live channel's.
    fn viewers_counted(&mut self, channel_id: &str, viewers: u64) {
        let Some(login) = self.streamer_login(channel_id) else {
            return;
        };
        let offline = self
            .streamer_channels
            .get(&login)
            .is_some_and(|channel| !channel.live);

        if !offline || self.listed.awaits_proof(&login) {
            return;
        }

        if viewers > 0 {
            self.listed.told(&login, true);
        } else if self.listed.read_before(&login, CHANNELS_INTERVAL) {
            self.listed.read_again(&login, Duration::ZERO);
        }
    }

    // ! PubSub's stream-up comes before Twitch's pages show the broadcast: only a read of the channel counts.
    pub(super) fn stream_changed(&mut self, channel_id: &str, live: bool) {
        let listed = self.streamer_login(channel_id);

        if let Some(login) = &listed {
            self.listed.told(login, live);
        }

        if live && listed.is_some() {
            return;
        }

        if live {
            let now = tokio::time::Instant::now();
            let due = now.checked_sub(CHANNELS_INTERVAL.saturating_sub(STREAM_UP_READ));

            self.channels_at = self.channels_at.min(due);

            return;
        }

        if let Some(slot) = self.slots.iter_mut().find(|s| s.channel.id == channel_id) {
            slot.channel.live = false;
            self.look_up_again();
        } else if listed.is_none() {
            self.look_up_again();
        }
    }

    pub(super) fn points_earned(
        &mut self,
        channel_id: &str,
        earned: i64,
        balance: Option<i64>,
        reason: String,
    ) {
        let listed = self.streamer_login(channel_id);

        self.points_credited(channel_id, earned, balance);

        if let Some(login) = &listed {
            let waiting = self.own_spends.pending(login);
            let points = self.streamer_points.entry(login.clone()).or_default();

            // ! Until Twitch's `points-spent` arrives, a balance it gives may or may not
            // count a spend of the miner's own: the earned points are added, and that
            // message settles the balance.
            match balance {
                Some(balance) if waiting == 0 => {
                    points.balance = balance;
                    points.balance_unknown = false;
                }
                _ => points.balance += earned,
            }

            points.earned_session += earned;

            if pubsub::PREDICTION_REASONS.contains(&reason.as_str()) {
                self.keep_credited_balance(login);
            }

            if reason == pubsub::WATCH_STREAK_REASON {
                self.streak_bonus_paid(login);
            }
        }

        let login = listed.or_else(|| {
            self.unlisted_points_channel(channel_id)
                .map(|channel| channel.login.clone())
        });

        if let Some(login) = login {
            self.stats.points_earned += earned;
            self.share_points(channel_id, &login, earned);

            let event = self
                .emit(
                    EventKind::PointsEarned,
                    format!("+{earned} points on {login} ({reason})"),
                )
                .context(EventContext {
                    earned: Some(earned),
                    balance,
                    reason: Some(reason),
                    ..EventContext::channel(&login)
                });

            self.publish(event);
        }
    }

    pub(super) fn points_spent(&mut self, channel_id: &str, balance: i64) {
        let listed = self.streamer_login(channel_id);
        // ! Twitch sends only the new balance: the amount is what the balance it gave
        // last lost. The miner's own spends are off the local balance already, so
        // they are added back to find it.
        let mut spent = None;

        if let Some(login) = &listed {
            let points = self.streamer_points.entry(login.clone()).or_default();
            let before = points.balance + self.own_spends.pending(login);
            let amount = Some(before - balance).filter(|amount| *amount > 0);

            spent = self.own_spends.settle(login, amount);
            points.balance = balance - self.own_spends.pending(login);
            points.balance_unknown = false;
        }

        let login = listed
            .or_else(|| {
                self.unlisted_points_channel(channel_id)
                    .map(|channel| channel.login.clone())
            })
            .filter(|_| spent != Some(0))
            .filter(|login| !self.context.spends.covers(login));

        if let Some(login) = login {
            let title = match spent {
                Some(amount) => format!("-{amount} points on {login}"),
                None => format!("Points spent on {login} (balance {balance})"),
            };
            let event = self
                .emit(EventKind::PointsSpent, title)
                .context(EventContext {
                    spent,
                    balance: Some(balance),
                    ..EventContext::channel(&login)
                });

            self.publish(event);
        }
    }

    pub(super) async fn join_raid(&mut self, channel_id: &str, raid_id: &str, target_login: &str) {
        let watch = self.watch_settings(channel_id);
        let allowed = watch.as_ref().is_some_and(|watch| watch.follow_raids);
        let login = watch.map(|watch| watch.login);

        if !allowed
            || self.excluded_by_name(target_login)
            || !self
                .raid_joins
                .due(channel_id, raid_id, tokio::time::Instant::now())
        {
            return;
        }

        match self.client.join_raid(raid_id).await {
            Ok(()) => {
                self.raid_joins.joined(channel_id, raid_id);

                let event = self
                    .emit(
                        EventKind::RaidJoined,
                        format!(
                            "Joined the raid of {} to {target_login}",
                            login.clone().unwrap_or_default()
                        ),
                    )
                    .context(EventContext {
                        channel: login,
                        ..EventContext::default()
                    });

                self.publish(event);
            }
            Err(error) => {
                tracing::debug!(account = %self.login, %error, "raid join failed")
            }
        }
    }

    pub(super) async fn claim_moment(&mut self, channel_id: &str, moment_id: &str) {
        let watch = self.watch_settings(channel_id);
        let allowed = watch.as_ref().is_some_and(|watch| watch.claim_moments);
        let login = watch.map(|watch| watch.login);

        if !allowed {
            return;
        }

        match self.client.claim_moment(moment_id).await {
            Ok(()) => {
                let event = self
                    .emit(
                        EventKind::MomentClaimed,
                        format!("Moment claimed on {}", login.clone().unwrap_or_default()),
                    )
                    .context(EventContext {
                        channel: login,
                        ..EventContext::default()
                    });

                self.publish(event);
            }
            Err(error) => {
                tracing::debug!(account = %self.login, %error, "moment claim failed")
            }
        }
    }

    pub(super) fn prediction_result(
        &mut self,
        event_id: &str,
        result: &str,
        points_won: i64,
        channel_id: Option<&str>,
    ) {
        let placed = self.predictions_placed.remove(event_id);
        let kept = self.bet_placed(event_id);
        let staked = placed
            .as_ref()
            .map(|bet| bet.stake)
            .or_else(|| Some(kept.as_ref()?.stake))
            .unwrap_or_default();
        let result = BetResult::from_name(result);
        let (outcome, gain) = placed
            .as_ref()
            .and_then(|bet| prediction_sites(event_id, bet, result, points_won))
            .unzip();
        // ! A bet placed by hand, or before a restart, carries no login: Twitch names its channel by id.
        let channel_id = placed
            .as_ref()
            .and_then(|bet| bet.channel_id.clone())
            .or_else(|| channel_id.map(str::to_owned));
        let login = placed
            .and_then(|bet| bet.login)
            .or_else(|| channel_id.and_then(|id| self.channel_login(&id)));

        self.record_prediction(|store, account| {
            store.record_prediction_result(account, event_id, result, points_won)
        });

        if let Some(login) = &login {
            self.keep_result_balance(login, event_id, result);
        }

        self.count_result(event_id, result, points_won);

        let title = match result {
            BetResult::Win => {
                self.stats.predictions_won += 1;

                format!("Prediction won: +{points_won} points (staked {staked})")
            }
            BetResult::Lose => {
                self.stats.predictions_lost += 1;

                format!("Prediction lost: -{staked} points")
            }
            BetResult::Refund => format!("Prediction refunded: {staked} points returned"),
        };

        // ! Twitch's result carries no running balance, and its win/refund
        // credit is also reported as a real `points-earned` message (reason
        // `PREDICTION`/`REFUND`): this event keeps the outcome for the
        // Journal and the curve's annotation, not another `earned`.
        let mut event = self
            .emit(EventKind::PredictionResult, title)
            .context(EventContext {
                bet_result: Some(result),
                points_won: Some(points_won),
                staked: Some(staked),
                odds: kept.as_ref().and_then(|bet| bet.odds),
                outcome: kept.and_then(|bet| bet.outcome),
                ..login.map(EventContext::channel).unwrap_or_default()
            });

        // ! A win is a points gain too: the site gets both in the same report, and shows one.
        event.site = outcome.into_iter().chain(gain.flatten()).collect();

        self.publish(event);
    }

    // ! Fed by pubsub and the drop session read alike: the same minute told by
    // both is applied and told once.
    pub(super) fn drop_progress(
        &mut self,
        drop_id: &str,
        current_minutes: u32,
        required_minutes: u32,
        channel_id: Option<&str>,
    ) -> bool {
        let mut matched: Option<(String, String, String, u32, u32, u32)> = None;
        let mut gained = false;

        for campaign in self.campaigns.values_mut() {
            if let Some(drop) = campaign.drops.iter_mut().find(|d| d.id == drop_id) {
                let before = (drop.current_minutes, drop.required_minutes);

                if required_minutes > 0 {
                    drop.required_minutes = required_minutes;
                }

                let current_minutes = counted_minutes(current_minutes, drop.required_minutes);

                drop.current_minutes = if drop.repeat.is_some() {
                    current_minutes
                } else {
                    drop.current_minutes.max(current_minutes)
                };

                gained = drop.current_minutes > before.0;

                if before != (drop.current_minutes, drop.required_minutes) {
                    matched = Some((
                        campaign.id.clone(),
                        campaign.name.clone(),
                        drop.name.clone(),
                        before.0,
                        drop.current_minutes,
                        drop.required_minutes,
                    ));
                }
                break;
            }
        }

        let Some((campaign_id, campaign_name, drop_name, previous, current, required)) = matched
        else {
            return false;
        };

        if gained
            && self.slots.iter().any(|slot| {
                matches!(&slot.purpose, SlotPurpose::Drop { campaign_id: id, .. } if *id == campaign_id)
            })
        {
            self.stall_explained.insert(campaign_id.clone());
            self.drop_credit_at = Timestamp::now();
            self.drop_minute_at = Some(self.drop_credit_at);
        }

        let event = self
            .emit(
                EventKind::DropProgress,
                format!("{drop_name}: {current}/{required} min ({campaign_name})"),
            )
            .context(EventContext {
                current: Some(current),
                previous_minutes: Some(previous),
                required: Some(required),
                channel: channel_id.and_then(|id| self.channel_login(id)),
                ..EventContext::drop(&campaign_id, drop_id)
            });

        self.publish(event);

        if current >= required {
            self.inventory_at = None;
        }

        true
    }

    pub(super) async fn drop_claimable(&mut self, drop_id: &str, instance_id: &str) {
        for campaign in self.campaigns.values_mut() {
            if let Some(drop) = campaign.drops.iter_mut().find(|d| d.id == drop_id) {
                drop.instance_id = Some(instance_id.to_owned());
                drop.current_minutes = drop.required_minutes;
            }
        }

        self.claim_available_drops().await;
    }

    pub(super) fn streak_recovered(&mut self, channel_id: &str) {
        if let Some(streak) = self
            .channel_login(channel_id)
            .and_then(|login| self.streamer_points.get_mut(&login)?.streak.as_mut())
        {
            streak.missed.clear();
            streak.missed_streams = 0;
            streak.expires_at = None;
        }

        if self.streak_saved_as_announced(channel_id) {
            return;
        }

        let login = self.channel_login(channel_id);
        let name = login
            .as_deref()
            .map_or_else(|| channel_id.to_owned(), |l| self.channel_name(l));
        let event = self
            .emit(
                EventKind::StreakRecovered,
                format!("Watch streak recovered on {name}"),
            )
            .context(login.map(EventContext::channel).unwrap_or_default());

        self.publish(event);
    }

    pub(super) fn chats_wanted(&self) -> BTreeSet<String> {
        if !self.settings.farms_points() {
            return BTreeSet::new();
        }

        self.settings
            .channel_points
            .streamers
            .iter()
            .filter(|s| s.enabled && s.chat != ChatPresence::Never)
            .filter(|s| {
                let channel = self.streamer_channels.get(&s.login);
                let live = channel.map(|c| c.live);
                let present = match s.chat {
                    ChatPresence::Always => true,
                    ChatPresence::Online => live == Some(true),
                    ChatPresence::Offline => live == Some(false),
                    ChatPresence::Never => false,
                };

                present
                    && !self
                        .settings
                        .exclusions
                        .excludes(channel.map(|c| c.id.as_str()), &s.login)
            })
            .map(|s| s.login.clone())
            .take(chat::MAX_CHANNELS)
            .collect()
    }

    pub(super) fn sync_chat(&mut self) {
        let wanted = self.chats_wanted();

        if wanted.is_empty() && self.chat.is_none() {
            return;
        }

        let chat = self
            .chat
            .get_or_insert_with(|| self.client.start_chat(self.cancel.child_token()));

        chat.set_channels(wanted);
    }

    // ! What the account wants told of each channel, in the order they get it: the ones watched,
    // then the list's channels turned on.
    pub(super) fn channel_needs(&self) -> Vec<ChannelNeeds> {
        let points = &self.settings.channel_points;
        let told = |streamer: &StreamerSettings| {
            points.follows_predictions(streamer) || points.records_predictions(streamer)
        };
        let mut needs: Vec<ChannelNeeds> = Vec::new();

        for slot in &self.slots {
            let id = &slot.channel.id;

            if needs.iter().any(|need| &need.channel_id == id) {
                continue;
            }

            let watch = self.watch_settings(id);
            let listed = self.streamer_login(id).is_some();

            needs.push(ChannelNeeds {
                channel_id: id.clone(),
                watched: true,
                live: true,
                raids: watch.as_ref().is_some_and(|watch| watch.follow_raids),
                moments: watch.as_ref().is_some_and(|watch| watch.claim_moments),
                predictions: listed && watch.is_some_and(|watch| watch.enabled && told(&watch)),
            });
        }

        let watched = needs.len();

        for streamer in &self.settings.channel_points.streamers {
            let Some(channel) = self
                .streamer_channels
                .get(&streamer.login)
                .filter(|_| streamer.enabled)
            else {
                continue;
            };

            if needs[..watched]
                .iter()
                .any(|need| need.channel_id == channel.id)
            {
                continue;
            }

            needs.push(ChannelNeeds {
                channel_id: channel.id.clone(),
                watched: false,
                live: channel.live || self.listed.starting(&streamer.login),
                raids: streamer.follow_raids,
                moments: streamer.claim_moments,
                predictions: told(streamer),
            });
        }

        needs
    }

    pub(super) fn sync_pubsub(&mut self) {
        if self.pubsub.is_none() {
            self.pubsub = Some(
                self.client
                    .start_pubsub(self.pubsub_sender.clone(), self.cancel.child_token()),
            );
        }

        let needs = self.channel_needs();
        let topics = pubsub::topics_for(&self.id, &needs);
        let kept: HashSet<&String> = topics.iter().collect();
        let left_out = needs.len() - pubsub::served(&needs, |topic| kept.contains(topic)).len();

        if left_out > 0 && self.pubsub_left_out == 0 {
            tracing::warn!(
                account = %self.login,
                left_out,
                channels = needs.len(),
                "too many channels for live updates: the last ones of the list are seen going live later, and live ones past the limit get no raids, moments or predictions"
            );
        }

        self.pubsub_left_out = left_out;

        if let Some(pubsub) = &mut self.pubsub {
            pubsub.set_topics(topics);
        }
    }
}

// ! The site events of a bet's result: its outcome, and for a win its net gain as well. A bet
// this account did not place names no channel nor title: the site gets nothing of it.
fn prediction_sites(
    event_id: &str,
    bet: &PlacedBet,
    result: BetResult,
    points_won: i64,
) -> Option<(SiteEventDetail, Option<SiteEventDetail>)> {
    let (Some(login), Some(channel_id), Some(title)) = (&bet.login, &bet.channel_id, &bet.title)
    else {
        return None;
    };
    let prediction = SitePrediction {
        id: event_id.to_owned(),
        title: title.clone(),
        channel_id: channel_id.clone(),
        channel_login: login.clone(),
        outcome: bet.outcome.clone(),
        stake: u64::try_from(bet.stake).ok(),
        payout: (result == BetResult::Win)
            .then(|| u64::try_from(points_won).ok())
            .flatten(),
        refunded: result == BetResult::Refund,
    };
    let gain = u64::try_from(points_won - bet.stake)
        .ok()
        .filter(|gain| result == BetResult::Win && *gain > 0)
        .map(|gained| SiteEventDetail::PointsGain {
            points: PointsGainEvent {
                reason: PointsGainReason::PredictionWon,
                channel_id: channel_id.clone(),
                channel_login: login.clone(),
                gained,
                balance: None,
                milestone: None,
                prediction_id: Some(event_id.to_owned()),
            },
        });
    let outcome = match result {
        BetResult::Win => SiteEventDetail::PredictionWon { prediction },
        BetResult::Lose => SiteEventDetail::PredictionLost { prediction },
        BetResult::Refund => SiteEventDetail::PredictionEnded { prediction },
    };

    Some((outcome, gain))
}
