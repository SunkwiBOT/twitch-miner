use super::*;

use std::borrow::Cow;

impl<T: TwitchApi> AccountMiner<T> {
    // ! A channel turned off in the list is not a followed one either.
    fn followed_logins(&self) -> impl Iterator<Item = &str> {
        let off: HashSet<&str> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| !streamer.enabled)
            .map(|streamer| streamer.login.as_str())
            .collect();

        self.followed
            .iter()
            .map(|channel| channel.login.as_str())
            .filter(move |login| !off.contains(login))
    }

    // ! A listed channel would start being watched for its points: a place is free.
    fn fills_a_place(&self, plan: &scheduler::Plan) -> bool {
        plan.slots.iter().any(|wanted| {
            matches!(wanted.purpose, SlotPurpose::Points { .. })
                && !self
                    .slots
                    .iter()
                    .any(|slot| slot.channel.id == wanted.channel.id)
        })
    }

    // ! Everything a plan of this account reads, whatever the plan is for.
    fn farm_input<'a>(
        &'a self,
        settings: &'a AccountSettings,
        owned: &'a [CategoryEntry],
        balances: Option<&'a KeptBalances>,
        now: Timestamp,
    ) -> scheduler::FarmInput<'a> {
        scheduler::FarmInput::new(settings, owned, self.context.spread_rank)
            .with_balances(balances)
            .with_pauses(self.pauses(now))
            .with_own_channel(&self.id)
            .with_followed(self.followed_logins())
            .with_offers(self.quest_offers.view())
    }

    // ! The quiet hours to come, until the last campaign ends.
    pub(super) fn pauses(&self, now: Timestamp) -> miner_kit::pauses::Pauses {
        let last = self
            .campaigns
            .values()
            .map(|campaign| campaign.ends_at)
            .max();

        self.context
            .quiet_hours
            .borrow()
            .pauses(now, last.unwrap_or(now))
    }

    pub(super) async fn apply_plan(&mut self, now: Timestamp) {
        self.settle_streak_bonuses(now);
        self.check_milestones(now);
        self.place_creators();

        let campaigns: Vec<Campaign> = self.campaigns.values().cloned().collect();
        setaside::expire(&mut self.set_aside, now);
        let aside = setaside::active(&self.set_aside, now);
        // ! A cooldown that ends while the channel watched instead is still
        // earning minutes is kept: the plan would otherwise leave a working
        // channel for the higher-ranked one that never credited.
        let crediting_campaign = self
            .drop_minute_at
            .filter(|at| now.duration_since(*at).as_mins() < i64::from(CHANNEL_STALL_MINUTES))
            .and_then(|_| {
                self.slots.iter().find_map(|slot| match &slot.purpose {
                    SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id.clone()),
                    SlotPurpose::Points { .. } => None,
                })
            });
        self.cooled_channels.retain(|(campaign_id, _), until| {
            *until > now || crediting_campaign.as_ref() == Some(campaign_id)
        });
        self.forget_lapsed_bans(now);
        self.end_channel_breaks(now);
        self.lift_beside_fallback();

        let mut balances = std::mem::take(&mut self.balances);
        let mut plan = loop {
            let plan = self.plan_for(&campaigns, &aside, &mut balances, now);

            // ! Plans only tried: the balances they are ranked by are not kept.
            if self.end_needless_break(&plan, |miner| {
                miner.plan_for(&campaigns, &aside, &mut balances.clone(), now)
            }) {
                continue;
            }

            let starting: Vec<Channel> = plan
                .slots
                .iter()
                .filter(|wanted| !self.slots.iter().any(|s| s.channel.id == wanted.channel.id))
                .map(|wanted| wanted.channel.clone())
                .collect();

            if !self.note_bans(&starting, now).await {
                break plan;
            }
        };

        self.balances = balances;

        for item in &mut plan.queue {
            if item.blocked == Some(scheduler::QueueBlock::SetAside) {
                item.set_aside_stall_minutes = Some(PROGRESS_STALL_MINUTES);
            }
        }

        self.tell_owned_unfinishable(&campaigns, now);
        self.tell_campaigns_unlinked(&campaigns, &plan.left_out);
        self.last_queue = plan.queue.clone();
        self.last_left_out = plan.left_out.clone();
        self.last_capacity = plan.capacity;
        self.tell_passed_over(&plan.passed_over);
        self.tell_points_paused(&plan.points_paused);
        self.tell_own_channel_skipped(plan.own_channel_skipped.take());
        self.tell_daily_missed(!plan.slots.is_empty(), now);
        self.equip_for(&plan).await;

        let mut index = 0;

        while index < self.slots.len() {
            let wanted = plan.slots.iter().find(|wanted| {
                wanted.channel.id == self.slots[index].channel.id
                    && self.slots[index].purpose.keeps_stream(&wanted.purpose)
            });

            match wanted {
                Some(wanted) => {
                    let told = !self.slots[index].purpose.same_watch(&wanted.purpose);
                    let live = self.slots[index].channel.live;

                    self.slots[index].channel = wanted.channel.clone();
                    self.slots[index].channel.live &= live;
                    self.slots[index].purpose = wanted.purpose.clone();
                    self.set_signals(index, wanted.signals);

                    if told {
                        if let SlotPurpose::Drop {
                            campaign_id,
                            drop_id,
                        } = &wanted.purpose
                        {
                            if setaside::take_pending_retry(&mut self.set_aside, campaign_id) {
                                self.retry_campaign(campaign_id, drop_id);
                            }
                        }

                        let event = self.watch_started(&wanted.channel, &wanted.purpose);

                        self.publish(event);
                    }

                    index += 1;
                }
                None => {
                    let watched = &self.slots[index];
                    let live = watched.channel.live
                        && self
                            .streamer_channels
                            .get(&watched.channel.login)
                            .is_none_or(|channel| channel.live);
                    let reason = match self.left_by_choice(&watched.channel.id) {
                        Some(reason) => reason.to_owned(),
                        None => {
                            let gone = self.watch_gone(watched);

                            stop_reason(watched, live, &plan, &campaigns, now, gone)
                        }
                    };
                    let slot = self.slots.remove(index);
                    let event = self
                        .emit(
                            EventKind::WatchStopped,
                            format!("Stopped watching {} ({reason})", slot.channel.display_name),
                        )
                        .context(EventContext {
                            avatar: slot.channel.avatar_url.clone(),
                            miner: Some(miner_of(&slot.purpose, &self.campaigns)),
                            badgeless_quest: self.badgeless_watch(&slot.purpose),
                            ..EventContext::channel(&slot.channel.login)
                        });

                    self.publish(event);
                }
            }
        }

        for slot in &plan.slots {
            if self.slots.iter().any(|s| s.channel.id == slot.channel.id) {
                continue;
            }

            if let SlotPurpose::Drop {
                campaign_id,
                drop_id,
            } = &slot.purpose
            {
                if setaside::take_pending_retry(&mut self.set_aside, campaign_id) {
                    self.retry_campaign(campaign_id, drop_id);
                }
            }

            let event = self.watch_started(&slot.channel, &slot.purpose);

            self.publish(event);

            let playback = slot
                .signals
                .video()
                .then(|| Playback::new(&slot.channel.login));

            self.slots.push(ActiveSlot {
                channel: slot.channel.clone(),
                purpose: slot.purpose.clone(),
                signals: slot.signals,
                since: now,
                beacon: None,
                last_beacon_at: None,
                next_beacon: tokio::time::Instant::now(),
                playback,
                next_playback: tokio::time::Instant::now(),
                beacon_failures: 0,
                not_found_streak: 0,
                playback_failures: 0,
                failed_playback: Duration::ZERO,
                playback_accumulated: Duration::ZERO,
                credit_mark: None,
                replaceable: false,
            });
        }

        self.leave_recording_in_the_way();

        let leavable = self.leavable(&plan, now, |miner| {
            miner.plan_for(&campaigns, &aside, &mut miner.balances.clone(), now)
        });

        for slot in &mut self.slots {
            slot.replaceable = leavable.contains(&slot.channel.id);
        }
    }

    fn plan_for(
        &self,
        campaigns: &[Campaign],
        aside: &HashMap<String, Timestamp>,
        balances: &mut KeptBalances,
        now: Timestamp,
    ) -> scheduler::Plan {
        let live: HashMap<String, Vec<Channel>> = self
            .live_by_campaign
            .iter()
            .map(|(campaign_id, list)| {
                let kept = list
                    .iter()
                    .filter(|channel| {
                        !self
                            .cooled_channels
                            .contains_key(&(campaign_id.clone(), channel.id.clone()))
                            && !self.kept_off(&channel.id)
                    })
                    .cloned()
                    .collect();

                (campaign_id.clone(), kept)
            })
            .collect();
        let empty = PointsState::default();
        let followed: Vec<(&Channel, StreamerSettings)> = if self.follows_fallback() {
            self.followed_live
                .iter()
                .filter(|channel| !self.kept_off(&channel.id))
                .map(|channel| {
                    (
                        channel,
                        self.settings
                            .channel_points
                            .follows
                            .streamer(&channel.login),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        let mut states: Vec<StreamerState<'_>> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|s| StreamerState {
                settings: s,
                tier: self.points_tier(s),
                channel: self
                    .streamer_channels
                    .get(&s.login)
                    .filter(|channel| !self.kept_off(&channel.id)),
                points: self.streamer_points.get(&s.login).unwrap_or(&empty),
                streak_bonus: self
                    .streak_bonuses
                    .get(&s.login)
                    .filter(|_| !self.streak_goal_acts(s)),
                goal_pending: self.goal_pending(s),
            })
            .chain(followed.iter().map(|(channel, settings)| StreamerState {
                settings,
                tier: WatchTier::Followed,
                channel: Some(*channel),
                points: &empty,
                streak_bonus: None,
                goal_pending: false,
            }))
            .collect();
        let current = self.slots.iter().find_map(|s| match &s.purpose {
            SlotPurpose::Drop { campaign_id, .. } => Some(scheduler::CurrentDrop {
                campaign_id,
                channel_id: &s.channel.id,
            }),
            SlotPurpose::Points { .. } => None,
        });
        // ! `SlotsMode::SingleChannel` only: the login the single slot currently watches for
        // points, so its pending streak bonus can keep the slot before a Drop reclaims it.
        let watched_points = self.slots.iter().find_map(|s| match &s.purpose {
            SlotPurpose::Points { .. } => Some(s.channel.login.as_str()),
            SlotPurpose::Drop { .. } => None,
        });
        let holds = scheduler::Holds {
            aside,
            drops_held: self.drops_hold.flagged(),
        };

        let owned = self.owned_games();
        let settings = self.split_settings(Cow::Borrowed(&self.settings));
        let watching = scheduler::Watching {
            drop: current,
            points: watched_points,
        };
        let planned = |balances: Option<&KeptBalances>| {
            scheduler::plan(
                &self.farm_input(&settings, &owned, balances, now),
                campaigns,
                &holds,
                &live,
                &states,
                watching,
                now,
            )
        };
        let mut plan = if self.settings.channel_points.balance_priority {
            balances.plan(
                scheduler::live_balances(&settings, &states),
                |kept| planned(Some(kept)),
                |plan| self.fills_a_place(plan),
            )
        } else {
            *balances = KeptBalances::default();
            planned(None)
        };
        let ranked_by = self
            .settings
            .channel_points
            .balance_priority
            .then_some(&*balances);

        for (campaign_id, blocked) in plan
            .queue
            .iter_mut()
            .filter_map(|item| Some((&item.campaign_id, item.blocked.as_mut()?)))
            .chain(
                plan.passed_over
                    .iter_mut()
                    .map(|passed| (&passed.campaign_id, &mut passed.block)),
            )
        {
            if *blocked == QueueBlock::NoLiveChannel && self.only_excluded_live(campaign_id) {
                *blocked = QueueBlock::ExcludedChannels;
            }
        }

        // ! A daily watch badge counts any stream: an account farming badges with nothing else to
        // watch still watches one channel of its list while today asks minutes, one kept for its
        // streak only or without channel points too.
        if !plan.slots.is_empty()
            || !settings.farm.masters.badges
            || !daily_watch::due(&self.daily_goals, self.settings.badges.evolutions)
        {
            return plan;
        }

        let mut points = settings.into_owned();

        points.farm.masters = FarmMasters {
            drops: false,
            badges: false,
            creator_badges: false,
        };
        points.channel_points.enabled = true;

        let any_minute: Vec<StreamerSettings> = states
            .iter()
            .map(|state| StreamerSettings {
                streak_only: false,
                ..state.settings.clone()
            })
            .collect();

        for (state, settings) in states.iter_mut().zip(&any_minute) {
            state.settings = settings;

            if state.tier == WatchTier::PointsOff {
                state.tier = WatchTier::Listed;
            }
        }

        let input = self.farm_input(&points, &owned, ranked_by, now);
        let mut fallback =
            scheduler::plan(&input, campaigns, &holds, &live, &states, watching, now);

        fallback.slots.truncate(1);

        for slot in &mut fallback.slots {
            slot.purpose = SlotPurpose::Points {
                reason: PointsReason::DailyWatch,
            };
        }

        plan.points_paused.retain(|paused| {
            !fallback
                .slots
                .iter()
                .any(|slot| slot.channel.login == paused.login)
        });

        scheduler::Plan {
            slots: fallback.slots,
            ..plan
        }
    }

    // ! Silent: the account only ever hears about a stalled campaign once,
    // when it first gets set aside (`set_aside_campaign`); the retries that
    // follow, successful or not, stay in the journal only.
    fn retry_campaign(&mut self, campaign_id: &str, drop_id: &str) {
        let name = self
            .campaigns
            .get(campaign_id)
            .map(|c| c.name.clone())
            .unwrap_or_default();

        tracing::info!(account = %self.login, campaign_id, "campaign retried after being set aside");

        let event = self
            .emit(EventKind::CampaignRetried, format!("Retrying {name}"))
            .context(EventContext::drop(campaign_id, drop_id))
            .silent();

        self.publish(event);
    }

    // ! `notify`: false past the stall's first notification, while its own
    // retry delay keeps doubling (`setaside::observe`); still journaled.
    pub(super) fn set_aside_campaign(
        &mut self,
        campaign_id: &str,
        drop_id: &str,
        retry_at: Timestamp,
        notify: bool,
    ) {
        let name = self
            .campaigns
            .get(campaign_id)
            .map(|c| c.name.clone())
            .unwrap_or_default();

        tracing::info!(
            account = %self.login,
            campaign_id,
            retry_at = %retry_at,
            "campaign set aside: no progress in {PROGRESS_STALL_MINUTES} real minutes",
        );

        let mut event = self
            .emit(
                EventKind::CampaignSetAside,
                format!(
                    "{name} is set aside: no progress in {PROGRESS_STALL_MINUTES} minutes, retrying at {} UTC",
                    retry_at.strftime("%Y-%m-%d %H:%M"),
                ),
            )
            .context(EventContext {
                required: Some(PROGRESS_STALL_MINUTES),
                set_aside_until: Some(retry_at),
                ..EventContext::drop(campaign_id, drop_id)
            });

        if !notify {
            event = event.silent();
        }

        self.publish(event);
    }

    fn tell_passed_over(&mut self, passed_over: &[PassedOver]) {
        // ! A campaign no longer passed over is forgotten: passed over again
        // later, its reason is told again, even the same one.
        self.passed_over_told.retain(|campaign_id, _| {
            passed_over
                .iter()
                .any(|passed| &passed.campaign_id == campaign_id)
        });

        for PassedOver { campaign_id, block } in passed_over {
            // ! An ask Twitch left unanswered is told in the logs, and changes nothing of what the
            // Journal last said.
            if *block == QueueBlock::OffersUnread {
                continue;
            }

            if self.passed_over_told.insert(campaign_id.clone(), *block) == Some(*block) {
                continue;
            }

            let campaign = self.campaigns.get(campaign_id);
            let banned = campaign
                .and_then(|campaign| campaign.creator.as_ref())
                .is_some_and(|creator| self.banned_from(&creator.id));
            let name = campaign.map(|c| c.name.clone()).unwrap_or_default();
            let title = match block {
                // ! Its channel may well be live: the ban is told by its own event.
                QueueBlock::NoLiveChannel if banned => continue,
                QueueBlock::NoLiveChannel => {
                    format!("{name} is not farmed: none of its channels is live in its category")
                }
                QueueBlock::NotOffered => {
                    format!("{name} is not farmed: no channel read so far offers it")
                }
                QueueBlock::ExcludedChannels => {
                    format!("{name} is not farmed: its live channels are all excluded")
                }
                QueueBlock::OneCampaignAtATime => {
                    format!("{name} waits: only one campaign is farmed at a time")
                }
                QueueBlock::RescueFirst => {
                    format!("{name} waits: a campaign about to be missed goes first")
                }
                QueueBlock::DropsHeld => {
                    format!("{name} waits: this account's Drops are held by Twitch")
                }
                // ! A set-aside is told by its own event, an unread offer in the logs.
                QueueBlock::SetAside | QueueBlock::OffersUnread => continue,
                // ! Never reached here: `plan.passed_over` only follows an actual Drop slot, and
                // `SingleChannel` never assigns one while channel points keep the single slot.
                QueueBlock::SinglePointsPriority => continue,
            };
            let event = self.emit(EventKind::Info, title).context(EventContext {
                queue_block: Some(*block),
                ..EventContext::campaign(campaign_id)
            });

            self.publish(event);
        }
    }

    fn tell_points_paused(&mut self, paused: &[PausedStreamer]) {
        let fresh: Vec<PausedStreamer> = paused
            .iter()
            .filter(|item| !self.points_paused.contains(item))
            .cloned()
            .collect();

        self.points_paused = paused.to_vec();

        for item in fresh {
            self.tell_points_pause(item);
        }
    }

    fn tell_own_channel_skipped(&mut self, skipped: Option<String>) {
        let Some(login) = skipped.filter(|_| !self.own_channel_told) else {
            return;
        };

        self.own_channel_told = true;
        self.tell_points_pause(PausedStreamer {
            login,
            campaign_id: None,
            pause: PointsPause::OwnChannel,
            excluded_by: None,
            matched: None,
        });
    }

    fn tell_points_pause(&mut self, paused: PausedStreamer) {
        let PausedStreamer {
            login,
            campaign_id,
            pause,
            excluded_by,
            matched,
        } = paused;
        let name = campaign_id
            .as_ref()
            .and_then(|id| self.campaigns.get(id))
            .map(|c| c.name.clone())
            .unwrap_or_default();

        tracing::info!(
            account = %self.login,
            channel = %login,
            campaign_id,
            "points channel paused: {}",
            pause.describe(),
        );

        let list = excluded_by.map(|by| by.list);
        let (category, word) = match list {
            Some(ExclusionList::Category) => (matched.clone(), None),
            Some(ExclusionList::Word) => (None, matched.clone()),
            _ => (None, None),
        };
        let matched = matched.unwrap_or_default();
        let text = match (pause, list) {
            (PointsPause::Excluded, Some(ExclusionList::Category)) => format!(
                "Channel points paused on {login}: it streams {matched}, which this account excludes from channel points"
            ),
            (PointsPause::Excluded, Some(ExclusionList::Word)) => format!(
                "Channel points paused on {login}: its live title holds \"{matched}\", which this account excludes from channel points"
            ),
            (PointsPause::Excluded, _) => format!(
                "Channel points paused on {login}: it streams {name}, which this account ignores for channel points"
            ),
            (PointsPause::PointsOff, _) => format!(
                "Channel points paused on {login}: the channel turned them off, it is watched again once they are back"
            ),
            (PointsPause::StreakOnly, _) => format!(
                "{login} is left for another channel: it is watched for its watch streak only, settled on this stream"
            ),
            (PointsPause::OwnChannel, _) => format!(
                "{login} is never farmed: it is this account's own channel, where Twitch credits neither channel points nor Drops"
            ),
        };
        let event = self.emit(EventKind::Info, text).context(EventContext {
            points_pause: Some(pause),
            excluded_by,
            category,
            word,
            campaign_id,
            ..EventContext::channel(login)
        });

        self.publish(event);
    }

    // ! Why the Drops watch's stream left its campaign's live channels, as far
    // as this account confirmed it.
    fn watch_gone(&self, slot: &ActiveSlot) -> Option<String> {
        let SlotPurpose::Drop { campaign_id, .. } = &slot.purpose else {
            return None;
        };

        if let Some((_, lost)) = self
            .watch_lost
            .as_ref()
            .filter(|(id, _)| *id == slot.channel.id)
        {
            return Some(lost.describe());
        }

        if self
            .cooled_channels
            .contains_key(&(campaign_id.clone(), slot.channel.id.clone()))
        {
            return Some(format!(
                "it was credited no Drops minute for {CHANNEL_STALL_MINUTES} minutes"
            ));
        }

        self.banned_from(&slot.channel.id)
            .then(|| "the account is banned or timed out there".to_owned())
    }
}

pub(super) fn stop_reason(
    slot: &ActiveSlot,
    live: bool,
    plan: &scheduler::Plan,
    campaigns: &[Campaign],
    now: Timestamp,
    gone: Option<String>,
) -> String {
    if !live {
        return "the stream ended".to_owned();
    }

    let SlotPurpose::Drop {
        campaign_id,
        drop_id,
    } = &slot.purpose
    else {
        if let Some(paused) = plan
            .points_paused
            .iter()
            .find(|paused| paused.login == slot.channel.login)
        {
            return paused.pause.describe().to_owned();
        }

        // ! Points watches no campaign: a replacement is only true once the new
        // plan actually wants another points channel, never assumed from the stop alone.
        return if plan
            .slots
            .iter()
            .any(|wanted| matches!(wanted.purpose, SlotPurpose::Points { .. }))
        {
            "another channel comes first".to_owned()
        } else if let Some(id) = plan.slots.iter().find_map(|wanted| match &wanted.purpose {
            SlotPurpose::Drop {
                campaign_id: id, ..
            } => Some(id),
            SlotPurpose::Points { .. } => None,
        }) {
            format!(
                "{} comes first",
                campaigns
                    .iter()
                    .find(|c| &c.id == id)
                    .map_or(id.as_str(), |c| c.name.as_str())
            )
        } else {
            "no live channel offers channel points".to_owned()
        };
    };

    if let Some(drop) = campaigns
        .iter()
        .filter(|c| &c.id == campaign_id)
        .flat_map(|c| &c.drops)
        .find(|d| &d.id == drop_id && d.waiting(now))
    {
        let at = drop
            .next_period_at
            .map(|at| at.strftime("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();

        return match drop.repeat {
            Some(repeat) => format!(
                "{}/{} periods done, the next opens at {at} UTC",
                drop.periods_done, repeat.times
            ),
            None => format!("the quest's next window opens at {at} UTC"),
        };
    }

    let Some(item) = plan
        .queue
        .iter()
        .find(|item| &item.campaign_id == campaign_id)
    else {
        return "the campaign left the farming order: done, ignored or out of time".to_owned();
    };

    if item.blocked == Some(scheduler::QueueBlock::SetAside) {
        return "Twitch is not crediting it: set aside until it is retried".to_owned();
    }

    match plan.slots.iter().find_map(|wanted| match &wanted.purpose {
        SlotPurpose::Drop {
            campaign_id: id, ..
        } => Some((id, &wanted.channel)),
        SlotPurpose::Points { .. } => None,
    }) {
        Some((id, next)) if id == campaign_id => match plan.switch {
            Some(scheduler::ChannelSwitch::Subscribed) => format!(
                "{} is a subscribed channel, which the reward needs",
                next.display_name
            ),
            Some(scheduler::ChannelSwitch::Listed) => {
                format!("{} of the channel list is live", next.display_name)
            }
            Some(scheduler::ChannelSwitch::Followed) => {
                format!("{}, which the account follows, is live", next.display_name)
            }
            Some(scheduler::ChannelSwitch::DropsEnabled)
            | Some(scheduler::ChannelSwitch::Support) => {
                format!(
                    "Twitch shows Drops on {}, not on this stream",
                    next.display_name
                )
            }
            Some(scheduler::ChannelSwitch::Gone) | None => {
                gone.unwrap_or_else(|| "the stream left the campaign's live channels".to_owned())
            }
        },
        Some((id, _)) => format!(
            "{} comes first",
            campaigns
                .iter()
                .find(|c| &c.id == id)
                .map_or(id.as_str(), |c| c.name.as_str())
        ),
        None => "no live channel offers the campaign".to_owned(),
    }
}
