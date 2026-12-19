use super::*;

// ! The journal's `reason` for a day counted, a day out of reach, or for a daily watch badge
// held back.
const DAY_WATCHED: &str = "DAY_WATCHED";
const DAY_MISSED: &str = "DAY_MISSED";
const BADGE_NOT_OWNED: &str = "BADGE_NOT_OWNED";
const BADGE_ON_TWITCH: &str = "BADGE_ON_TWITCH";
const BADGE_UNKNOWN: &str = "BADGE_UNKNOWN";

impl<T: TwitchApi> AccountMiner<T> {
    // ! From the badge list, the owned badges and the days counted; nothing before the owned
    // badges were first read.
    pub(super) async fn refresh_daily_goals(&mut self) {
        if self.badges_read_at.is_none() {
            return;
        }

        let badges = self.context.badges.read().await;

        self.daily_goals = daily_watch::goals(
            &badges.badges,
            &OwnedBadges::new(&self.owned_badges),
            &self.daily_progress,
            Timestamp::now(),
        );

        drop(badges);

        self.tell_daily_locked();
    }

    // ! One minute some slot watched: a day whose minutes are all in is stored and told.
    pub(super) async fn count_daily_minute(&mut self) {
        let evolutions = self.settings.badges.evolutions;

        if !daily_watch::due(&self.daily_goals, evolutions) {
            return;
        }

        let watched =
            self.daily_progress
                .note_minute(&self.daily_goals, evolutions, Timestamp::now());

        if !watched.is_empty() {
            self.store_daily_progress();
        }

        for day in watched {
            let title = &day.badge.title;
            let event = self
                .emit(
                    EventKind::Info,
                    format!("{title}: day {} of {} watched", day.days_done, day.days),
                )
                .context(EventContext {
                    miner: Some(MinerKind::Badges),
                    badge: Some(title.clone()),
                    badge_key: Some(day.badge.key()),
                    current: Some(day.days_done),
                    required: Some(day.days),
                    reason: Some(DAY_WATCHED.to_owned()),
                    ..EventContext::default()
                });

            self.publish(event);
        }

        self.refresh_daily_goals().await;
    }

    // ! With nothing watched, a day whose minutes no longer fit before midnight UTC is told
    // once: a Drops-only account with nobody live otherwise watches nothing without a word.
    pub(super) fn tell_daily_missed(&mut self, watching: bool, now: Timestamp) {
        if watching {
            return;
        }

        let missed = self.daily_progress.missed_today(
            &self.daily_goals,
            self.settings.badges.evolutions,
            now,
        );

        if missed.is_empty() {
            return;
        }

        self.store_daily_progress();

        for goal in missed {
            let title = &goal.badge.title;
            let event = self
                .emit(
                    EventKind::Info,
                    format!(
                        "{title}: today's {} minutes can no longer be watched, nobody this account may watch was live long enough",
                        goal.required_minutes
                    ),
                )
                .context(EventContext {
                    miner: Some(MinerKind::Badges),
                    badge: Some(title.clone()),
                    badge_key: Some(goal.key()),
                    required: Some(goal.required_minutes),
                    reason: Some(DAY_MISSED.to_owned()),
                    ..EventContext::default()
                });

            self.publish(event);
        }
    }

    fn store_daily_progress(&self) {
        let stored = serde_json::to_string(&self.daily_progress)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&daily_watch::store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the daily watch days could not be stored");
        }
    }

    // ! Each daily watch badge held back by the badge to own first is told once, and again only
    // once it was counted in between.
    fn tell_daily_locked(&mut self) {
        if !self.settings.badges.evolutions {
            return;
        }

        let locked: Vec<(DailyWatchGoal, &'static str)> = self
            .daily_goals
            .iter()
            .filter_map(|goal| {
                let evolution = goal.evolution.as_ref().filter(|e| !e.ready())?;
                let reason = match &evolution.from {
                    None => BADGE_UNKNOWN,
                    Some(_) if goal.unlock_url.is_some() => BADGE_ON_TWITCH,
                    Some(_) => BADGE_NOT_OWNED,
                };

                Some((goal.clone(), reason))
            })
            .collect();

        self.daily_locked_told
            .retain(|key| locked.iter().any(|(goal, _)| &goal.key() == key));

        for (goal, reason) in locked {
            if !self.daily_locked_told.insert(goal.key()) {
                continue;
            }

            let title = &goal.badge.title;
            let from = goal
                .evolution
                .as_ref()
                .and_then(|evolution| evolution.from.as_ref());
            let text = match (from, &goal.unlock_url) {
                (None, _) => format!(
                    "{title} is not farmed: the badge list does not name the badge it needs first"
                ),
                (Some(from), Some(url)) => format!(
                    "{title} is not farmed until this account owns {}, which Twitch gives on its own page: {url}",
                    from.title
                ),
                (Some(from), None) => format!(
                    "{title} is not farmed until this account owns {}",
                    from.title
                ),
            };
            let event = self.emit(EventKind::Info, text).context(EventContext {
                miner: Some(MinerKind::Badges),
                badge: from.map(|from| from.title.clone()),
                badge_key: Some(from.map_or_else(|| goal.key(), BadgeRef::key)),
                drop_name: Some(title.clone()),
                reason: Some(reason.to_owned()),
                ..EventContext::default()
            });

            self.publish(event);
        }
    }
}
