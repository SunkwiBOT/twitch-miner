use super::*;
use miner_kit::feed::refresh_interval;

impl<T: TwitchApi> AccountMiner<T> {
    // ! The listed channels due, then the campaigns' channels when theirs is due or a listed one
    // changed what they offer: `true` when they were read.
    pub(super) async fn refresh_channels(&mut self) -> Result<bool> {
        let due = self.drops_channels_due(tokio::time::Instant::now());

        if self.channels_at.is_none() {
            self.listed.read_all_unless_asked();
        }

        // ! The listed streamers first: the Drops lookups then see their broadcasts
        // as they are now.
        let streamers = self.refresh_streamers().await;

        if matches!(streamers, Err(Error::Unauthorized)) {
            return streamers;
        }

        if !due && !matches!(streamers, Ok(true)) {
            return streamers;
        }

        if !self.settings.farms_campaigns() {
            self.live_by_campaign.clear();
            self.offered_drops.clear();
        } else {
            self.refresh_drops_channels().await?;
        }

        streamers.map(|_| true)
    }

    // ! `true` when a channel read may change where a Drop is farmed.
    pub(super) async fn refresh_streamers(&mut self) -> Result<bool> {
        let logins = self.listed_logins();
        let mut moves_a_drop = false;

        if !logins.is_empty() {
            let read = self.read_listed(&logins).await?;
            let mut seen: HashSet<String> = HashSet::new();
            let mut went_live: HashSet<String> = HashSet::new();

            for channel in read {
                seen.insert(channel.login.clone());

                let previous = self.streamer_channels.get(&channel.login);
                let was_live = previous.is_some_and(|c| c.live);

                moves_a_drop |= self.moves_a_drop(previous, &channel);

                let previous_broadcast = previous.and_then(|c| c.broadcast_id.clone());

                if channel.live && !was_live {
                    went_live.insert(channel.login.clone());
                }

                if let Some(broadcast) = channel.broadcast_id.as_deref().filter(|_| channel.live) {
                    self.streak_bonuses
                        .entry(channel.login.clone())
                        .or_insert_with(|| StreakBonus::new(broadcast))
                        .on_air(broadcast, Timestamp::now());
                }

                // ! A single 404 on its playback can flip a watched channel's
                // `live` to false without Twitch's own broadcast ever stopping
                // (slot_loop's own offline marker): the very next read then
                // sees it live again, same broadcast. Only a genuinely new
                // broadcast is told as "is live"; a flip with no broadcast
                // change either way tells nothing.
                let online = channel.live
                    && !was_live
                    && channel.broadcast_id.is_some()
                    && channel.broadcast_id != previous_broadcast;
                let offline = !channel.live && was_live;

                if (online || offline) && self.streamer_channels.contains_key(&channel.login) {
                    let kind = if channel.live {
                        EventKind::StreamOnline
                    } else {
                        EventKind::StreamOffline
                    };

                    let title = format!(
                        "{} is {}",
                        channel.display_name,
                        if channel.live { "live" } else { "offline" }
                    );
                    let event = self
                        .emit(kind, title)
                        .context(EventContext::channel(&channel.login));

                    self.publish(event);
                }

                self.streamer_channels
                    .insert(channel.login.clone(), channel);
            }

            self.turn_off_excluded_read();

            let now = tokio::time::Instant::now();
            let stale: Vec<(String, String)> = logins
                .iter()
                .filter(|login| seen.contains(*login) && !self.excluded_on.contains_key(*login))
                .filter(|login| {
                    went_live.contains(*login)
                        || self
                            .points_at
                            .get(*login)
                            .is_none_or(|at| now.duration_since(*at) >= POINTS_INTERVAL)
                })
                // ! A channel without a resolved id yet (lookup still pending) is
                // skipped this round rather than asked for its reward list without one.
                .filter_map(|login| {
                    self.streamer_channels
                        .get(login)
                        .map(|channel| (login.clone(), channel.id.clone()))
                })
                .collect();
            let client = &self.client;
            let reads: Vec<_> = futures_util::stream::iter(stale)
                .map(|(login, channel_id)| async move {
                    let context = client.points_context(&login).await;
                    let streak = match &context {
                        Ok(Some(_)) => Some(client.watch_streak(&login, &channel_id).await),
                        _ => None,
                    };

                    (login, context, streak)
                })
                .buffer_unordered(POINTS_READS_AT_ONCE)
                .collect()
                .await;

            let mut streaks_read: Vec<String> = Vec::new();

            for (login, context, streak) in reads {
                let context = match context {
                    Ok(Some(context)) => context,
                    Ok(None) => continue,
                    Err(error) => {
                        tracing::debug!(account = %self.login, channel = %login, %error, "points balance read failed");

                        continue;
                    }
                };

                self.points_at.insert(login.clone(), now);

                let state = self.streamer_points.entry(login.clone()).or_default();

                match context.balance {
                    Some(balance) => {
                        state.balance = balance;
                        state.balance_unknown = false;
                    }
                    None => state.balance_unknown |= !state.enabled,
                }
                state.enabled = context.enabled;
                state.subscribed = context.subscribed;
                state.look = context.look;

                match streak {
                    Some(Ok(streak)) => {
                        state.streak = streak;
                        streaks_read.push(login);
                    }
                    Some(Err(error)) => {
                        tracing::debug!(account = %self.login, channel = %login, %error, "watch streak read failed")
                    }
                    None => {}
                }

                if let Some(claim) = context.available_claim_id {
                    self.claim_bonus(&context.channel_id, &claim, None).await;
                }
            }

            self.settle_extended_streaks(&streaks_read).await?;
            self.follow_missed_streams(&streaks_read);
        }

        self.streamer_channels
            .retain(|login, _| logins.contains(login));
        self.streak_bonuses
            .retain(|login, _| logins.contains(login));

        Ok(moves_a_drop)
    }

    pub(super) async fn refresh_drops_channels(&mut self) -> Result<()> {
        let campaigns: Vec<Campaign> = self.campaigns.values().cloned().collect();
        let owned = self.owned_games();
        let input = scheduler::FarmInput::new(&self.settings, &owned, self.context.spread_rank);
        let mut ranked = scheduler::rank_campaigns(&input, &campaigns, Timestamp::now());

        ranked.retain(|(campaign, _)| !campaign.of_creator());

        let now = Timestamp::now();
        let max_age =
            drops_api::live_channels_max_age(refresh_interval(&*self.context.catalog.read().await));

        // ! Stamped on the servers' clock, so aged on it too: a local clock
        // running ahead would otherwise forget the mark as soon as it is set.
        let server_now = self.context.clock.corrected_now();

        self.left_channels
            .retain(|_, left| server_now.duration_since(left.at) < max_age);
        self.offers_ask_warned_at
            .retain(|_, at| now.duration_since(*at) < OFFERS_ASK_WARN_COOLDOWN);

        // ! A refusal lasts the set-aside delay, not the broadcast: a 24/7
        // channel alone in its campaign would otherwise stay unmined for
        // days. Its « Drops & More » answer goes with it, so Twitch is asked
        // again once the channel is watched.
        let lapsed: Vec<String> = self
            .refused_broadcasts
            .extract_if(|_, at| now.duration_since(*at) >= SET_ASIDE_RETRY)
            .map(|((_, broadcast), _)| broadcast)
            .collect();

        self.offered_drops
            .retain(|_, offered| !lapsed.contains(&offered.broadcast_id));

        let watched = self.drops_watch();
        let chosen = self.campaigns_to_look_up(&ranked, watched.as_ref());
        let mut api_channels = self.fresh_api_channels(&ranked).await;

        api_channels.extend(self.read_listed_offers(&chosen).await);

        let need_lookup: Vec<&Campaign> = chosen
            .iter()
            .copied()
            .filter(|c| !api_channels.contains_key(&c.id))
            .collect();
        let lookup = lookup_targets(&need_lookup, self.category_turn);

        self.category_turn = self.category_turn.wrapping_add(CATEGORIES_READ - 1);

        let mut directory = self.read_directories(lookup.categories, true).await?;
        let sitewide_directory = self
            .read_directories(lookup.sitewide_categories, false)
            .await?;

        for (game_id, channels) in sitewide_directory {
            let known = directory.entry(game_id).or_default();

            for channel in channels {
                if !known.iter().any(|c| c.id == channel.id) {
                    known.push(channel);
                }
            }
        }
        let missing = self.unlisted_watch(
            watched.as_ref(),
            &chosen,
            &directory,
            &lookup.by_directory,
            &api_channels,
        );
        let allowed_logins = lookup.logins;
        let named = self.channels_named_by(&chosen);
        let mut logins = allowed_logins.clone();

        logins.extend(
            named
                .iter()
                .filter(|login| !allowed_logins.contains(login))
                .cloned(),
        );

        if let Some((_, channel)) =
            missing.filter(|(_, channel)| !self.streamer_channels.contains_key(&channel.login))
        {
            logins.push(channel.login.clone());
        }

        let read = self.read_channels(&logins).await?;
        let missing_now: Option<(String, Option<Channel>)> =
            missing.map(|(campaign_id, channel)| {
                let now = self
                    .streamer_channels
                    .get(&channel.login)
                    .cloned()
                    .or_else(|| {
                        read.as_ref()
                            .and_then(|read| read.iter().find(|c| c.id == channel.id).cloned())
                    });

                (campaign_id.clone(), now)
            });

        self.quest_offers.set_named(
            read.iter()
                .flatten()
                .filter(|channel| channel.live && named.contains(&channel.login))
                .cloned()
                .collect(),
        );

        let allowed: Option<Vec<Channel>> = read.map(|read| {
            read.into_iter()
                .filter(|channel| allowed_logins.contains(&channel.login))
                .collect()
        });
        let recheck: Option<Channel> = missing_now.as_ref().and_then(|(campaign_id, now)| {
            let campaign = self.campaigns.get(campaign_id)?;

            now.clone().filter(|channel| {
                channel.live
                    && (counts_for(channel, campaign) || !campaign.allowed_channels.is_empty())
            })
        });

        self.ask_offered_drops(&chosen, &directory, allowed.as_deref(), recheck.clone())
            .await;

        let mut kept: Option<(String, Channel)> = None;

        self.watch_lost = None;

        if let (Some((campaign_id, now)), Some((_, before))) =
            (missing_now.as_ref(), watched.as_ref())
        {
            if let Some(campaign) = self.campaigns.get(campaign_id).cloned() {
                match self.still_watched(&campaign, before, now.as_ref()) {
                    Ok(channel) => kept = Some((campaign_id.clone(), channel)),
                    Err(lost) => {
                        // ! Compared against a list's own server-stamped read
                        // time below: measured on the servers' clock too, or a
                        // locally slow clock would readmit it too eagerly.
                        self.left_channels.insert(
                            before.id.clone(),
                            LeftChannel {
                                at: self.context.clock.corrected_now(),
                                ended: before
                                    .broadcast_id
                                    .clone()
                                    .filter(|_| lost == WatchLost::Offline),
                            },
                        );

                        if let Some(broadcast_id) = now
                            .as_ref()
                            .and_then(|now| now.broadcast_id.clone())
                            .filter(|_| lost == WatchLost::Refused)
                        {
                            self.refused_broadcasts
                                .insert((campaign_id.clone(), broadcast_id), Timestamp::now());
                        }

                        self.followed_on_air.retain(|c| c.id != before.id);
                        self.watch_lost = Some((before.id.clone(), lost));
                    }
                }
            }
        }
        let looked_up: HashSet<&str> = chosen.iter().map(|c| c.id.as_str()).collect();

        let sources = ChannelSources {
            directory: &directory,
            by_directory: &lookup.by_directory,
            allowed: allowed.as_deref(),
            api_channels: &api_channels,
        };

        self.live_by_campaign =
            self.live_channels(&ranked, &looked_up, &sources, missing, kept.as_ref());
        self.context
            .box_arts
            .fill(self.live_by_campaign.values_mut().flatten());
        self.settle_quest_offers(&chosen, &directory);
        self.forget_stale_offers(
            &directory,
            allowed.as_deref().unwrap_or_default(),
            recheck.as_ref(),
        );

        Ok(())
    }

    // ! A non-sitewide Quest still needs the "Drops & More" cross-check
    // (`ask_offered_drops`), which the catalogue's `liveChannels` cannot
    // answer. A sitewide one counts any live channel of its categories, same
    // as a Drops campaign, so the catalogue can serve it too once it reads
    // one. Costs no Twitch call, so every ranked campaign is served, not just
    // the ones this pass looks up.
    async fn fresh_api_channels(
        &self,
        ranked: &[(&Campaign, QueueReason)],
    ) -> HashMap<String, Vec<Channel>> {
        let catalog = self.context.catalog.read().await;
        let badges = self.context.badges.read().await;
        // ! Compared against each list's own server-stamped read time: measured
        // on the servers' clock, not a silently drifting local one.
        let now = self.context.clock.corrected_now();
        let catalog_age = drops_api::live_channels_max_age(refresh_interval(&*catalog));
        let badges_age = drops_api::live_channels_max_age(refresh_interval(&*badges));

        ranked
            .iter()
            .map(|(c, _)| *c)
            .filter(|c| c.kind != CampaignKind::Quest || c.sitewide)
            .filter_map(|c| {
                let channels = catalog
                    .live_channels
                    .get(&c.id)
                    .and_then(|entry| self.fresh_entry_channels(entry, now, catalog_age))
                    .or_else(|| {
                        badges
                            .live_channels
                            .get(&c.id)
                            .and_then(|entry| self.fresh_entry_channels(entry, now, badges_age))
                    })?;

                (!channels.is_empty()).then_some((c.id.clone(), channels))
            })
            .collect()
    }

    // ! A channel seen offline or refused since the list was last read is
    // dropped until a fresher list vouches for it again: otherwise it comes
    // right back and is watched in a loop.
    pub(super) fn fresh_entry_channels(
        &self,
        entry: &drops_api::CampaignChannels,
        now: Timestamp,
        max_age: jiff::SignedDuration,
    ) -> Option<Vec<Channel>> {
        if entry.read_at > now
            || now.duration_since(entry.read_at) >= max_age
            || entry.channels.is_empty()
        {
            return None;
        }

        let channels: Vec<Channel> = entry
            .channels
            .iter()
            .filter(|channel| {
                self.left_channels
                    .get(&channel.id)
                    .is_none_or(|left| entry.read_at > left.at)
            })
            .cloned()
            .collect();

        Some(channels)
    }

    fn ended(&self, channel: &Channel) -> bool {
        self.left_channels
            .get(&channel.id)
            .is_some_and(|left| left.ended.is_some() && left.ended == channel.broadcast_id)
    }

    pub(super) fn campaigns_to_look_up<'a>(
        &mut self,
        ranked: &[(&'a Campaign, QueueReason)],
        watched: Option<&(String, Channel)>,
    ) -> Vec<&'a Campaign> {
        let mut chosen: Vec<&Campaign> = ranked
            .iter()
            .map(|(c, _)| *c)
            .filter(|c| watched.is_some_and(|(id, _)| *id == c.id))
            .collect();

        for (campaign, _) in ranked.iter().take(LOOKUP_TOP) {
            if !chosen.iter().any(|c| c.id == campaign.id) {
                chosen.push(*campaign);
            }
        }

        let rest: Vec<&Campaign> = ranked
            .iter()
            .skip(LOOKUP_TOP)
            .map(|(c, _)| *c)
            .filter(|c| !chosen.iter().any(|known| known.id == c.id))
            .collect();

        if !rest.is_empty() {
            for step in 0..LOOKUP_ROTATING.min(rest.len()) {
                chosen.push(rest[(self.lookup_offset + step) % rest.len()]);
            }

            self.lookup_offset = (self.lookup_offset + LOOKUP_ROTATING) % rest.len();
        }

        chosen
    }

    pub(super) async fn read_directories(
        &self,
        categories: Vec<Category>,
        drops_enabled: bool,
    ) -> Result<HashMap<String, Vec<Channel>>> {
        let client = &self.client;
        let reads: Vec<(Category, Result<Vec<Channel>>)> = futures_util::stream::iter(categories)
            .map(|game| async move {
                let read = client.category_directory(&game, drops_enabled).await;

                (game, read)
            })
            .buffered(DIRECTORY_READS_AT_ONCE)
            .collect()
            .await;
        let mut directory: HashMap<String, Vec<Channel>> = HashMap::new();

        for (game, read) in reads {
            match read {
                Ok(channels) => {
                    self.context
                        .box_arts
                        .remember_categories(channels.iter().filter_map(|c| c.category.as_ref()));
                    directory.insert(game.id, channels);
                }
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) => {
                    tracing::debug!(account = %self.login, game = %game.name, %error, "directory lookup failed")
                }
            }
        }

        Ok(directory)
    }

    // ! A game's directory lists only 30 channels, by relevance: the channel the
    // Drops slot watches can be missing from it. A campaign the catalogue's
    // `liveChannels` covers skips the directory entirely, so its watched
    // channel is verified directly every pass instead: that list only
    // refreshes every 5 minutes and could still call it live after it drops.
    pub(super) fn unlisted_watch<'w>(
        &self,
        watched: Option<&'w (String, Channel)>,
        chosen: &[&Campaign],
        directory: &HashMap<String, Vec<Channel>>,
        by_directory: &HashSet<String>,
        api_channels: &HashMap<String, Vec<Channel>>,
    ) -> Option<&'w (String, Channel)> {
        watched.filter(|(campaign_id, channel)| {
            chosen.iter().any(|campaign| campaign.id == *campaign_id)
                && self.campaigns.get(campaign_id).is_some_and(|campaign| {
                    api_channels.contains_key(&campaign.id)
                        || ((campaign.allowed_channels.is_empty()
                            || by_directory.contains(&campaign.id))
                            && listed(directory, campaign, &channel.id) == Some(false))
                })
        })
    }

    pub(super) async fn read_channels(&self, logins: &[String]) -> Result<Option<Vec<Channel>>> {
        if logins.is_empty() {
            return Ok(Some(Vec::new()));
        }

        match self.client.channels(logins).await {
            Ok(mut read) => {
                self.context.box_arts.fill(&mut read.channels);

                Ok(Some(read.channels))
            }
            Err(Error::Unauthorized) => Err(Error::Unauthorized),
            Err(error) => {
                tracing::debug!(account = %self.login, %error, "channel lookup failed");

                Ok(None)
            }
        }
    }

    pub(super) fn live_channels(
        &self,
        ranked: &[(&Campaign, QueueReason)],
        looked_up: &HashSet<&str>,
        sources: &ChannelSources<'_>,
        missing: Option<&(String, Channel)>,
        kept: Option<&(String, Channel)>,
    ) -> HashMap<String, Vec<Channel>> {
        let ChannelSources {
            directory,
            by_directory,
            allowed,
            api_channels,
        } = *sources;

        let mut live_by_campaign: HashMap<String, Vec<Channel>> = HashMap::new();

        for (campaign, _) in ranked {
            let is_api = api_channels.contains_key(&campaign.id);
            let fresh = if let Some(channels) = api_channels.get(&campaign.id) {
                Some(channels.clone())
            } else if !looked_up.contains(campaign.id.as_str()) {
                None
            } else if campaign.allowed_channels.is_empty() || by_directory.contains(&campaign.id) {
                let mut found: Option<Vec<Channel>> = None;

                for game in campaign.played() {
                    if let Some(channels) = directory.get(&game.id) {
                        found.get_or_insert_with(Vec::new).extend(
                            channels
                                .iter()
                                .filter(|c| campaign.accepts_channel(&c.id) && !self.ended(c))
                                .cloned(),
                        );
                    }
                }

                found
            } else {
                allowed.map(|allowed| {
                    allowed
                        .iter()
                        .filter(|c| c.live && campaign.accepts_channel(&c.id))
                        .cloned()
                        .collect()
                })
            };

            let Some(mut live) = fresh else {
                if let Some(previous) = self.live_by_campaign.get(&campaign.id) {
                    live_by_campaign.insert(campaign.id.clone(), previous.clone());
                }

                continue;
            };

            // ! Added to a list that was read, never in place of one that was not.
            if campaign.needs_offer() {
                for channel in self.quest_offers.hinted(campaign) {
                    if !live.iter().any(|c| c.id == channel.id) {
                        live.push(channel.clone());
                    }
                }
            }

            // ! A campaign's `liveChannels` can still be stale about the one
            // channel just verified above: drop any copy of it before maybe
            // putting the verified state back.
            if let Some((campaign_id, channel)) = missing {
                if campaign_id == &campaign.id {
                    live.retain(|c| c.id != channel.id);
                }
            }

            if let Some((_, channel)) = kept.filter(|(campaign_id, _)| *campaign_id == campaign.id)
            {
                live.push(channel.clone());
            }

            // ! The own read is authoritative for a login this account lists:
            // it replaces a stale copy, and for an API list (whose entries can
            // only be as fresh as the last catalogue fetch) removes it outright
            // once it is no longer live on a counted category.
            for channel in self.streamer_channels.values() {
                if !campaign.accepts_channel(&channel.id) {
                    continue;
                }

                if !(channel.live && self.counts(channel, campaign)) {
                    if is_api {
                        live.retain(|c| c.id != channel.id);
                    }

                    continue;
                }

                let offered = self.offers(channel, &campaign.id);

                match live.iter_mut().find(|c| c.id == channel.id) {
                    Some(known) => {
                        *known = Channel {
                            drops_enabled: offered || known.drops_enabled,
                            ..channel.clone()
                        };
                    }
                    None => live.push(Channel {
                        drops_enabled: offered,
                        ..channel.clone()
                    }),
                }
            }

            // ! A followed channel none of the lists named: they stop at the most watched ones. Only one
            // that gives the reward, and read less often than them, it never replaces what they say.
            for channel in &self.followed_on_air {
                if !live.iter().any(|c| c.id == channel.id)
                    && campaign.accepts_channel(&channel.id)
                    && !self.ended(channel)
                    && self.counts(channel, campaign)
                    && (self.offers(channel, &campaign.id)
                        || !campaign.allowed_channels.is_empty()
                        || sitewide_event(campaign))
                {
                    live.push(Channel {
                        drops_enabled: self.offers(channel, &campaign.id),
                        ..channel.clone()
                    });
                }
            }

            // ! Twitch credits a channel an allow list names on whatever category
            // it streams, as long as its own "Drops & More" answer lists the
            // campaign: off the campaign's categories, that answer alone decides,
            // and `drops_enabled` carries it to the scheduler.
            if !campaign.allowed_channels.is_empty() {
                live.retain_mut(|channel| {
                    if counts_for(channel, campaign) {
                        return true;
                    }

                    channel.drops_enabled = self.offers(channel, &campaign.id);

                    channel.drops_enabled
                });
            }

            // ! A non-sitewide Twitch event counts only on a channel listing it in
            // "Drops & More", whatever its category. A sitewide one counts any live
            // channel of its categories, already filtered above, with no per-channel
            // confirmation to ask for.
            if campaign.needs_offer() {
                let kept_id = kept
                    .filter(|(campaign_id, _)| *campaign_id == campaign.id)
                    .map(|(_, channel)| channel.id.as_str());

                live.retain_mut(|c| {
                    let offered = self.offers(c, &campaign.id);

                    c.drops_enabled |= offered;

                    offered || Some(c.id.as_str()) == kept_id
                });
            }

            // ! A broadcast whose refusal was confirmed (`still_watched`: its
            // « Drops & More » answer leaves the campaign out and no minute
            // was credited on it) stays out of the list for the set-aside
            // delay, whichever source offers it again: a newer catalogue read
            // or the account's own streamer list. That answer alone keeps
            // nothing out: Twitch can leave out a campaign it still credits.
            live.retain(|c| {
                !self.refused_broadcasts.keys().any(|(id, broadcast)| {
                    id == &campaign.id && c.broadcast_id.as_ref() == Some(broadcast)
                })
            });

            if !is_api || campaign.needs_offer() {
                live.sort_by_cached_key(|channel| {
                    drops_api::shuffle_key(&self.context.install_id, &channel.id)
                });
            }

            live_by_campaign.insert(campaign.id.clone(), live);
        }

        live_by_campaign
    }

    // ! A channel out of every list may come back on the same broadcast:
    // its answer goes only once the channel is seen offline or on another.
    pub(super) fn forget_stale_offers(
        &mut self,
        directory: &HashMap<String, Vec<Channel>>,
        allowed: &[Channel],
        rechecked: Option<&Channel>,
    ) {
        let streamers = &self.streamer_channels;
        let refused = &self.refused_broadcasts;
        let now = Timestamp::now();

        self.offered_drops.retain(|id, offered| {
            let seen = streamers
                .values()
                .chain(allowed)
                .chain(rechecked)
                .chain(directory.values().flatten())
                .find(|channel| &channel.id == id);

            match seen {
                Some(channel) => {
                    channel.live
                        && channel.broadcast_id.as_deref() == Some(offered.broadcast_id.as_str())
                }
                None => {
                    now.duration_since(offered.read_at) < quest_offers::OFFERS_KEPT
                        || refused
                            .keys()
                            .any(|(_, broadcast)| broadcast == &offered.broadcast_id)
                }
            }
        });

        let offered = &self.offered_drops;

        self.refused_broadcasts
            .retain(|(campaign_id, broadcast), _| {
                offered.values().any(|answer| {
                    &answer.broadcast_id == broadcast && !answer.campaign_ids.contains(campaign_id)
                })
            });
    }

    // ! The Drops watch's own stream as one fresh read sees it: only that read
    // ends the watch, never a list leaving the stream out or naming another.
    pub(super) fn still_watched(
        &self,
        campaign: &Campaign,
        before: &Channel,
        now: Option<&Channel>,
    ) -> std::result::Result<Channel, WatchLost> {
        let Some(now) = now else {
            return Ok(before.clone());
        };

        if !now.live {
            return Err(WatchLost::Offline);
        }

        if !self.counts(now, campaign) {
            return Err(WatchLost::Category);
        }

        // ! A channel the campaign names directly already counts, with no
        // broadcaster "Drops & More" opt-in to cross-check (`credits_drops`
        // in `scheduler/streams.rs` makes the same exception): rejecting it on that
        // generic signal alone would drop a channel still independently
        // known live and eligible.
        if !campaign.allowed_channels.is_empty() {
            return Ok(Channel {
                drops_enabled: true,
                ..now.clone()
            });
        }

        let drops_enabled = match self.offered(now) {
            Some(offered) if !offered.campaign_ids.contains(&campaign.id) => {
                if self.refusal_holds(campaign) {
                    return Err(WatchLost::Refused);
                }

                before.drops_enabled
            }
            Some(_) => true,
            None => before.drops_enabled,
        };

        Ok(Channel {
            drops_enabled,
            ..now.clone()
        })
    }

    // ! "Drops & More" can leave out a campaign the watched stream is still
    // credited for: its answer alone never ends a working watch, only once no
    // minute was credited on it for `CHANNEL_STALL_MINUTES`. A sitewide Twitch
    // event counts any stream of its categories, whatever that answer says.
    fn refusal_holds(&self, campaign: &Campaign) -> bool {
        !sitewide_event(campaign) && self.uncredited()
    }

    pub(super) fn uncredited(&self) -> bool {
        Timestamp::now()
            .duration_since(self.drop_credit_at)
            .as_mins()
            >= i64::from(CHANNEL_STALL_MINUTES)
    }

    pub(super) fn drops_watch(&self) -> Option<(String, Channel)> {
        self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => {
                Some((campaign_id.clone(), slot.channel.clone()))
            }
            SlotPurpose::Points { .. } => None,
        })
    }

    pub(super) async fn ask_offered_drops(
        &mut self,
        campaigns: &[&Campaign],
        directory: &HashMap<String, Vec<Channel>>,
        allowed: Option<&[Channel]>,
        recheck: Option<Channel>,
    ) {
        if !self.settings.farms_campaigns() {
            return;
        }

        let drops = &self.settings.drops;
        let followed: HashSet<&str> = self
            .followed
            .iter()
            .filter(|_| drops.followed_first)
            .map(|channel| channel.login.as_str())
            .collect();
        let mut asked: Vec<Channel> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| {
                streamer.enabled
                    && (drops.streamers_first
                        || streamer.login == SUPPORT_LOGIN
                        || followed.contains(streamer.login.as_str()))
            })
            .filter_map(|streamer| self.streamer_channels.get(&streamer.login))
            .chain(&self.followed_on_air)
            .filter(|channel| {
                channel.id != self.id
                    && campaigns.iter().any(|campaign| {
                        campaign.allowed_channels.is_empty()
                            && counts_for(channel, campaign)
                            && (campaign.kind == CampaignKind::Quest
                                || listed(directory, campaign, &channel.id) != Some(true))
                    })
            })
            .cloned()
            .collect();

        for channel in allowed.unwrap_or_default() {
            let off_category = campaigns.iter().any(|campaign| {
                !campaign.allowed_channels.is_empty()
                    && campaign.accepts_channel(&channel.id)
                    && !counts_for(channel, campaign)
            });

            if off_category && !asked.iter().any(|c| c.id == channel.id) {
                asked.push(channel.clone());
            }
        }

        if let Some(channel) = recheck {
            if !asked.iter().any(|c| c.id == channel.id) {
                asked.push(channel);
            }
        }

        let unknown = |channel: &Channel| {
            channel.live && channel.broadcast_id.is_some() && self.offered(channel).is_none()
        };

        asked.retain(unknown);

        // ! A sitewide Twitch event needs no such confirmation: any live channel
        // of its categories counts.
        let now = Timestamp::now();
        let (quest_channels, quest_campaign_ids) =
            self.quest_offers_to_ask(campaigns, directory, now);

        for channel in &quest_channels {
            if !asked.iter().any(|known| known.id == channel.id) {
                asked.push(channel.clone());
            }
        }

        if asked.is_empty() {
            return;
        }

        let ids: Vec<String> = asked.iter().map(|channel| channel.id.clone()).collect();
        let read = self.client.available_drops(&ids).await.and_then(|answers| {
            if answers.is_empty() {
                Err(Error::InvalidResponse(
                    "no \"Drops & More\" list for any channel asked".into(),
                ))
            } else {
                Ok(answers)
            }
        });
        let answers = match read {
            Ok(answers) => answers,
            Err(error) => {
                if !quest_channels.is_empty() {
                    self.quest_offers.failed();
                }

                tracing::debug!(account = %self.login, %error, "available drops lookup failed");
                self.warn_offers_ask_failure(&quest_campaign_ids, &error);

                return;
            }
        };

        self.quest_offers.asked(&quest_channels, &answers, now);

        for (channel_id, campaign_ids) in answers {
            let broadcast = asked
                .iter()
                .find(|channel| channel.id == channel_id)
                .and_then(|channel| channel.broadcast_id.clone());

            if let Some(broadcast_id) = broadcast {
                self.offered_drops.insert(
                    channel_id,
                    OfferedDrops {
                        broadcast_id,
                        read_at: now,
                        campaign_ids,
                    },
                );
            }
        }
    }

    // ! A non-sitewide Quest's live list empties out the same way on a failed ask as on a
    // confirmed "no" (`live_channels`'s retain keeps a channel only once `self.offers`
    // is true): worth a `warn!`, which the UI's default-level "Technical logs" shows,
    // not just the `debug!` above. Once per campaign, rate-limited: a busy refresh loop
    // asks every pass, and Twitch's own answer already survives a one-off failure
    // (`forget_stale_offers` never drops a still-live, same-broadcast entry on error).
    fn warn_offers_ask_failure(&mut self, campaign_ids: &HashSet<String>, error: &Error) {
        let now = Timestamp::now();

        for campaign_id in campaign_ids {
            if self.offers_ask_warned_at.contains_key(campaign_id) {
                continue;
            }

            self.offers_ask_warned_at.insert(campaign_id.clone(), now);

            tracing::warn!(
                account = %self.login,
                campaign = %campaign_id,
                %error,
                "\"Drops & More\" confirmation failed: this Twitch event's live channels \
                 may go undetected until it succeeds again"
            );
        }
    }

    pub(super) fn offered(&self, channel: &Channel) -> Option<&OfferedDrops> {
        self.offered_drops.get(&channel.id).filter(|offered| {
            channel.broadcast_id.as_deref() == Some(offered.broadcast_id.as_str())
        })
    }

    pub(super) fn offers(&self, channel: &Channel, campaign_id: &str) -> bool {
        self.offered(channel)
            .is_some_and(|offered| offered.campaign_ids.iter().any(|id| id == campaign_id))
    }

    // ! The channel streams one of the campaign's categories, or an allow list
    // names it and Twitch offers the campaign on its current broadcast.
    pub(super) fn counts(&self, channel: &Channel, campaign: &Campaign) -> bool {
        counts_for(channel, campaign)
            || (!campaign.allowed_channels.is_empty()
                && campaign.accepts_channel(&channel.id)
                && self.offers(channel, &campaign.id))
    }
}

#[derive(Clone, Copy)]
pub(super) struct ChannelSources<'a> {
    pub(super) directory: &'a HashMap<String, Vec<Channel>>,
    pub(super) by_directory: &'a HashSet<String>,
    pub(super) allowed: Option<&'a [Channel]>,
    pub(super) api_channels: &'a HashMap<String, Vec<Channel>>,
}

pub(super) struct Lookup {
    pub(super) categories: Vec<Category>,
    pub(super) sitewide_categories: Vec<Category>,
    pub(super) logins: Vec<String>,
    pub(super) by_directory: HashSet<String>,
}

// ! A list longer than what is left of the channel read goes through its game's Drops directory.
// ! Every chosen campaign's game is read first; the other categories share the places left, in turn.
// ! A sitewide Quest's categories go through their own, unfiltered read instead: any live channel of
// theirs counts, with no broadcaster "Drops & More" opt-in to require.
pub(super) fn lookup_targets(chosen: &[&Campaign], turn: usize) -> Lookup {
    let mut lookup = Lookup {
        categories: Vec::new(),
        sitewide_categories: Vec::new(),
        logins: Vec::new(),
        by_directory: HashSet::new(),
    };
    let mut others: Vec<(bool, Vec<&Category>)> = Vec::new();
    let add = |categories: &mut Vec<Category>, category: &Category| {
        if !categories.iter().any(|known| known.id == category.id) {
            categories.push(category.clone());
        }
    };

    for campaign in chosen {
        let mut logins: Vec<&String> = Vec::new();

        for channel in &campaign.allowed_channels {
            if !channel.login.is_empty()
                && !lookup.logins.contains(&channel.login)
                && !logins.contains(&&channel.login)
            {
                logins.push(&channel.login);
            }
        }

        if !campaign.allowed_channels.is_empty()
            && lookup.logins.len() + logins.len() <= ALLOWED_CHANNELS_MAX
        {
            lookup.logins.extend(logins.into_iter().cloned());

            continue;
        }

        if !campaign.allowed_channels.is_empty() {
            lookup.by_directory.insert(campaign.id.clone());
        }

        let sitewide = campaign.kind == CampaignKind::Quest && campaign.sitewide;
        let categories = if sitewide {
            &mut lookup.sitewide_categories
        } else {
            &mut lookup.categories
        };

        add(categories, &campaign.category);
        others.push((sitewide, campaign.played().skip(1).collect()));
    }

    for (sitewide, categories) in &others {
        let bucket = if *sitewide {
            &mut lookup.sitewide_categories
        } else {
            &mut lookup.categories
        };
        let read = categories.len().min(CATEGORIES_READ - 1);
        let start = if categories.len() > read {
            turn % categories.len()
        } else {
            0
        };

        for step in 0..read {
            if bucket.len() >= DIRECTORIES_MAX {
                break;
            }

            add(bucket, categories[(start + step) % categories.len()]);
        }
    }

    lookup.categories.truncate(DIRECTORIES_MAX);
    lookup.sitewide_categories.truncate(DIRECTORIES_MAX);

    lookup
}

// ! A sitewide Twitch event counts any live stream of its categories, with
// no broadcaster "Drops & More" opt-in to ask.
pub(super) fn sitewide_event(campaign: &Campaign) -> bool {
    campaign.kind == CampaignKind::Quest && campaign.sitewide
}

pub(super) fn counts_for(channel: &Channel, campaign: &Campaign) -> bool {
    if campaign.of_creator() {
        return campaign.accepts_channel(&channel.id);
    }

    channel
        .category
        .as_ref()
        .is_some_and(|game| campaign.plays(game))
}

pub(super) fn listed(
    directory: &HashMap<String, Vec<Channel>>,
    campaign: &Campaign,
    channel_id: &str,
) -> Option<bool> {
    let mut read = campaign
        .played()
        .filter_map(|game| directory.get(&game.id))
        .peekable();

    read.peek()?;

    Some(read.any(|channels| channels.iter().any(|c| c.id == channel_id)))
}
