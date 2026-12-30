use super::*;

impl<T: TwitchApi> AccountMiner<T> {
    // ! What the account shows: a problem that stops it or that it tells by itself once it is sure,
    // else a read that keeps failing. A failure the next pass clears is for the logs alone.
    fn shown_problem(&self) -> (Option<ErrorCode>, Option<FailingRead>) {
        if !self.effectively_mining() || self.problem.is_some_and(ErrorCode::stops_account) {
            return (self.problem, None);
        }

        if !self.slots.is_empty() {
            let told = self
                .beacon_problem
                .or(self.video_told.then_some(ErrorCode::VideoUnavailable))
                .or(self
                    .beacon_silent
                    .filter(|_| self.slots.iter().any(|slot| slot.signals.beacon()))
                    .map(|code| self.named(code)));

            if told.is_some() {
                return (told, None);
            }
        }

        let now = tokio::time::Instant::now();

        [
            (AccountRead::Session, &self.session_retry),
            (AccountRead::Inventory, &self.inventory_retry),
            (AccountRead::Channels, &self.channels_retry),
        ]
        .into_iter()
        .find_map(|(read, retry)| retry.lasting(read, now))
        .map_or((None, None), |(code, mut failing)| {
            // ! Refused as an ended session would be, the sign-in being checked and good.
            let code = code.unwrap_or(ErrorCode::TwitchRejected);

            // ! A list known as refused keeps its own interval.
            if failing.read == AccountRead::Inventory
                && self
                    .inventory_at
                    .is_some_and(|at| now < at + INVENTORY_INTERVAL)
            {
                failing.next_try_at = failing
                    .next_try_at
                    .max(failing.tried_at + INVENTORY_INTERVAL);
            }

            (Some(self.named(code)), Some(failing))
        })
    }

    pub(super) fn push_snapshot(&mut self) {
        let now = Timestamp::now();
        let mut settings = self.settings.clone();

        settings.turn_on(&self.excluded_on);

        let slots = self
            .slots
            .iter()
            .map(|slot| {
                let drop = match &slot.purpose {
                    SlotPurpose::Drop {
                        campaign_id,
                        drop_id,
                    } => self.campaigns.get(campaign_id).and_then(|c| {
                        c.drops
                            .iter()
                            .find(|d| &d.id == drop_id)
                            .map(|d| DropProgressView {
                                campaign_id: c.id.clone(),
                                campaign_name: c.name.clone(),
                                category: c
                                    .own_category()
                                    .or(slot.channel.category.as_ref())
                                    .map(|category| category.name.clone())
                                    .unwrap_or_default(),
                                drop_id: d.id.clone(),
                                drop_name: d.name.clone(),
                                current_minutes: d.current_minutes,
                                required_minutes: d.required_minutes,
                                image_url: d
                                    .benefits
                                    .first()
                                    .and_then(|b| b.image_url.clone())
                                    .or_else(|| c.image_url.clone()),
                            })
                    }),
                    SlotPurpose::Points { .. } => None,
                };

                SlotView {
                    channel: slot.channel.clone(),
                    purpose: slot.purpose.clone(),
                    signals: slot.signals,
                    miner: miner_of(&slot.purpose, &self.campaigns),
                    badgeless_quest: self.badgeless_watch(&slot.purpose).is_some(),
                    since: slot.since,
                    last_beacon_at: slot.last_beacon_at,
                    segments_requested: slot
                        .playback
                        .as_ref()
                        .map(|p| p.segments_requested)
                        .unwrap_or(0),
                    drop,
                    points: self.streamer_points.get(&slot.channel.login).cloned(),
                    replaceable: slot.replaceable,
                }
            })
            .collect();
        let needs = self.channel_needs();
        let topics: HashSet<String> = pubsub::topics_for(&self.id, &needs).into_iter().collect();
        let updated = pubsub::served(&needs, |topic| topics.contains(topic));
        let (live_updates_state, live_updated_channels) = match &self.pubsub {
            Some(pubsub) if self.effectively_mining() => (
                if pubsub.connected() {
                    LiveUpdatesState::On
                } else {
                    LiveUpdatesState::Connecting
                },
                pubsub::served(&needs, |topic| pubsub.follows(topic)).len(),
            ),
            _ => (LiveUpdatesState::Off, 0),
        };
        let streamers = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|s| {
                let points = self
                    .streamer_points
                    .get(&s.login)
                    .cloned()
                    .unwrap_or_default();
                let paused = self
                    .points_paused
                    .iter()
                    .find(|paused| paused.login == s.login);
                let channel = self.streamer_channels.get(&s.login);
                let excluded = self.excluded_on.contains_key(&s.login)
                    || self
                        .settings
                        .exclusions
                        .excludes(channel.map(|channel| channel.id.as_str()), &s.login);
                let own = channel.is_some_and(|channel| channel.id == self.id);

                StreamerView {
                    login: s.login.clone(),
                    channel: channel.cloned(),
                    streak_at_risk: points
                        .streak
                        .as_ref()
                        .is_some_and(|streak| streak.at_risk(now)),
                    streak_save: self.streak_save(s, now),
                    points,
                    watching: self.slots.iter().any(|slot| slot.channel.login == s.login),
                    paused: if own {
                        Some(PointsPause::OwnChannel)
                    } else if excluded {
                        Some(PointsPause::Excluded)
                    } else {
                        paused.map(|paused| paused.pause)
                    },
                    paused_by: if excluded {
                        Some(ExcludedBy {
                            list: ExclusionList::Channel,
                            side: ExclusionSide::ChannelPoints,
                        })
                    } else {
                        paused.and_then(|paused| paused.excluded_by)
                    },
                    milestones_reached: s
                        .milestones
                        .iter()
                        .filter_map(|milestone| self.reached(&s.login, milestone).copied())
                        .collect(),
                    goal_pending: self.goal_pending(s),
                    bet_loss: self.bet_loss(s),
                    virtual_results: self
                        .virtual_results
                        .get(&s.login)
                        .cloned()
                        .unwrap_or_default(),
                    live_updates: self
                        .streamer_channels
                        .get(&s.login)
                        .is_some_and(|channel| updated.contains(channel.id.as_str())),
                }
            })
            .collect();
        let mut shown: Vec<&Campaign> = self
            .campaigns
            .values()
            .filter(|c| c.active_at(now) || c.in_inventory)
            .collect();

        shown.sort_by_key(|c| c.ends_at);

        // ! A catalogue being replaced is not waited for: the campaigns go whole this once.
        let catalog = self.context.catalog.try_read().ok();
        let (progress, other_campaigns) = split_campaigns(
            &shown,
            catalog.as_ref().map_or(&[][..], |c| c.campaigns.as_slice()),
        );

        drop(catalog);

        let mut refused_claims = self.claims.refused_drops();

        refused_claims.extend(self.creators.refused_drops().cloned());
        refused_claims.sort_unstable();

        let (problem, failing_read) = self.shown_problem();
        let snapshot = AccountSnapshot {
            id: self.id.clone(),
            login: self.login.clone(),
            display_name: self.display_name.clone(),
            nickname: None,
            chosen_avatar: None,
            source: self.source,
            avatar_url: self.avatar_url.clone(),
            settings,
            status: self.status,
            problem,
            failing_read,
            state: self.status.state(problem),
            slots,
            capacity: self.last_capacity,
            live_update_channels: needs.len() as u32,
            live_updated_channels: live_updated_channels as u32,
            live_updates_state,
            queue: self.last_queue.clone(),
            left_out: self.last_left_out.clone(),
            streamers,
            progress,
            other_campaigns,
            quests: self.quests.clone(),
            owned_badges: self.owned_badges.clone(),
            owned_badge_dates: self.badge_dates.clone(),
            drop_dates: self.drop_dates.clone(),
            refused_claims,
            badges_read_at: self.badges_read_at,
            creator_events: self.creators.state,
            creator_events_read_at: self.creators.state_at,
            inventory_read_at: self.inventory_read_at,
            next_inventory_refresh_at: self.next_inventory_refresh_at(),
            stats: self.stats.clone(),
            updated_at: now,
            spam_channels: vec![],
            drops_held: self.drops_hold.count(),
            live_transport: self.pubsub.as_ref().map(|_| {
                if self.pubsub_fallbacks > 0 {
                    LiveTransport::Pubsub
                } else {
                    LiveTransport::Hermes
                }
            }),
            daily_watches: self.daily_goals.clone(),
            beside_fallback: self.beside.fallback_view(),
            // ! Overwritten centrally by `Manager::snapshot`: the account's own task never
            // talks to the site account directly.
            duplicate_elsewhere: false,
            farm_rows_set_aside: Vec::new(),
            pinned_rules: None,
            follow_sync: Default::default(),
        };

        publish_changed(&self.snapshot, snapshot);
        self.push_sheet();
    }
}

pub(super) fn split_campaigns(
    shown: &[&Campaign],
    catalog: &[Campaign],
) -> (Vec<CampaignProgress>, Vec<Campaign>) {
    let by_id: HashMap<&str, &Campaign> = catalog.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut progress = Vec::new();
    let mut others = Vec::new();

    for campaign in shown {
        match by_id
            .get(campaign.id.as_str())
            .and_then(|known| progress_over(known, campaign))
        {
            Some(state) => progress.push(state),
            None => others.push((*campaign).clone()),
        }
    }

    (progress, others)
}

// ! Every field is named so a new one cannot be left out of the comparison.
pub(super) fn progress_over(catalog: &Campaign, account: &Campaign) -> Option<CampaignProgress> {
    let Campaign {
        id,
        name,
        kind,
        category,
        categories,
        sitewide,
        status,
        linked,
        link_url,
        image_url,
        // ! Catalogue-merged campaigns carry it too: skipped here because the catalogue's own copy is what gets shown.
        web_url: _,
        starts_at,
        ends_at,
        allowed_channels,
        // ! Catalogue-only enrichment too: the catalogue's own copy is what gets shown.
        live_channels: _,
        live_channels_read_at: _,
        drops,
        needs_link,
        in_inventory,
        creator,
    } = account;

    let same = *id == catalog.id
        && *name == catalog.name
        && *kind == catalog.kind
        && *category == catalog.category
        && *categories == catalog.categories
        && *sitewide == catalog.sitewide
        && *status == catalog.status
        && *image_url == catalog.image_url
        && *starts_at == catalog.starts_at
        && *ends_at == catalog.ends_at
        && *allowed_channels == catalog.allowed_channels
        && *needs_link == catalog.needs_link
        && *creator == catalog.creator
        && drops.len() == catalog.drops.len();

    if !same {
        return None;
    }

    let mut states = Vec::new();

    for (drop, known) in drops.iter().zip(&catalog.drops) {
        let TimedDrop {
            id,
            name,
            starts_at,
            ends_at,
            required_minutes,
            required_subs,
            current_subs,
            current_minutes,
            instance_id,
            claimed,
            preconditions_met,
            precondition_drop_ids,
            benefits,
            badge_owned,
            repeat,
            after_all,
            periods_done,
            next_period_at,
            evolution,
            lane,
            chest_held,
            event_triggered,
        } = drop;

        let same = *id == known.id
            && *name == known.name
            && *starts_at == known.starts_at
            && *ends_at == known.ends_at
            && *required_minutes == known.required_minutes
            && *required_subs == known.required_subs
            && *precondition_drop_ids == known.precondition_drop_ids
            && *benefits == known.benefits
            && *repeat == known.repeat
            && *after_all == known.after_all
            && *evolution == known.evolution
            && *lane == known.lane
            && *chest_held == known.chest_held
            && *event_triggered == known.event_triggered;

        if !same {
            return None;
        }

        let instance_id = over(instance_id, &known.instance_id)?;
        let preconditions_met = over(preconditions_met, &known.preconditions_met)?;

        if *current_minutes != known.current_minutes
            || *claimed != known.claimed
            || *badge_owned != known.badge_owned
            || *current_subs != known.current_subs
            || *periods_done != known.periods_done
            || *next_period_at != known.next_period_at
            || instance_id.is_some()
            || preconditions_met.is_some()
        {
            states.push(DropState {
                id: id.clone(),
                current_minutes: *current_minutes,
                instance_id,
                claimed: *claimed,
                preconditions_met,
                badge_owned: *badge_owned,
                current_subs: *current_subs,
                periods_done: *periods_done,
                next_period_at: *next_period_at,
            });
        }
    }

    Some(CampaignProgress {
        id: id.clone(),
        linked: over(linked, &catalog.linked)?,
        link_url: over(link_url, &catalog.link_url)?,
        in_inventory: *in_inventory,
        drops: states,
    })
}

pub(super) fn over<T: Clone + PartialEq>(mine: &Option<T>, known: &Option<T>) -> Option<Option<T>> {
    match mine {
        _ if mine == known => Some(None),
        Some(value) => Some(Some(value.clone())),
        None => None,
    }
}

// ! Every pass rebuilds the snapshot: only one that differs in more than its time reaches the
// dashboards, so a paused or idle account sends nothing.
pub(super) fn publish_changed(
    sender: &watch::Sender<AccountSnapshot>,
    mut snapshot: AccountSnapshot,
) {
    sender.send_if_modified(|current| {
        let updated_at = snapshot.updated_at;

        snapshot.updated_at = current.updated_at;

        if *current == snapshot {
            return false;
        }

        snapshot.updated_at = updated_at;
        *current = snapshot;

        true
    });
}
