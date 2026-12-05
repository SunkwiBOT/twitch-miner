use super::*;
use crate::predictions::{Skip, Verdict};
use crate::store::PredictionBet;

impl<T: TwitchApi> AccountMiner<T> {
    // ! Only while this account's prediction history is on; a failed write
    // costs the history its line, never the bet.
    pub(super) fn record_prediction(&self, write: impl FnOnce(&Store, &str) -> Result<()>) {
        if !self.settings.points.prediction_history {
            return;
        }

        if let Err(error) = write(&self.context.store, &self.id) {
            tracing::warn!(account = %self.login, %error, "prediction history write failed");
        }
    }

    pub(super) fn consider_prediction(&mut self, event: PredictionEvent) {
        let login = self.streamer_login(&event.channel_id);

        if let Some(login) = &login {
            self.record_prediction(|store, account| {
                store.record_prediction(account, login, &event, Utc::now())
            });
        }

        if event.status != "ACTIVE" {
            self.pending_bets.retain(|(p, _)| p.id != event.id);
            self.bets_tried.remove(&event.id);

            return;
        }

        let Some(login) = login else {
            return;
        };

        let Some(settings) = self
            .settings
            .points
            .streamers
            .iter()
            .find(|s| s.login == login)
        else {
            return;
        };

        // ! The history wants the numbers at the bet time even where no bet goes.
        let betting =
            settings.predictions.enabled && !self.predictions_placed.contains_key(&event.id);

        if !(betting || self.settings.points.prediction_history)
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
        let wait = (due - Utc::now()).to_std().unwrap_or(Duration::ZERO);
        Some(tokio::time::Instant::now() + wait)
    }

    pub(super) async fn place_due_bets(&mut self) {
        let now = Utc::now();
        let due: Vec<PredictionEvent> = self
            .pending_bets
            .iter()
            .filter(|(_, at)| *at <= now)
            .map(|(e, _)| e.clone())
            .collect();

        self.pending_bets.retain(|(_, at)| *at > now);

        for event in due {
            if now > event.closes_at() {
                continue;
            }

            let Some(login) = self.streamer_login(&event.channel_id) else {
                continue;
            };
            let Some(settings) = self
                .settings
                .points
                .streamers
                .iter()
                .find(|s| s.login == login)
                .map(|s| s.predictions.clone())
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

            let verdict = predictions::decide(&event, &settings, balance);

            if let Some(skip) = verdict.skip() {
                self.record_prediction(|store, account| {
                    store.record_prediction_skip(account, &event.id, skip)
                });
            }

            let decision = match verdict {
                Verdict::Bet(decision) => decision,
                Verdict::TooFewBettors { bettors, minimum } => {
                    self.bets_tried.insert(event.id.clone());

                    let miner_event = self
                        .emit(
                            EventKind::Info,
                            format!(
                                "No bet on {login} ({}): {bettors} people have bet, Smart waits for {minimum}",
                                event.title
                            ),
                        )
                        .context(EventContext {
                            miner: Some(MinerKind::Points),
                            ..EventContext::channel(&login)
                        });

                    self.publish(miner_event);

                    continue;
                }
                Verdict::Pass(Skip::PredictionsOff) => {
                    self.bets_tried.insert(event.id.clone());

                    continue;
                }
                Verdict::Pass(_) => continue,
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
                        (
                            decision.outcome_id.clone(),
                            decision.points,
                            Some(login.clone()),
                        ),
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
                    let miner_event =
                        self.emit(EventKind::PredictionPlaced, title)
                            .context(EventContext {
                                points: Some(decision.points),
                                outcome: Some(outcome),
                                ..EventContext::channel(&login)
                            });

                    self.publish(miner_event);
                }
                Err(Error::Gql { code, .. })
                    if PREDICTION_CLOSED.iter().any(|part| code.contains(part)) =>
                {
                    self.record_prediction(|store, account| {
                        store.record_prediction_skip(account, &event.id, Skip::BetRefused)
                    });

                    let miner_event = self
                        .emit(
                            EventKind::Info,
                            format!(
                                "Bet not placed on {login}: the prediction closed first ({code})"
                            ),
                        )
                        .context(EventContext {
                            miner: Some(MinerKind::Points),
                            ..EventContext::channel(&login)
                        });

                    self.publish(miner_event);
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
                            miner: Some(MinerKind::Points),
                            ..EventContext::channel(&login)
                        });

                    self.publish(miner_event);
                }
            }
        }
    }
}
