use super::*;
use crate::api::{SupportRedeemOutcome, SupportRedeemResponse, SupportRewardView};
use crate::config::SUPPORT_REWARD_TITLE;
use crate::spam::SpamReward;

// ! DropsAlerts' premium reward as its channel's list gives it now, with the account's balance.
struct SupportOffer {
    channel_id: String,
    balance: i64,
    reward: Option<SpamReward>,
    // ! DropsAlerts is one of the account's excluded channels: nothing is redeemed there.
    excluded: bool,
}

impl SupportOffer {
    fn view(&self, now: Timestamp) -> SupportRewardView {
        SupportRewardView {
            cost: self.reward.as_ref().map_or(0, |reward| reward.cost),
            balance: self.balance,
            blocked: match &self.reward {
                _ if self.excluded => Some(EXCLUDED.to_owned()),
                Some(reward) => refusal(reward, self.balance, now).map(str::to_owned),
                None => Some(NO_REWARD.to_owned()),
            },
        }
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! « Redeem the premium reward by itself »: DropsAlerts' reward is found by its title in the
    // channel's own list, read at most every `SUPPORT_REDEEM_INTERVAL` and not at all while the
    // known balance is under the cost last read.
    pub(super) async fn redeem_support(&mut self, now: tokio::time::Instant) {
        if !self.settings.channel_points.support_redeem
            || self.id == crate::config::SUPPORT_CHANNEL_ID
            || self.support_excluded()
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

        let offer = match self.read_support().await {
            Ok(offer) => offer,
            Err(error) => {
                self.handle_error(error).await;

                return;
            }
        };
        let Some(reward) = offer.reward else {
            return;
        };

        if refusal(&reward, offer.balance, Timestamp::now()).is_some() {
            return;
        }

        match self.client.redeem_reward(&offer.channel_id, &reward).await {
            Ok(None) => {
                self.spent_here(SUPPORT_LOGIN, reward.cost);
                self.support_redeemed(&reward);
            }
            // ! The same spending mutation sent again soon would be refused again: it waits
            // hours, and the same refusal is told once.
            Ok(Some(code)) => {
                if self.support_refused.replace(code.clone()).as_ref() != Some(&code) {
                    self.tell_support_refused(&reward, code);
                }
            }
            Err(error) => self.handle_error(error).await,
        }
    }

    // ! What the user confirms before a redeem by hand, read from Twitch now.
    pub(super) async fn support_reward(&mut self) -> Result<SupportRewardView> {
        Ok(self.read_support().await?.view(Timestamp::now()))
    }

    // ! « Redeem now »: the account's own task runs it, as it runs the timer's redeem, so the two
    // never spend at once. `cost` and `balance` are the ones the user confirmed: a balance that
    // went down since was spent by someone else (the timer, another dashboard).
    pub(super) async fn redeem_support_now(
        &mut self,
        cost: i64,
        balance: i64,
    ) -> Result<SupportRedeemResponse> {
        let offer = self.read_support().await?;
        let view = offer.view(Timestamp::now());
        let answer = |outcome, reward| Ok(SupportRedeemResponse { outcome, reward });

        let Some(reward) = offer.reward.filter(|_| view.blocked.is_none()) else {
            return answer(SupportRedeemOutcome::Refused, view);
        };

        if reward.cost > cost || offer.balance < balance {
            return answer(SupportRedeemOutcome::Changed, view);
        }

        let left = offer.balance - reward.cost;
        let paid = SupportRewardView {
            cost: reward.cost,
            balance: left,
            blocked: refusal(&reward, left, Timestamp::now()).map(str::to_owned),
        };
        let now = tokio::time::Instant::now();

        match self.client.redeem_reward(&offer.channel_id, &reward).await {
            Ok(None) => {
                self.support_redeem_at = Some(now);
                self.spent_here(SUPPORT_LOGIN, reward.cost);
                self.support_redeemed(&reward);

                answer(SupportRedeemOutcome::Redeemed, paid)
            }
            Ok(Some(code)) => {
                // ! The timer waits from the first refusal, whoever asked.
                if self.support_refused.is_none() {
                    self.support_redeem_at = Some(now);
                }

                self.support_refused = Some(code.clone());
                self.tell_support_refused(&reward, code.clone());
                answer(
                    SupportRedeemOutcome::Refused,
                    SupportRewardView {
                        blocked: Some(code),
                        ..view
                    },
                )
            }
            Err(Error::Unauthorized) => {
                self.session_refused().await;

                Err(Error::Unauthorized)
            }
            // ! Never sent again: Twitch may have taken it, and only the balance can tell.
            Err(error) => {
                tracing::warn!(account = %self.login, %error, "Twitch's answer to the premium reward was lost");
                self.support_redeem_at = Some(now);

                match self.read_support().await {
                    Ok(after) if after.balance <= paid.balance => {
                        self.support_redeemed(&reward);
                        answer(SupportRedeemOutcome::Redeemed, after.view(Timestamp::now()))
                    }
                    Ok(after) => {
                        answer(SupportRedeemOutcome::Unknown, after.view(Timestamp::now()))
                    }
                    Err(_) => answer(SupportRedeemOutcome::Unknown, view),
                }
            }
        }
    }

    async fn read_support(&mut self) -> Result<SupportOffer> {
        let read = self
            .client
            .custom_rewards(SUPPORT_LOGIN)
            .await?
            .ok_or_else(|| Error::UnknownChannel(SUPPORT_LOGIN.to_owned()))?;

        self.balance_read(SUPPORT_LOGIN, read.balance);

        let reward = read
            .rewards
            .into_iter()
            .find(|reward| reward.title == SUPPORT_REWARD_TITLE);

        self.support_cost = reward.as_ref().map(|reward| reward.cost);

        Ok(SupportOffer {
            channel_id: read.channel_id,
            // ! Twitch's balance may still hold what was just redeemed here.
            balance: read.balance - self.own_spends.pending(SUPPORT_LOGIN),
            reward,
            excluded: self.support_excluded(),
        })
    }

    fn support_excluded(&self) -> bool {
        self.settings
            .exclusions
            .excludes_channel(crate::config::SUPPORT_CHANNEL_ID)
    }

    fn support_redeemed(&mut self, reward: &SpamReward) {
        self.support_refused = None;

        let event = self
            .emit(
                EventKind::SupportRedeemed,
                format!("{} redeemed on {SUPPORT_LOGIN}", reward.title),
            )
            .context(support_context(reward, None));

        self.publish(event);
    }

    fn tell_support_refused(&mut self, reward: &SpamReward, code: String) {
        let event = self
            .emit(
                EventKind::SupportRedeemRefused,
                format!("{} refused on {SUPPORT_LOGIN}: {code}", reward.title),
            )
            .context(support_context(reward, Some(code)));

        self.publish(event);
    }
}

// ! Twitch's codes for the rest, these ours: the channel lists no such reward, or the account
// excludes it.
const NO_REWARD: &str = "NO_REWARD";
const EXCLUDED: &str = "CHANNEL_EXCLUDED";

// ! Why Twitch would not take the reward now, in the code it would answer: only one on, in stock,
// not paused nor cooling down, and paid is ever sent.
pub(super) fn refusal(reward: &SpamReward, balance: i64, now: Timestamp) -> Option<&'static str> {
    if !reward.is_enabled {
        Some("DISABLED")
    } else if reward.is_paused {
        Some("PAUSED")
    } else if !reward.is_in_stock {
        Some("OUT_OF_STOCK")
    } else if reward.cooldown_expires_at.is_some_and(|at| at > now) {
        Some("GLOBAL_COOLDOWN")
    } else if balance < reward.cost {
        Some("NOT_ENOUGH_POINTS")
    } else {
        None
    }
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
