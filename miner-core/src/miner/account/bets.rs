use super::*;
use crate::i18n;
use miner_kit::predictions::PredictionBet;
use miner_kit::predictions::{Skip, Verdict, MIN_PREDICTION_POINTS};

impl<T: TwitchApi> AccountMiner<T> {
    // ! Only while this account's prediction history is on; a failed write
    // costs the history its line, never the bet.
    pub(super) fn record_prediction(&self, write: impl FnOnce(&Store, &str) -> Result<()>) {
        if !self.settings.channel_points.prediction_history {
            return;
        }

        if let Err(error) = write(&self.context.store, &self.id) {
            tracing::warn!(account = %self.login, %error, "prediction history write failed");
        }
    }

    // ! The one place a prediction is let go without a bet: the reason goes to
    // its history row and, once per prediction and reason, to the journal, never
    // to the recent events or the notifications since nothing happened.
    fn no_bet(&mut self, event: &PredictionEvent, login: &str, skip: Skip, context: EventContext) {
        if self.no_bets_told.get(&event.id) == Some(&skip) {
            return;
        }

        self.no_bets_told.insert(event.id.clone(), skip);
        self.record_prediction(|store, account| {
            store.record_prediction_skip(account, &event.id, skip)
        });

        let mut line = self
            .emit(EventKind::PredictionSkipped, String::new())
            .detail(event.title.clone())
            .context(EventContext {
                skip: Some(skip),
                miner: Some(MinerKind::Points),
                channel: Some(login.to_owned()),
                ..context
            });
        line.title = i18n::event_text(i18n::FALLBACK, &line);

        self.publish(line);
    }

    // ! A prediction that closed before its bet time: no reason when a bet
    // went from elsewhere, and only "off" where this channel never bets.
    fn closed_unbet(&mut self, event: &PredictionEvent, login: &str) {
        if self.predictions_placed.contains_key(&event.id) {
            return;
        }

        let betting = self
            .settings
            .channel_points
            .streamers
            .iter()
            .any(|s| s.login == login && s.predictions.enabled);
        let skip = if betting {
            Skip::ClosedBeforeBetTime
        } else {
            Skip::PredictionsOff
        };

        self.no_bet(event, login, skip, EventContext::default());
    }

    pub(super) fn consider_prediction(&mut self, event: PredictionEvent) {
        let login = self.streamer_login(&event.channel_id);

        self.predictions_seen
            .insert(event.id.clone(), tokio::time::Instant::now());

        if let Some(login) = &login {
            self.record_prediction(|store, account| {
                store.record_prediction(account, login, &event, Timestamp::now())
            });
        }

        if event.status != "ACTIVE" {
            let queued = self.pending_bets.iter().any(|(p, _)| p.id == event.id);

            self.pending_bets.retain(|(p, _)| p.id != event.id);
            self.bets_tried.remove(&event.id);

            if let Some(login) = login.as_deref().filter(|_| queued) {
                self.closed_unbet(&event, login);
            }

            self.no_bets_told.remove(&event.id);

            return;
        }

        let Some(login) = login else {
            return;
        };

        let Some(settings) = self
            .settings
            .channel_points
            .streamers
            .iter()
            .find(|s| s.login == login)
        else {
            return;
        };

        // ! The history wants the numbers at the bet time even where no bet goes.
        let betting =
            settings.predictions.enabled && !self.predictions_placed.contains_key(&event.id);

        if !(betting || self.settings.channel_points.prediction_history)
            || self.bets_tried.contains(&event.id)
        {
            return;
        }

        let due = predictions::bet_time(&event, &settings.predictions);

        if let Some(pending) = self.pending_bets.iter_mut().find(|(p, _)| p.id == event.id) {
            pending.0 = event;
        } else {
            self.pending_bets.push((event, due));
        }
    }

    pub(super) fn next_bet_at(&self) -> Option<tokio::time::Instant> {
        let due = self.pending_bets.iter().map(|(_, at)| *at).min()?;
        let wait = Duration::try_from(due.duration_since(self.context.clock.latest_now()))
            .unwrap_or(Duration::ZERO);
        Some(tokio::time::Instant::now() + wait)
    }

    // ! Due and closed are judged on the platform's clock, which stamped the
    // prediction: due at the latest it can be there, closed only once it surely
    // is. The history keeps the local time of the bet.
    pub(super) async fn place_due_bets(&mut self) {
        let now = Timestamp::now();
        let platform_now = self.context.clock.latest_now();
        let due: Vec<PredictionEvent> = self
            .pending_bets
            .iter()
            .filter(|(_, at)| *at <= platform_now)
            .map(|(e, _)| e.clone())
            .collect();

        self.pending_bets.retain(|(_, at)| *at > platform_now);

        for event in due {
            let Some(login) = self.streamer_login(&event.channel_id) else {
                continue;
            };

            if self.context.clock.corrected_now() > event.closes_at() {
                self.bets_tried.insert(event.id.clone());
                self.closed_unbet(&event, &login);

                continue;
            }

            let Some((settings, streamer_on)) = self
                .settings
                .channel_points
                .streamers
                .iter()
                .find(|s| s.login == login)
                .map(|s| (s.predictions.clone(), s.enabled))
            else {
                continue;
            };
            let balance = self
                .streamer_points
                .get(&login)
                .map(|p| p.balance)
                .unwrap_or(0);
            self.record_prediction(|store, account| {
                store.record_prediction_bet_time(account, &event, now)
            });

            if self.predictions_placed.contains_key(&event.id) {
                self.bets_tried.insert(event.id.clone());

                continue;
            }

            // ! Checked at the bet time, not when queued: a pause, the quiet
            // window or a streamer turned off since then spends nothing.
            if settings.enabled && (!streamer_on || !self.effectively_mining()) {
                self.bets_tried.insert(event.id.clone());
                self.no_bet(&event, &login, Skip::Paused, EventContext::default());

                continue;
            }

            // ! The channel points side's own exclusions (a category, a title
            // word, or an ignored campaign it streams) also keep its
            // predictions unbet: a live this account would not watch for
            // points is not bet on either.
            if self.channel_by_login(&login).is_some_and(|channel| {
                scheduler::channel_points_excluded(
                    &self.settings,
                    self.campaigns.values(),
                    channel,
                    now,
                )
            }) {
                self.bets_tried.insert(event.id.clone());
                self.no_bet(&event, &login, Skip::Excluded, EventContext::default());

                continue;
            }

            let decision = match predictions::decide(&event, &settings, balance) {
                Verdict::Bet(decision) => decision,
                Verdict::TooFewBettors { bettors, minimum } => {
                    self.bets_tried.insert(event.id.clone());
                    self.no_bet(
                        &event,
                        &login,
                        Skip::TooFewBettors,
                        EventContext {
                            count: Some(u32::try_from(bettors).unwrap_or(u32::MAX)),
                            required: Some(minimum),
                            ..EventContext::default()
                        },
                    );

                    continue;
                }
                // ! Any other reason is looked at again at the next update:
                // a balance, the odds or the sides can still change.
                Verdict::Pass(skip) => {
                    if skip == Skip::PredictionsOff {
                        self.bets_tried.insert(event.id.clone());
                    }

                    let context = match skip {
                        Skip::NotEnoughPoints => EventContext {
                            balance: Some(balance),
                            required: Some(settings.min_points),
                            ..EventContext::default()
                        },
                        Skip::StakeTooSmall => EventContext {
                            required: u32::try_from(MIN_PREDICTION_POINTS).ok(),
                            ..EventContext::default()
                        },
                        _ => EventContext::default(),
                    };

                    self.no_bet(&event, &login, skip, context);

                    continue;
                }
            };

            self.bets_tried.insert(event.id.clone());

            match self
                .client
                .make_prediction(&event.id, &decision.outcome_id, decision.points)
                .await
            {
                Ok(()) => {
                    self.spent_here(&login, decision.points);
                    self.predictions_placed.insert(
                        event.id.clone(),
                        PlacedBet {
                            stake: decision.points,
                            login: Some(login.clone()),
                            channel_id: Some(event.channel_id.clone()),
                            title: Some(event.title.clone()),
                            outcome: event
                                .outcomes
                                .get(decision.outcome_index)
                                .map(|o| o.title.clone()),
                        },
                    );
                    self.record_prediction(|store, account| {
                        store.record_prediction_bet(
                            account,
                            &event.id,
                            &PredictionBet {
                                strategy: settings.strategy,
                                outcome_id: &decision.outcome_id,
                                reason: decision.pick.reason(),
                                stake: decision.points,
                            },
                        )
                    });

                    let outcome = event
                        .outcomes
                        .get(decision.outcome_index)
                        .map(|o| o.title.clone())
                        .unwrap_or_default();
                    let reason = decision
                        .pick
                        .reason()
                        .map(|reason| format!(": {reason}"))
                        .unwrap_or_default();
                    let title = format!(
                        "Bet {} points on \"{outcome}\" ({}) for {login}{reason}",
                        decision.points, event.title
                    );
                    let site = SiteEventDetail::PredictionStarted {
                        prediction: SitePrediction {
                            id: event.id.clone(),
                            title: event.title.clone(),
                            channel_id: event.channel_id.clone(),
                            channel_login: login.clone(),
                            outcome: Some(outcome.clone()),
                            stake: u64::try_from(decision.points).ok(),
                            payout: None,
                            refunded: false,
                        },
                    };
                    let miner_event = self
                        .emit(EventKind::PredictionPlaced, title)
                        .context(EventContext {
                            points: Some(decision.points),
                            outcome: Some(outcome),
                            ..EventContext::channel(&login)
                        })
                        .site(site);

                    self.publish(miner_event);
                }
                Err(Error::Gql { code, .. })
                    if PREDICTION_CLOSED.iter().any(|part| code.contains(part)) =>
                {
                    tracing::debug!(account = %self.login, channel = %login, %code, "bet refused: the prediction closed first");
                    self.no_bet(&event, &login, Skip::BetRefused, EventContext::default());
                }
                Err(error) => {
                    self.record_prediction(|store, account| {
                        store.record_prediction_skip(account, &event.id, Skip::BetFailed)
                    });

                    let miner_event = self
                        .emit(
                            EventKind::Error,
                            format!("Prediction on {login} failed: {error}"),
                        )
                        .context(EventContext {
                            notice: Some(Notice::BetFailed),
                            miner: Some(MinerKind::Points),
                            ..EventContext::channel(&login)
                        })
                        .detail(error.to_string());

                    self.publish(miner_event);
                }
            }
        }
    }
}
