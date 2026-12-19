use std::borrow::Cow;

use super::*;

// ! Twitch pays watch points every 5 minutes of a credited watch.
const AWARD_PERIOD_MINUTES: i64 = 5;
// ! Measured: a fresh watch earns its first points within two
// award periods, then one award every period. Three periods without any say
// Twitch is not crediting the channel; the Drop's rate is judged over as long.
pub(super) const CREDIT_WINDOW: jiff::SignedDuration =
    jiff::SignedDuration::from_mins(AWARD_PERIOD_MINUTES * 3);
// ! Measured: 97 Drop minutes per 100 watched with the split, 50 when Twitch
// counted three sessions and dropped one. Under 70 is the second case.
pub(super) const DROP_RATE_FLOOR_PERCENT: i64 = 70;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CreditMark {
    pub(super) since: Timestamp,
    pub(super) balance: Option<i64>,
}

pub(super) struct DropRate {
    // ! None until the first reading lays down a baseline: the window opens
    // there, not at the first tick that happens to see a video-only slot.
    pub(super) since: Option<Timestamp>,
    // ! The channel this baseline was read on: a switch to another channel
    // invalidates it, so the new channel's own startup delay is never judged
    // against the previous one's rate.
    pub(super) channel_id: Option<String>,
    pub(super) last: Option<(String, u32)>,
    pub(super) credited: u32,
}

impl DropRate {
    fn new() -> Self {
        Self {
            since: None,
            channel_id: None,
            last: None,
            credited: 0,
        }
    }
}

pub(super) struct Fallback {
    pub(super) view: BesideFallbackView,
    // ! Channel id and broadcast id of each stream watched when it fell back.
    pub(super) broadcasts: Vec<(String, Option<String>)>,
}

#[derive(Default)]
pub(super) struct Beside {
    pub(super) drop_rate: Option<DropRate>,
    pub(super) fallback: Option<Fallback>,
}

impl Beside {
    pub(super) fn fallback_view(&self) -> Option<BesideFallbackView> {
        self.fallback.as_ref().map(|fallback| fallback.view.clone())
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! Once fallen back, the account plans its two streams as without the
    // split until the next broadcast.
    pub(super) fn split_settings<'a>(
        &self,
        settings: Cow<'a, AccountSettings>,
    ) -> Cow<'a, AccountSettings> {
        if self.beside.fallback.is_none() || !settings.beside_drop() {
            return settings;
        }

        let mut settings = settings.into_owned();

        settings.slots_mode = SlotsMode::OnePointsChannel;

        Cow::Owned(settings)
    }

    // ! A role change keeps the slot's video session: a Drop moving to the
    // video alone, or back, never starts its playlist again.
    pub(super) fn set_signals(&mut self, index: usize, signals: WatchSignals) {
        let slot = &mut self.slots[index];

        if slot.signals == signals {
            return;
        }

        let now = tokio::time::Instant::now();

        if !signals.video() {
            slot.playback = None;
        } else if slot.playback.is_none() {
            slot.playback = Some(Playback::new(&slot.channel.login));
            slot.next_playback = now;
        }

        if !signals.beacon() {
            slot.last_beacon_at = None;
        } else if !slot.signals.beacon() {
            slot.next_beacon = now;
        }

        slot.signals = signals;
        slot.credit_mark = None;
    }

    // ! Only a beacon-only points channel is watched for its credit: the
    // window opens with its first minute that went through, and closes again
    // with a minute that did not.
    pub(super) fn beacon_result(&mut self, index: usize, counted: bool) {
        if self.slots[index].signals != WatchSignals::BeaconOnly || !counted {
            self.slots[index].credit_mark = None;

            return;
        }

        let balance = self
            .streamer_points
            .get(&self.slots[index].channel.login)
            .filter(|points| points.enabled)
            .map(|points| points.balance);

        self.slots[index].credit_mark.get_or_insert(CreditMark {
            since: Timestamp::now(),
            balance,
        });
    }

    pub(super) fn points_credited(&mut self, channel_id: &str, earned: i64, balance: Option<i64>) {
        for slot in self
            .slots
            .iter_mut()
            .filter(|slot| slot.channel.id == channel_id)
        {
            if let Some(mark) = &mut slot.credit_mark {
                *mark = CreditMark {
                    since: Timestamp::now(),
                    balance: balance.or(mark.balance.map(|before| before + earned)),
                };
            }
        }
    }

    // ! Twitch's own counter for the Drop the video alone carries.
    pub(super) fn beside_drop_read(
        &mut self,
        channel_id: &str,
        drop_id: &str,
        current: u32,
        required: u32,
    ) {
        let Some(rate) = &mut self.beside.drop_rate else {
            return;
        };

        // ! A drop at its end waits for its claim and earns nothing more.
        if current >= required {
            *rate = DropRate::new();

            return;
        }

        // ! The Drop just moved to another channel: its own startup delay
        // must not count against the previous channel's credited rate.
        if rate.channel_id.as_deref() != Some(channel_id) {
            rate.channel_id = Some(channel_id.to_owned());
            rate.since = None;
            rate.last = None;
            rate.credited = 0;
        }

        if let Some((last_id, last)) = &rate.last {
            if last_id == drop_id && current > *last {
                rate.credited += current - last;
            }
        }

        rate.last = Some((drop_id.to_owned(), current));
        // ! This very reading lays down the baseline: the window opens now,
        // not before, and only the first time (a later one never moves it).
        rate.since.get_or_insert(Timestamp::now());
    }

    // ! Twitch never says it stopped crediting a session: only the credited
    // values show it. A flat points channel or a slow Drop sends the account
    // back to its two streams.
    pub(super) async fn check_beside(&mut self) -> bool {
        if !self
            .slots
            .iter()
            .any(|slot| slot.signals == WatchSignals::VideoOnly)
        {
            self.beside.drop_rate = None;

            return false;
        }

        let now = Timestamp::now();
        let rate = self.beside.drop_rate.get_or_insert_with(DropRate::new);

        // ! The Drop's minutes go to the account's own watch elsewhere meanwhile: its rate here is
        // measured again from the next read on the slot's channel.
        if self.drops_watched_elsewhere.is_some() {
            *rate = DropRate::new();
        } else if let Some(since) = rate.since {
            let elapsed = now.duration_since(since);

            if elapsed >= CREDIT_WINDOW {
                if i64::from(rate.credited) * 100 < elapsed.as_mins() * DROP_RATE_FLOOR_PERCENT {
                    self.fall_back(BesideFallback::DropSlow, None);

                    return true;
                }

                rate.since = Some(now);
                rate.credited = 0;
            }
        }

        for index in 0..self.slots.len() {
            let slot = &self.slots[index];
            let Some(mark) = slot.credit_mark else {
                continue;
            };

            if !slot.channel.live || now.duration_since(mark.since) < CREDIT_WINDOW {
                continue;
            }

            let login = slot.channel.login.clone();
            let balance = match self.client.points_context(&login).await {
                Ok(Some(context)) if context.enabled => context.balance,
                Ok(_) => None,
                Err(error) => {
                    tracing::debug!(account = %self.login, %error, "points balance read failed");

                    None
                }
            };
            let flat =
                matches!((mark.balance, balance), (Some(before), Some(after)) if after <= before);

            if flat {
                self.fall_back(BesideFallback::PointsFlat, Some(index));

                return true;
            }

            self.slots[index].credit_mark = Some(CreditMark {
                since: now,
                balance,
            });
        }

        false
    }

    fn fall_back(&mut self, reason: BesideFallback, flat: Option<usize>) {
        let channel = flat.map(|index| self.slots[index].channel.clone());
        let campaign_id = self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id.clone()),
            SlotPurpose::Points { .. } => None,
        });
        let campaign = campaign_id
            .as_ref()
            .and_then(|id| self.campaigns.get(id))
            .map(|campaign| campaign.name.clone())
            .unwrap_or_default();

        self.beside.drop_rate = None;
        self.beside.fallback = Some(Fallback {
            view: BesideFallbackView {
                reason,
                since: Timestamp::now(),
                channel: channel.as_ref().map(|channel| channel.display_name.clone()),
            },
            broadcasts: self
                .slots
                .iter()
                .map(|slot| (slot.channel.id.clone(), slot.channel.broadcast_id.clone()))
                .collect(),
        });

        let title = match &channel {
            Some(channel) => format!(
                "Back to two streams until the next broadcast: {} earned no points for {} minutes next to the Drop's video",
                channel.display_name,
                CREDIT_WINDOW.as_mins(),
            ),
            None => format!(
                "Back to two streams until the next broadcast: the Drop of {campaign} gained under {DROP_RATE_FLOOR_PERCENT} minutes per 100 watched next to two points channels"
            ),
        };

        tracing::info!(account = %self.login, "{title}");

        let context = match channel {
            Some(channel) => EventContext {
                beside_fallback: Some(reason),
                avatar: channel.avatar_url.clone(),
                ..EventContext::channel(&channel.login)
            },
            None => EventContext {
                beside_fallback: Some(reason),
                campaign_id,
                ..EventContext::default()
            },
        };
        let event = self.emit(EventKind::Info, title).context(context);

        self.publish(event);
    }

    // ! The split is tried again once a stream watched when it fell back
    // ends or starts a new broadcast.
    pub(super) fn lift_beside_fallback(&mut self) {
        let Some(fallback) = &self.beside.fallback else {
            return;
        };
        let changed = fallback.broadcasts.iter().any(|(id, broadcast)| {
            self.known_channel(id).is_none_or(|channel| {
                !channel.live
                    || matches!(
                        (broadcast, &channel.broadcast_id),
                        (Some(before), Some(now)) if before != now
                    )
            })
        });

        if changed {
            tracing::info!(
                account = %self.login,
                "A watched broadcast changed: two points channels next to the Drop again",
            );
            self.beside.fallback = None;
        }
    }

    fn known_channel(&self, id: &str) -> Option<&Channel> {
        self.slots
            .iter()
            .map(|slot| &slot.channel)
            .chain(self.streamer_channels.values())
            .chain(self.live_by_campaign.values().flatten())
            .chain(self.followed_live.iter())
            .find(|channel| channel.id == id)
    }
}
