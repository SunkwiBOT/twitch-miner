use super::*;

// ! A streamer can lift a ban at any time: asked again after this long.
const BAN_RECHECK: jiff::SignedDuration = jiff::SignedDuration::from_hours(6);

pub(super) struct ChannelBan {
    // ! `None`: banned until lifted; else the end of a timeout.
    until: Option<Timestamp>,
    checked_at: Timestamp,
}

impl ChannelBan {
    fn holds(&self, now: Timestamp) -> bool {
        match self.until {
            Some(until) => now < until,
            None => self
                .checked_at
                .checked_add(BAN_RECHECK)
                .is_ok_and(|recheck| now < recheck),
        }
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) fn banned_from(&self, channel_id: &str) -> bool {
        self.channel_bans.contains_key(channel_id)
    }

    // ! A timeout over, or a ban due for another look: the channel can be
    // picked again, and is asked about again before its watch starts.
    pub(super) fn forget_lapsed_bans(&mut self, now: Timestamp) {
        self.channel_bans.retain(|_, ban| ban.holds(now));
    }

    // ! Asked only for the channels a plan is about to start watching, never
    // its whole candidate lists: one small read when the watch changes. A
    // read that fails leaves them watchable.
    // True when one of them turned out banned, for the plan to be made again.
    pub(super) async fn note_bans(&mut self, starting: &[Channel], now: Timestamp) -> bool {
        let unchecked: Vec<&Channel> = starting
            .iter()
            .filter(|channel| !self.banned_from(&channel.id))
            .collect();

        if unchecked.is_empty() {
            return false;
        }

        let ids: Vec<String> = unchecked.iter().map(|channel| channel.id.clone()).collect();
        let bans = match self.client.channel_bans(&ids).await {
            Ok(bans) => bans,
            Err(error) => {
                tracing::debug!(account = %self.login, %error, "channel bans not read");

                return false;
            }
        };
        let banned: Vec<(Channel, Option<Timestamp>)> = unchecked
            .into_iter()
            .filter_map(|channel| Some((channel.clone(), *bans.get(&channel.id)?)))
            .collect();

        for (channel, until) in &banned {
            self.channel_bans.insert(
                channel.id.clone(),
                ChannelBan {
                    until: *until,
                    checked_at: now,
                },
            );

            let minutes = until.map(|until| until.duration_since(now).as_mins().max(1));
            let title = match minutes {
                Some(minutes) => format!(
                    "Not watching {}: this account is timed out there for {minutes} more minutes",
                    channel.display_name,
                ),
                None => format!(
                    "Not watching {}: this account is banned from the channel",
                    channel.display_name
                ),
            };
            let event = self.emit(EventKind::Info, title).context(EventContext {
                avatar: channel.avatar_url.clone(),
                notice: Some(if minutes.is_some() {
                    Notice::ChannelTimedOut
                } else {
                    Notice::ChannelBanned
                }),
                required: minutes.map(|minutes| u32::try_from(minutes).unwrap_or(u32::MAX)),
                ..EventContext::channel(&channel.login)
            });

            self.publish(event);
        }

        !banned.is_empty()
    }
}
