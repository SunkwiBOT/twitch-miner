// ! The channels no slot watches though they are live: excluded for good, or left for a while.

use super::*;

use miner_kit::channel_breaks::store_key;

use crate::scheduler::Plan;

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) fn kept_off(&self, channel_id: &str) -> bool {
        self.banned_from(channel_id)
            || self.channel_breaks.holds(channel_id)
            || self.settings.exclusions.excludes_channel(channel_id)
    }

    // ! A listed channel is known as an excluded one once its id is read.
    pub(super) fn turn_off_excluded_read(&mut self) {
        let read = &self.streamer_channels;
        let off = self
            .settings
            .turn_off_excluded(|login| read.get(login).map(|channel| channel.id.as_str()));

        self.excluded_on.extend(off);
    }

    // ! A channel Twitch gives by its name alone (a raid's target): told by the id it is known by
    // here, by that name only when there is none.
    pub(super) fn excluded_by_name(&self, login: &str) -> bool {
        let exclusions = &self.settings.exclusions;
        let known = self
            .streamer_channels
            .values()
            .chain(&self.followed_live)
            .chain(self.live_by_campaign.values().flatten())
            .map(|channel| (&channel.login, &channel.id))
            .chain(
                self.followed
                    .iter()
                    .map(|channel| (&channel.login, &channel.id)),
            )
            .chain(&self.excluded_on);
        let mut ids = known
            .filter(|(name, _)| name.eq_ignore_ascii_case(login))
            .map(|(_, id)| id)
            .peekable();

        if ids.peek().is_none() {
            return exclusions.excludes(None, login);
        }

        ids.any(|id| exclusions.excludes_channel(id))
    }

    // ! « Change channel »: another live one takes its place for a while.
    pub(super) async fn change_channel(&mut self, channel_id: &str) -> Result<()> {
        // ! Asked twice, by two dashboards or a client that tries again.
        if self.channel_breaks.holds(channel_id) {
            return Ok(());
        }

        if !self
            .slots
            .iter()
            .any(|slot| slot.channel.id == channel_id && slot.replaceable)
        {
            return Err(Error::NoOtherChannel);
        }

        let now = Timestamp::now();

        self.channel_breaks.begin(channel_id, now);
        self.store_channel_breaks();
        self.apply_plan(now).await;
        self.sync_pubsub();

        if self.channel_breaks.holds(channel_id) {
            Ok(())
        } else {
            Err(Error::NoOtherChannel)
        }
    }

    pub(super) fn end_channel_breaks(&mut self, now: Timestamp) {
        if self.channel_breaks.expire(now) {
            self.store_channel_breaks();
        }
    }

    // ! A channel left is watched again before its time once nothing takes its place. True when one
    // is, for the plan to be made again.
    pub(super) fn end_needless_break(
        &mut self,
        plan: &Plan,
        plan_again: impl Fn(&Self) -> Plan,
    ) -> bool {
        for id in self.channel_breaks.oldest_first() {
            let without = self.channel_breaks.without(&id);
            let breaks = std::mem::replace(&mut self.channel_breaks, without);

            if scheduler::left_empty(plan, &plan_again(self), &id) {
                self.store_channel_breaks();

                return true;
            }

            self.channel_breaks = breaks;
        }

        false
    }

    // ! The channels watched the account can leave: `change_channel` leaves one of these, and the same
    // plan without it leaves no place empty.
    pub(super) fn leavable(
        &mut self,
        plan: &Plan,
        now: Timestamp,
        plan_again: impl Fn(&Self) -> Plan,
    ) -> HashSet<String> {
        plan.slots
            .iter()
            .map(|slot| &slot.channel.id)
            .filter(|id| {
                let mut with = self.channel_breaks.clone();

                with.begin(id, now);

                let breaks = std::mem::replace(&mut self.channel_breaks, with);
                let without = plan_again(self);

                self.channel_breaks = breaks;

                !scheduler::left_empty(&without, plan, id)
            })
            .cloned()
            .collect()
    }

    // ! Why the user's own choice ends a watch.
    pub(super) fn left_by_choice(&self, channel_id: &str) -> Option<&'static str> {
        if self.settings.exclusions.excludes_channel(channel_id) {
            Some("it is one of the excluded channels")
        } else if self.channel_breaks.holds(channel_id) {
            Some("another channel was asked for")
        } else {
            None
        }
    }

    // ! Whether a campaign without a channel to watch has live ones, all of them excluded.
    pub(super) fn only_excluded_live(&self, campaign_id: &str) -> bool {
        self.campaigns
            .get(campaign_id)
            .zip(self.live_by_campaign.get(campaign_id))
            .is_some_and(|(campaign, live)| {
                let mut counted = live
                    .iter()
                    .filter(|channel| channel.live && self.counts(channel, campaign))
                    .peekable();

                counted.peek().is_some()
                    && counted.all(|channel| self.settings.exclusions.excludes_channel(&channel.id))
            })
    }

    fn store_channel_breaks(&self) {
        let stored = serde_json::to_string(&self.channel_breaks)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the channels left for a while could not be stored");
        }
    }
}
