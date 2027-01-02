use super::*;
use crate::i18n;
use miner_kit::predictions::{BetTiming, PredictionSettings, Skip, Verdict, MIN_PREDICTION_POINTS};
use miner_kit::predictions::{NoBet, PredictionBet};

// ! Said once, at the close, whatever the timing.
const HELD_SKIPS: [Skip; 7] = [
    Skip::TitleFiltered,
    Skip::OutcomeNotFound,
    Skip::OutcomeAmbiguous,
    Skip::NoRule,
    Skip::RuleNotDrawn,
    Skip::OddsTooLow,
    Skip::NothingToWin,
];

// ! A failure that proves the bet did not go: refused, or never sent. Any other may hide one
// Twitch took, whose stake stays counted.
pub(super) fn surely_not_taken(error: &Error) -> bool {
    match error {
        Error::Unauthorized
        | Error::InvalidRequest(_)
        | Error::Transport(NetworkErrorKind::Connect) => true,
        Error::Gql { .. } => !twitch::transient(error),
        Error::Status(status) => status.is_client_error() && *status != StatusCode::REQUEST_TIMEOUT,
        _ => false,
    }
}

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
        self.held_bets.remove(&event.id);

        if self.no_bets_told.get(&event.id) == Some(&skip) {
            return;
        }

        self.no_bets_told.insert(event.id.clone(), skip);
        self.record_prediction(|store, account| {
            store.record_prediction_skip(account, &event.id, skip)
        });
        self.keep_no_bet(
            event,
            login,
            NoBet {
                skip,
                balance: context.balance,
                count: context.count.map(i64::from),
                required: context.required,
            },
        );

        let mut line = self
            .emit(EventKind::PredictionSkipped, String::new())
            .detail(event.title.clone())
            .context(EventContext {
                skip: Some(skip),
                prediction_id: Some(event.id.clone()),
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
            .any(|s| s.login == login && self.settings.bets_on(s));
        let skip = if betting {
            Skip::ClosedBeforeBetTime
        } else {
            Skip::PredictionsOff
        };

        self.no_bet(event, login, skip, EventContext::default());
    }

    fn hold_bet(&mut self, event: &PredictionEvent, skip: Skip, context: EventContext) {
        self.held_bets.insert(event.id.clone(), (skip, context));
    }

    // ! A bet that waited for its conditions to the end tells the last one missing.
    fn told_at_close(&mut self, event: &PredictionEvent, login: &str, queued: bool) {
        match self.held_bets.remove(&event.id) {
            Some((skip, context)) if !self.predictions_placed.contains_key(&event.id) => {
                self.no_bet(event, login, skip, context);
            }
            _ if queued => self.closed_unbet(event, login),
            _ => {}
        }
    }

    pub(super) fn consider_prediction(&mut self, event: PredictionEvent) {
        let login = self.streamer_login(&event.channel_id);

        self.predictions_seen
            .insert(event.id.clone(), tokio::time::Instant::now());

        if let Some(login) = &login {
            if self.records(login) {
                self.record_prediction(|store, account| {
                    store.record_prediction(account, login, &event, Timestamp::now())
                });
                self.keep_snapshot(login, &event);
            }

            self.virtual_seen(login, &event);
        }

        if event.ended() {
            self.count_end(&event);
        } else {
            self.give_up_bets(Some(&event));
        }

        if event.status != "ACTIVE" {
            let queued = self.pending_bets.iter().any(|(p, _)| p.id == event.id);

            self.pending_bets.retain(|(p, _)| p.id != event.id);
            self.bets_tried.remove(&event.id);

            if let Some(login) = login.as_deref() {
                self.told_at_close(&event, login, queued);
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
        let betting = self.settings.bets_on(settings)
            && !self.predictions_placed.contains_key(&event.id)
            && !self.betting.has_bet(&event.id);

        if !(betting || self.settings.channel_points.records_predictions(settings))
            || self.bets_tried.contains(&event.id)
        {
            return;
        }

        // ! Where nothing bets, at the time a bet goes by default.
        let due = self
            .settings
            .channel_points
            .real_strategy(settings)
            .map_or_else(
                || predictions::bet_time(&event, &PredictionSettings::default()),
                |strategy| predictions::bet_time(&event, &strategy.predictions),
            );

        if let Some(pending) = self.pending_bets.iter_mut().find(|(p, _)| p.id == event.id) {
            pending.0 = event;
        } else {
            self.pending_bets.push((event, due));
        }
    }

    pub(super) fn next_bet_at(&mut self) -> Option<tokio::time::Instant> {
        let pending = self.pending_bets.iter().map(|(_, at)| *at).min();
        let due = pending
            .into_iter()
            .chain(self.next_virtual_bet_at())
            .min()?;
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

        self.place_virtual_bets(platform_now);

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
                self.told_at_close(&event, &login, true);

                continue;
            }

            let Some((strategy_id, settings, streamer_on)) = self
                .settings
                .channel_points
                .streamers
                .iter()
                .find(|s| s.login == login)
                .map(|s| {
                    let (id, settings) = self
                        .settings
                        .channel_points
                        .real_strategy(s)
                        .map(|strategy| (strategy.id.clone(), strategy.predictions.clone()))
                        .unwrap_or_default();
                    let settings = PredictionSettings {
                        enabled: self.settings.bets_on(s),
                        ..settings
                    };

                    (id, settings, s.enabled)
                })
            else {
                continue;
            };
            let balance = self
                .streamer_points
                .get(&login)
                .map(|p| p.balance)
                .unwrap_or(0);
            // ! A bet that waits for its conditions has its time once it goes.
            let waits = settings.enabled && settings.timing == BetTiming::WhenReady;

            if !waits {
                self.record_prediction(|store, account| {
                    store.record_prediction_bet_time(account, &event, now)
                });
            }

            self.read_betting_again(now);

            if self.predictions_placed.contains_key(&event.id) || self.betting.has_bet(&event.id) {
                self.bets_tried.insert(event.id.clone());

                continue;
            }

            // ! Checked at the bet time, not when queued: a pause, the quiet
            // window or a streamer turned off since then spends nothing.
            if settings.enabled && (!streamer_on || !self.effectively_mining()) {
                self.bets_tried.insert(event.id.clone());
                self.keep_no_look(&login, &event, &settings, balance);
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
                    self.quest_offers.view(),
                    now,
                )
            }) {
                self.bets_tried.insert(event.id.clone());
                self.keep_no_look(&login, &event, &settings, balance);
                self.no_bet(&event, &login, Skip::Excluded, EventContext::default());

                continue;
            }

            if settings.enabled && self.bets_refused_on(&login) {
                self.bets_tried.insert(event.id.clone());
                self.keep_no_look(&login, &event, &settings, balance);
                self.record_prediction(|store, account| {
                    store.record_prediction_skip(account, &event.id, Skip::BetFailed)
                });
                self.keep_no_bet(&event, &login, NoBet::plain(Skip::BetFailed));

                continue;
            }

            let room = if settings.enabled {
                match self.bet_room(&event, &login, &settings) {
                    Ok(room) => room,
                    Err(skip) => {
                        self.bets_tried.insert(event.id.clone());
                        self.keep_no_look(&login, &event, &settings, balance);
                        self.no_bet(&event, &login, skip, EventContext::default());

                        continue;
                    }
                }
            } else {
                None
            };

            let seen_at = self
                .predictions_seen
                .get(&event.id)
                .copied()
                .unwrap_or_else(tokio::time::Instant::now);
            let (verdict, checks) = self.decide_bet(&event, &settings, balance, room, seen_at);
            let last_look = verdict.is_final(&settings);

            self.keep_decision(&login, &event, &settings, &checks);

            let decision = match verdict {
                Verdict::Bet(decision) => decision,
                Verdict::TooFewBettors { bettors, minimum } => {
                    let context = EventContext {
                        count: Some(u32::try_from(bettors).unwrap_or(u32::MAX)),
                        required: Some(minimum),
                        ..EventContext::default()
                    };

                    if last_look {
                        self.bets_tried.insert(event.id.clone());
                        self.no_bet(&event, &login, Skip::TooFewBettors, context);
                    } else {
                        self.hold_bet(&event, Skip::TooFewBettors, context);
                    }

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

                    if waits || HELD_SKIPS.contains(&skip) {
                        self.hold_bet(&event, skip, context);
                    } else {
                        self.no_bet(&event, &login, skip, context);
                    }

                    continue;
                }
            };

            self.bets_tried.insert(event.id.clone());
            self.held_bets.remove(&event.id);

            if waits {
                self.record_prediction(|store, account| {
                    store.record_prediction_bet_time(account, &event, now)
                });
            }

            if !self.stake_written(
                &event,
                &login,
                &strategy_id,
                &settings,
                &decision.outcome_id,
                decision.points,
            ) {
                self.context.own_bets.refused(&event.id, &self.id);
                self.no_bet(
                    &event,
                    &login,
                    Skip::LossCountUnread,
                    EventContext::default(),
                );

                continue;
            }

            match self
                .client
                .make_prediction(&event.id, &decision.outcome_id, decision.points)
                .await
            {
                Ok(()) => {
                    self.bets_accepted_on(&login);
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
                    self.stake_confirmed(&event.id, decision.points);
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
                            odds: Some(predictions::odds_after(
                                &event,
                                decision.outcome_index,
                                decision.points,
                            )),
                            ..EventContext::channel(&login)
                        })
                        .site(site);

                    self.publish(miner_event);
                }
                Err(Error::Gql { code, .. }) if refused_account(&code).is_some() => {
                    self.stake_refused(&event.id);
                    self.record_prediction(|store, account| {
                        store.record_prediction_skip(account, &event.id, Skip::BetFailed)
                    });
                    self.keep_no_bet(&event, &login, NoBet::plain(Skip::BetFailed));
                    self.bets_refused_here(&login, &code);
                }
                Err(Error::Gql { code, .. })
                    if PREDICTION_CLOSED.iter().any(|part| code.contains(part)) =>
                {
                    tracing::debug!(account = %self.login, channel = %login, %code, "bet refused: the prediction closed first");
                    self.stake_refused(&event.id);
                    self.no_bet(&event, &login, Skip::BetRefused, EventContext::default());
                }
                Err(error) => {
                    if surely_not_taken(&error) {
                        self.stake_refused(&event.id);
                    }

                    self.record_prediction(|store, account| {
                        store.record_prediction_skip(account, &event.id, Skip::BetFailed)
                    });
                    self.keep_no_bet(&event, &login, NoBet::plain(Skip::BetFailed));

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
    fn bets_category(&self, login: &str) -> Option<String> {
        self.channel_by_login(login)
            .and_then(|channel| channel.category.as_ref())
            .map(|category| category.id.clone())
    }

    fn bets_refused_on(&self, login: &str) -> bool {
        let category = self.bets_category(login);

        self.bets_refused.iter().any(|((_, of), at)| {
            (of.is_none() || *of == category) && at.elapsed() < BETS_REFUSED_WAIT
        })
    }

    // ! What a bet that goes through proves: the account may bet, and in this category. Another
    // category's refusal stands.
    fn bets_accepted_on(&mut self, login: &str) {
        let category = self.bets_category(login);

        self.bets_refused
            .retain(|(_, of), _| of.is_some() && *of != category);
    }

    fn bets_refused_here(&mut self, login: &str, code: &str) {
        let Some(notice) = refused_account(code) else {
            return;
        };
        let category = self
            .bets_category(login)
            .filter(|_| code == CATEGORY_REGION_LOCKED);
        let told = self
            .bets_refused
            .insert((notice, category), tokio::time::Instant::now())
            .is_some();

        if told {
            tracing::debug!(account = %self.login, channel = %login, %code, "bets still refused");

            return;
        }

        let miner_event = self
            .emit(
                EventKind::Error,
                format!("Twitch refuses this account's bets ({code})"),
            )
            .context(EventContext {
                notice: Some(notice),
                miner: Some(MinerKind::Points),
                ..EventContext::channel(login)
            })
            .detail(code);

        self.publish(miner_event);
    }
}

const CATEGORY_REGION_LOCKED: &str = "CATEGORY_REGION_LOCKED";

// ! Asked before `PREDICTION_CLOSED`, whose `LOCKED` these codes hold too.
fn refused_account(code: &str) -> Option<Notice> {
    match code {
        "MUST_ACCEPT_TOS" => Some(Notice::BetTermsNotAccepted),
        "REGION_LOCKED" | CATEGORY_REGION_LOCKED => Some(Notice::BetRegionLocked),
        _ => None,
    }
}
