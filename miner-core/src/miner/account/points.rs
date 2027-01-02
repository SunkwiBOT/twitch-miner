use super::*;

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) async fn contribute_goals(&mut self, now: tokio::time::Instant) {
        if !self.settings.farms_points() {
            return;
        }

        let due: Vec<(String, String)> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|s| s.enabled && s.community_goals)
            .filter_map(|s| {
                let channel = self.streamer_channels.get(&s.login).filter(|c| c.live)?;
                Some((s.login.clone(), channel.id.clone()))
            })
            .filter(|(login, _)| {
                self.goals_at
                    .get(login)
                    .is_none_or(|at| now.duration_since(*at) >= GOALS_INTERVAL)
            })
            .collect();

        for (login, channel_id) in due {
            self.goals_at.insert(login.clone(), now);

            let goals = match self.client.community_goals(&login).await {
                Ok(goals) => goals,
                Err(error) => {
                    self.handle_error(error).await;
                    continue;
                }
            };

            let open: Vec<Goal> = goals.into_iter().filter(Goal::open).collect();

            self.goals_left.remove(&login);

            if open.is_empty() {
                continue;
            }

            let given = match self.client.goal_contributions(&login).await {
                Ok(given) => given,
                Err(error) => {
                    self.handle_error(error).await;
                    continue;
                }
            };

            for goal in open {
                let balance = self.streamer_points.get(&login).map_or(0, |p| p.balance);
                let left_for_user =
                    goal.per_stream_user_maximum - given.get(&goal.id).copied().unwrap_or(0);
                let left = (goal.amount_needed - goal.points_contributed).min(left_for_user);
                let amount = left.min(balance);

                if left > 0 {
                    *self.goals_left.entry(login.clone()).or_default() += left;
                }

                if amount <= 0 {
                    continue;
                }

                match self
                    .client
                    .contribute_goal(&channel_id, &goal.id, amount)
                    .await
                {
                    Ok(()) => {
                        self.spent_here(&login, amount);

                        if let Some(left) = self.goals_left.get_mut(&login) {
                            *left -= amount;
                        }

                        let name = self.channel_name(&login);
                        let event = self
                            .emit(
                                EventKind::GoalContributed,
                                format!(
                                    "{amount} points given to the goal {} of {name}",
                                    goal.title
                                ),
                            )
                            .context(EventContext {
                                points: Some(amount),
                                goal: Some(goal.title.clone()),
                                ..EventContext::channel(&login)
                            });

                        self.publish(event);
                    }
                    Err(error) => self.handle_error(error).await,
                }
            }
        }
    }

    pub(super) fn streak_bonus_paid(&mut self, login: &str) {
        let Some(broadcast) = self
            .streamer_channels
            .get(login)
            .and_then(|channel| channel.broadcast_id.clone())
        else {
            return;
        };

        let bonus = self
            .streak_bonuses
            .entry(login.to_owned())
            .or_insert_with(|| StreakBonus::new(&broadcast));

        if bonus.broadcast_id != broadcast {
            *bonus = StreakBonus::new(&broadcast);
        }

        bonus.paid_at = Some(Timestamp::now());
    }

    // ! The bonuses paid before the miner started, or to a watch elsewhere, as the streaks just
    // read tell them.
    pub(super) async fn settle_extended_streaks(&mut self, logins: &[String]) -> Result<()> {
        let now = Timestamp::now();
        let extended: Vec<(&String, Timestamp)> = logins
            .iter()
            .filter_map(|login| {
                let at = self
                    .streamer_points
                    .get(login)?
                    .streak
                    .as_ref()?
                    .extended_at?;

                self.streak_bonuses
                    .get(login)
                    .is_some_and(|bonus| bonus.pending())
                    .then_some((login, at))
            })
            .collect();
        let unknown: Vec<String> = extended
            .iter()
            .filter(|(login, _)| self.streak_bonuses[*login].started_at.is_none())
            .filter_map(|(login, _)| self.streamer_channels.get(*login))
            .map(|channel| channel.id.clone())
            .collect();

        if !unknown.is_empty() {
            match self.client.stream_starts(&unknown).await {
                Ok(starts) => {
                    for bonus in self.streak_bonuses.values_mut() {
                        if let Some(at) = starts.get(&bonus.broadcast_id) {
                            bonus.started_at = Some(*at);
                        }
                    }
                }
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) => {
                    tracing::debug!(account = %self.login, %error, "the starts of the streams were not read")
                }
            }
        }

        for (login, at) in extended {
            if let Some(bonus) = self.streak_bonuses.get_mut(login) {
                bonus.streak_extended(at, now);
            }
        }

        Ok(())
    }

    // ! Twitch pays the streak bonus to a Drops watch too, but never to a video alone: its window
    // is the minutes any slot reports on this broadcast.
    pub(super) fn streak_watch_counted(&mut self, index: usize) {
        let channel = &self.slots[index].channel;

        if let Some(bonus) = self
            .streak_bonuses
            .get_mut(&channel.login)
            .filter(|bonus| channel.broadcast_id.as_ref() == Some(&bonus.broadcast_id))
        {
            bonus.minute_counted(Timestamp::now());
        }
    }

    pub(super) fn settle_streak_bonuses(&mut self, now: Timestamp) {
        for (login, bonus) in &mut self.streak_bonuses {
            bonus.renew(now);

            if bonus.paid_at.is_none() && !bonus.given_up && bonus.window_passed() {
                bonus.given_up = true;

                tracing::debug!(
                    account = %self.login,
                    channel = %login,
                    "no watch streak bonus on this broadcast within {} minutes",
                    scheduler::STREAK_BONUS_MINUTES
                );
            }
        }
    }

    pub(super) fn drop_channel(&self, channel_id: &str) -> Option<&Channel> {
        self.slots
            .iter()
            .filter(|slot| matches!(slot.purpose, SlotPurpose::Drop { .. }))
            .map(|slot| &slot.channel)
            .find(|channel| channel.id == channel_id)
    }

    // ! « Claim the bonus chests on the Drop or badge channel »: the
    // Drops slot's channel whose bonus chests this account claims.
    pub(super) fn bonus_chest_channel(&self, channel_id: &str) -> Option<&Channel> {
        let chests = self.settings.drops.bonus_chests;

        self.drop_channel(channel_id)
            .filter(|channel| match chests {
                BonusChests::Always => true,
                BonusChests::Followed => self
                    .followed
                    .iter()
                    .any(|followed| followed.login == channel.login),
                BonusChests::Never => false,
            })
    }

    // ! A channel off the list whose points count all the same: a followed
    // channel a points slot watches, or the Drops slot's channel, whatever
    // `bonus_chests` says (Twitch credits it anyway).
    pub(super) fn unlisted_points_channel(&self, channel_id: &str) -> Option<&Channel> {
        self.slots
            .iter()
            .find(|slot| {
                slot.channel.id == channel_id
                    && matches!(
                        slot.purpose,
                        SlotPurpose::Points {
                            reason: PointsReason::Followed | PointsReason::DailyWatch,
                        }
                    )
            })
            .map(|slot| &slot.channel)
            .or_else(|| self.drop_channel(channel_id))
    }

    pub(super) fn balance_read(&mut self, login: &str, balance: i64) {
        let listed = self
            .settings
            .channel_points
            .streamers
            .iter()
            .any(|s| s.login == login);

        if !listed {
            return;
        }

        let read = balance - self.own_spends.pending(login);
        let points = self.streamer_points.entry(login.to_owned()).or_default();

        if points.balance != read || points.balance_unknown {
            points.balance = read;
            points.balance_unknown = false;
            self.push_snapshot();
        }
    }

    pub(super) fn spent_here(&mut self, login: &str, amount: i64) {
        if let Some(points) = self.streamer_points.get_mut(login) {
            points.balance -= amount;
        }

        self.own_spends.add(login, amount);
    }

    pub(super) fn channel_name(&self, login: &str) -> String {
        self.streamer_channels
            .get(login)
            .or_else(|| {
                self.slots
                    .iter()
                    .map(|s| &s.channel)
                    .find(|c| c.login == login)
            })
            .map(|c| c.display_name.clone())
            .unwrap_or_else(|| login.to_owned())
    }

    // ! The follow list serves the Drops slot's channel (which one, and its points on followed
    // channels only) and the followed channels watched when no listed streamer fills a points slot.
    pub(super) async fn refresh_follows(&mut self, now: tokio::time::Instant) {
        let drops = &self.settings.drops;
        let farms_drops = self.settings.farms_campaigns();
        let preferred = drops.followed_first && farms_drops;
        let for_points = drops.bonus_chests == BonusChests::Followed && farms_drops;
        let fallback = self.follows_fallback();

        if !fallback {
            self.followed_live.clear();
        }

        if !preferred {
            self.followed_on_air.clear();
        }

        if !preferred && !fallback {
            self.followed_live_at = None;
        }

        if !preferred && !for_points && !fallback {
            self.follows_retry.forget();

            return;
        }

        if !self.follows_retry.due(now) {
            return;
        }

        match self.read_followed(now, preferred, fallback).await {
            Ok(()) => {
                self.follows_retry.succeeded(now);
            }
            Err(error) if fallback || error == Error::Unauthorized => {
                self.follows_retry
                    .failed(now, FOLLOWED_LIVE_INTERVAL, retried(&error));
                self.handle_error(error).await;
            }
            // ! A Drop is watched all the same, on another channel.
            Err(error) => {
                self.follows_retry.failed(now, FOLLOWED_LIVE_INTERVAL, None);

                tracing::info!(account = %self.login, %error, "the followed channels could not be read");
            }
        }
    }

    async fn read_followed(
        &mut self,
        now: tokio::time::Instant,
        preferred: bool,
        fallback: bool,
    ) -> Result<()> {
        self.read_follows(now).await?;

        let due = self
            .followed_live_at
            .is_none_or(|at| now.duration_since(at) >= FOLLOWED_LIVE_INTERVAL);

        if (preferred || fallback) && due {
            let live = self.read_followed_live().await?;

            if preferred {
                self.followed_on_air.clone_from(&live);
            }

            if fallback {
                self.followed_live = self.without_points_off(live).await?;
            }

            self.followed_live_at = Some(now);
        }

        Ok(())
    }

    pub(super) async fn read_follows(&mut self, now: tokio::time::Instant) -> Result<()> {
        if self
            .followed_at
            .is_some_and(|at| now.duration_since(at) < FOLLOWS_INTERVAL)
        {
            return Ok(());
        }

        let read = self.client.follows(FOLLOWS_MAX).await?;

        self.followed = read
            .channels
            .into_iter()
            .map(|channel| ChannelRef {
                id: channel.id,
                login: channel.login,
                display_name: channel.display_name,
            })
            .collect();
        self.followed_at = Some(now);
        self.followed_live_at = None;

        Ok(())
    }

    pub(super) fn follows_fallback(&self) -> bool {
        self.settings.channel_points.follows.enabled && self.settings.farms_points()
    }

    // ! The first followed channels in follow order, the listed streamers left
    // out: they are read with the list already.
    async fn read_followed_live(&self) -> Result<Vec<Channel>> {
        let listed: HashSet<&str> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|s| s.login.as_str())
            .collect();
        let candidates: Vec<String> = self
            .followed
            .iter()
            .filter(|channel| !self.settings.exclusions.excludes_channel(&channel.id))
            .map(|channel| &channel.login)
            .filter(|login| !listed.contains(login.as_str()))
            .take(FOLLOWED_LIVE_MAX)
            .cloned()
            .collect();

        if candidates.is_empty() {
            return Ok(Vec::new());
        }

        let mut read = self.client.channels(&candidates).await?;

        self.context.box_arts.fill(&mut read.channels);

        Ok(candidates
            .iter()
            .filter_map(|login| {
                read.channels
                    .iter()
                    .find(|channel| &channel.login == login && channel.live)
            })
            .cloned()
            .collect())
    }

    // ! The followed channels are watched in this order: read from the first until enough of them
    // give channel points to fill every slot. One whose answer is lost keeps its place.
    async fn without_points_off(&self, live: Vec<Channel>) -> Result<Vec<Channel>> {
        let mut kept = Vec::with_capacity(live.len());
        let mut earning = 0;
        let campaigns: Vec<Campaign> = self.campaigns.values().cloned().collect();
        let now = Timestamp::now();
        let watchable = |channel: &Channel| {
            !self.kept_off(&channel.id)
                && scheduler::points_pause(
                    &self.settings,
                    &campaigns,
                    channel,
                    Some(self.quest_offers.view()),
                    now,
                )
                .is_none()
        };

        for channel in live {
            if earning < scheduler::SPADE_SESSIONS && watchable(&channel) {
                match self.client.points_context(&channel.login).await {
                    Ok(Some(context)) if !context.enabled => continue,
                    Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                    Ok(_) | Err(_) => earning += 1,
                }
            }

            kept.push(channel);
        }

        Ok(kept)
    }

    // ! A channel's watch settings: its own entry of the list, else the
    // followed channels' setup while a slot watches it as one.
    pub(super) fn watch_settings(&self, channel_id: &str) -> Option<StreamerSettings> {
        if let Some(login) = self.streamer_login(channel_id) {
            return self
                .settings
                .channel_points
                .streamers
                .iter()
                .find(|s| s.login == login)
                .cloned();
        }

        self.slots
            .iter()
            .find(|slot| {
                slot.channel.id == channel_id
                    && matches!(
                        slot.purpose,
                        SlotPurpose::Points {
                            reason: PointsReason::Followed | PointsReason::DailyWatch,
                        }
                    )
            })
            .map(|slot| {
                self.settings
                    .channel_points
                    .follows
                    .streamer(&slot.channel.login)
            })
    }
}
