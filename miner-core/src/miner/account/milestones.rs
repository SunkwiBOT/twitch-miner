use super::*;

use crate::config::{Milestone, MilestoneAction, MilestoneKind};

// ! By streamer login; none when the store could not be read.
pub(super) fn stored(
    store: &Store,
    account_id: &str,
    login: &str,
) -> Option<HashMap<String, Vec<ReachedMilestone>>> {
    match store.reached_milestones(account_id) {
        Ok(rows) => {
            let mut reached: HashMap<String, Vec<ReachedMilestone>> = HashMap::new();

            for (streamer, milestone) in rows {
                reached.entry(streamer).or_default().push(milestone);
            }

            Some(reached)
        }
        Err(error) => {
            tracing::warn!(account = %login, %error, "the reached milestones could not be read");

            None
        }
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) fn reached(&self, login: &str, milestone: &Milestone) -> Option<&ReachedMilestone> {
        self.milestones_reached
            .get(login)?
            .iter()
            .find(|reached| reached.kind == milestone.kind && reached.value == milestone.value)
    }

    // ! Where the streamer's reached milestones put it in the points order:
    // the strongest of their actions.
    pub(super) fn watch_tier(&self, streamer: &StreamerSettings) -> WatchTier {
        let action = streamer
            .milestones
            .iter()
            .filter(|milestone| self.reached(&streamer.login, milestone).is_some())
            .map(|milestone| milestone.action)
            .min();

        match action {
            Some(MilestoneAction::Stop) => WatchTier::Stopped,
            Some(MilestoneAction::Alone) => WatchTier::Alone,
            Some(MilestoneAction::Last) => WatchTier::Lowered,
            Some(MilestoneAction::Keep) | None => WatchTier::Listed,
        }
    }

    // ! A streak goal reached there acts on the channel: its streak is no longer watched for.
    pub(super) fn streak_goal_acts(&self, streamer: &StreamerSettings) -> bool {
        streamer.milestones.iter().any(|milestone| {
            milestone.kind == MilestoneKind::Streak
                && milestone.action != MilestoneAction::Keep
                && self.reached(&streamer.login, milestone).is_some()
        })
    }

    // ! A goal under way on the channel: a community goal this account gives to and still can, as
    // last read while the channel is live, or a channel points milestone of the user's not reached
    // yet. A watch streak milestone never counts: watching longer does not bring it closer.
    pub(super) fn goal_pending(&self, streamer: &StreamerSettings) -> bool {
        let community = streamer.community_goals
            && self
                .goals_left
                .get(&streamer.login)
                .is_some_and(|left| *left > 0)
            && self
                .streamer_channels
                .get(&streamer.login)
                .is_some_and(|channel| channel.live);

        community
            || (self.may_earn_points(&streamer.login)
                && streamer.milestones.iter().any(|milestone| {
                    milestone.kind == MilestoneKind::Points
                        && self.reached(&streamer.login, milestone).is_none()
                }))
    }

    // ! False once the channel was read with its channel points turned off.
    fn may_earn_points(&self, login: &str) -> bool {
        !self.points_at.contains_key(login)
            || self
                .streamer_points
                .get(login)
                .is_some_and(|points| points.enabled)
    }

    // ! DropsAlerts last of the list comes after everything, but while a goal is under way there:
    // it then ranks as any other channel of the list.
    pub(super) fn points_tier(&self, streamer: &StreamerSettings) -> WatchTier {
        let points = &self.settings.channel_points;
        let fallback = streamer.login == SUPPORT_LOGIN
            && points.support_last()
            && !(points.goal_priority && self.goal_pending(streamer));

        if !self.may_earn_points(&streamer.login) {
            WatchTier::PointsOff
        } else if fallback {
            WatchTier::Support
        } else {
            self.watch_tier(streamer)
        }
    }

    // ! A channel points milestone whose balance dropped under it again (a
    // reward redeemed, a bet) starts over, and its channel is farmed again.
    // Only told for a live channel: its balance is then fresh, and an offline
    // one would not be watched anyway.
    fn resume_milestones(&mut self) {
        let mut under: Vec<(String, u32, i64)> = Vec::new();

        for (login, reached) in &self.milestones_reached {
            let live = self
                .streamer_channels
                .get(login)
                .is_some_and(|channel| channel.live);
            let Some(points) = self.streamer_points.get(login).filter(|_| live) else {
                continue;
            };

            under.extend(
                reached
                    .iter()
                    .filter(|mark| {
                        mark.kind == MilestoneKind::Points && points.balance < i64::from(mark.value)
                    })
                    .map(|mark| (login.clone(), mark.value, points.balance)),
            );
        }

        for (login, value, balance) in under {
            self.forget_reached(&login, MilestoneKind::Points, value);

            let name = self.channel_name(&login);
            let event = self
                .emit(
                    EventKind::Info,
                    format!(
                        "Channel points farmed again on {name}: its balance of {balance} dropped under its goal of {value}"
                    ),
                )
                .context(EventContext {
                    notice: Some(Notice::GoalResumed),
                    balance: Some(balance),
                    points: Some(i64::from(value)),
                    ..EventContext::channel(&login)
                });

            self.publish(event);
        }
    }

    fn forget_reached(&mut self, login: &str, kind: MilestoneKind, value: u32) {
        if let Err(error) = self
            .context
            .store
            .forget_milestone(&self.id, login, kind, value)
        {
            tracing::warn!(account = %self.login, channel = %login, %error, "a milestone could not be forgotten");
        }

        if let Some(reached) = self.milestones_reached.get_mut(login) {
            reached.retain(|mark| !(mark.kind == kind && mark.value == value));

            if reached.is_empty() {
                self.milestones_reached.remove(login);
            }
        }
    }

    // ! Each milestone acts once: it is recorded before it notifies, and a
    // recorded one is not checked again until it starts over.
    pub(super) fn check_milestones(&mut self, now: Timestamp) {
        self.resume_milestones();

        let mut due: Vec<(String, Milestone, u64)> = Vec::new();

        for streamer in &self.settings.channel_points.streamers {
            let Some(points) = self.streamer_points.get(&streamer.login) else {
                continue;
            };

            for milestone in &streamer.milestones {
                let current = match milestone.kind {
                    MilestoneKind::Points => u64::try_from(points.balance).unwrap_or(0),
                    MilestoneKind::Streak => points
                        .streak
                        .as_ref()
                        .map_or(0, |streak| u64::from(streak.count)),
                };

                if current >= u64::from(milestone.value)
                    && self.reached(&streamer.login, milestone).is_none()
                {
                    due.push((streamer.login.clone(), *milestone, current));
                }
            }
        }

        for (login, milestone, current) in due {
            let reached = ReachedMilestone {
                kind: milestone.kind,
                value: milestone.value,
                reached_at: now,
            };

            if let Err(error) = self
                .context
                .store
                .record_milestone(&self.id, &login, &reached)
            {
                tracing::warn!(account = %self.login, channel = %login, %error, "a reached milestone could not be saved");
            }

            self.milestones_reached
                .entry(login.clone())
                .or_default()
                .push(reached);

            tracing::info!(
                account = %self.login,
                channel = %login,
                kind = ?milestone.kind,
                value = milestone.value,
                "milestone reached"
            );

            if milestone.notify {
                let name = self.channel_name(&login);
                let (title, points, count) = match milestone.kind {
                    MilestoneKind::Points => (
                        format!(
                            "Milestone reached on {name}: {} channel points",
                            milestone.value
                        ),
                        Some(i64::from(milestone.value)),
                        None,
                    ),
                    MilestoneKind::Streak => (
                        format!(
                            "Milestone reached on {name}: a watch streak of {}",
                            milestone.value
                        ),
                        None,
                        Some(milestone.value),
                    ),
                };
                let site = self
                    .channel_by_login(&login)
                    .filter(|_| milestone.kind == MilestoneKind::Points)
                    .map(|channel| SiteEventDetail::PointsGain {
                        points: PointsGainEvent {
                            reason: PointsGainReason::Milestone,
                            channel_id: channel.id.clone(),
                            channel_login: login.clone(),
                            gained: u64::from(milestone.value),
                            balance: Some(current),
                            milestone: Some(u64::from(milestone.value)),
                            prediction_id: None,
                        },
                    });
                let mut event =
                    self.emit(EventKind::MilestoneReached, title)
                        .context(EventContext {
                            points,
                            count,
                            ..EventContext::channel(&login)
                        });

                event.site.extend(site);

                self.publish(event);
            }
        }
    }

    // ! A milestone changed or removed starts over: its reached mark goes.
    pub(super) fn forget_changed_milestones(&mut self) {
        let streamers = &self.settings.channel_points.streamers;
        let mut gone: Vec<(String, MilestoneKind, u32)> = Vec::new();

        for (login, reached) in &self.milestones_reached {
            let kept = streamers.iter().find(|s| &s.login == login);

            for mark in reached {
                let still = kept.is_some_and(|streamer| {
                    streamer
                        .milestones
                        .iter()
                        .any(|m| m.kind == mark.kind && m.value == mark.value)
                });

                if !still {
                    gone.push((login.clone(), mark.kind, mark.value));
                }
            }
        }

        for (login, kind, value) in gone {
            self.forget_reached(&login, kind, value);
        }
    }
}
