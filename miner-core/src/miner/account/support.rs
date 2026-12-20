use super::*;
use crate::config::SUPPORT_REWARD_TITLE;
use crate::spam::SpamReward;

impl<T: TwitchApi> AccountMiner<T> {
    // ! « Redeem the premium reward by itself »: DropsAlerts' reward is found by its title in the
    // channel's own list, read at most every `SUPPORT_REDEEM_INTERVAL` and not at all while the
    // known balance is under the cost last read.
    pub(super) async fn redeem_support(&mut self, now: tokio::time::Instant) {
        if !self.settings.channel_points.support_redeem
            || self.id == crate::config::SUPPORT_CHANNEL_ID
            || !self
                .settings
                .channel_points
                .streamers
                .iter()
                .any(|s| s.login == SUPPORT_LOGIN)
        {
            return;
        }

        let known = self.streamer_points.get(SUPPORT_LOGIN).map(|p| p.balance);

        if let (Some(balance), Some(cost)) = (known, self.support_cost) {
            if balance < cost {
                return;
            }
        }

        let wait = if self.support_refused.is_some() {
            SUPPORT_REFUSED_WAIT
        } else {
            SUPPORT_REDEEM_INTERVAL
        };

        if self
            .support_redeem_at
            .is_some_and(|at| now.duration_since(at) < wait)
        {
            return;
        }

        self.support_redeem_at = Some(now);

        let read = match self.client.custom_rewards(SUPPORT_LOGIN).await {
            Ok(Some(read)) => read,
            Ok(None) => return,
            Err(error) => {
                self.handle_error(error).await;

                return;
            }
        };

        self.balance_read(SUPPORT_LOGIN, read.balance);

        let Some(reward) = read
            .rewards
            .iter()
            .find(|reward| reward.title == SUPPORT_REWARD_TITLE)
            .cloned()
        else {
            self.support_cost = None;

            return;
        };

        self.support_cost = Some(reward.cost);

        if !redeemable(&reward, read.balance, Timestamp::now()) {
            return;
        }

        match self.client.redeem_reward(&read.channel_id, &reward).await {
            Ok(None) => {
                self.support_refused = None;
                self.spent_here(SUPPORT_LOGIN, reward.cost);

                let event = self
                    .emit(
                        EventKind::SupportRedeemed,
                        format!("{} redeemed on {SUPPORT_LOGIN}", reward.title),
                    )
                    .context(support_context(&reward, None));

                self.publish(event);
            }
            // ! The same spending mutation sent again soon would be refused again: it waits
            // hours, and the same refusal is told once.
            Ok(Some(code)) => {
                if self.support_refused.replace(code.clone()).as_ref() == Some(&code) {
                    return;
                }

                let event = self
                    .emit(
                        EventKind::SupportRedeemRefused,
                        format!("{} refused on {SUPPORT_LOGIN}: {code}", reward.title),
                    )
                    .context(support_context(&reward, Some(code)));

                self.publish(event);
            }
            Err(error) => self.handle_error(error).await,
        }
    }
}

// ! Only a reward Twitch would take now: on, in stock, not paused nor cooling down, and paid.
pub(super) fn redeemable(reward: &SpamReward, balance: i64, now: Timestamp) -> bool {
    reward.is_enabled
        && !reward.is_paused
        && reward.is_in_stock
        && reward.cooldown_expires_at.is_none_or(|at| at <= now)
        && balance >= reward.cost
}

fn support_context(reward: &SpamReward, refusal: Option<String>) -> EventContext {
    EventContext {
        points: Some(reward.cost),
        reward: Some(reward.image_url.clone()),
        reward_title: Some(reward.title.clone()),
        reward_color: reward.background_color.clone(),
        refusals: refusal.map(|code| vec![code]),
        ..EventContext::channel(SUPPORT_LOGIN)
    }
}
