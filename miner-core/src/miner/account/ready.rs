use super::*;

use miner_kit::ready_drops::{ReadyNotice, ReadyNoticeKind, WaitingDrop};

pub(crate) fn store_key(account_id: &str) -> String {
    format!("ready_drops:{account_id}")
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! Only for an account that leaves its Drops to its user: one claimed by the miner itself
    // is told once claimed.
    pub(super) fn tell_ready_drops(&mut self) {
        // ! The first call only learns what already waits: a refused read shows nothing to learn.
        let nothing_read = self.refused_inventory.refusing() && self.inventory_read_at.is_none();

        if self.settings.drops.auto_claim || self.inventory_at.is_none() || nothing_read {
            return;
        }

        let now = Timestamp::now();
        let waiting = self.waiting_drops(now);
        let mode = *self.context.drop_ready.borrow();
        let campaigns = &self.campaigns;
        let before = self.ready_drops.clone();
        let notices = self.ready_drops.read(now, mode, &waiting, |key| {
            campaigns
                .values()
                .flat_map(|campaign| &campaign.drops)
                .any(|drop| {
                    drop.id == key && (drop.claimed || drop.current_minutes < drop.required_minutes)
                })
        });
        let mut events: Vec<MinerEvent> = Vec::new();

        for ReadyNotice { kind, drops } in notices {
            let (badges, drops): (Vec<_>, Vec<_>) = drops
                .into_iter()
                .partition(|drop| self.creator_campaign(&drop.campaign_id));
            let reminder = kind == ReadyNoticeKind::Reminder;

            events.extend(
                badges
                    .into_iter()
                    .filter_map(|badge| self.creator_badge_ready(badge, reminder)),
            );

            if !drops.is_empty() {
                events.push(self.ready_event(&ReadyNotice { kind, drops }));
            }
        }

        if self.ready_drops != before {
            self.store_ready_drops();
        }

        for event in events {
            self.publish(event);
        }
    }

    // ! Those of the Drops auto-claim takes that can be given: never an ignored one, nor one whose
    // game account is known as not linked (`tell_unlinked_drops`). A link Twitch does not tell keeps
    // none back: the claim by hand finds out.
    fn waiting_drops(&self, now: Timestamp) -> Vec<WaitingDrop> {
        let settings = &self.settings;
        let ignored = &settings.ignored_drop_ids();

        self.campaigns
            .values()
            .filter(|campaign| campaign.claims_delivered())
            .flat_map(|campaign| {
                let mut wanted = campaign
                    .drops
                    .iter()
                    .filter(|drop| scheduler::auto_claims(settings, campaign, drop, ignored));
                // ! A reward for subscriptions alone never holds the campaign's message back.
                let campaign_ready = !wanted.clone().any(|drop| {
                    drop.required_minutes > 0
                        && !drop.claimable()
                        && !drop.earned_for_now(now)
                        && drop.minable(ignored)
                        && drop.ends_at > now
                });

                std::iter::from_fn(move || {
                    wanted.by_ref().find_map(|drop| {
                        let instance = drop.instance_id.as_ref().filter(|_| drop.claimable())?;

                        Some(WaitingDrop {
                            // ! A quest keeps the same id from one window to the next.
                            key: if self.quest_group(&drop.id).is_some() {
                                drop.id.clone()
                            } else {
                                instance.clone()
                            },
                            campaign_id: campaign.id.clone(),
                            drop_id: drop.id.clone(),
                            ends_at: campaign.ends_at,
                            campaign_ready,
                        })
                    })
                })
            })
            .collect()
    }

    fn ready_event(&mut self, notice: &ReadyNotice) -> MinerEvent {
        let reminder = notice.kind == ReadyNoticeKind::Reminder;
        let campaign = notice
            .campaign_id()
            .and_then(|campaign_id| self.campaigns.get(campaign_id));
        let drop = match notice.drops.as_slice() {
            [only] => campaign.and_then(|c| c.drops.iter().find(|drop| drop.id == only.drop_id)),
            _ => None,
        };
        let action = ActionEvent {
            reason: ActionReason::DropActionRequired,
            campaign_id: campaign.map(|campaign| campaign.id.clone()),
            campaign_name: campaign.map(|campaign| campaign.name.clone()),
            drop_name: drop.map(|drop| drop.name.clone()),
            url: None,
        };
        let context = EventContext {
            campaign_id: action.campaign_id.clone(),
            drop_id: drop.map(|drop| drop.id.clone()),
            drop_name: action.drop_name.clone(),
            count: u32::try_from(notice.drops.len()).ok(),
            ends_at: Some(notice.ends_at()),
            reminder: Some(reminder),
            ..EventContext::default()
        };
        let kind = match notice.kind {
            ReadyNoticeKind::CampaignReady => EventKind::CampaignReady,
            ReadyNoticeKind::Ready | ReadyNoticeKind::Reminder => EventKind::DropReady,
        };
        let title = if reminder {
            "Drops still to claim before their campaign ends"
        } else {
            "Drops ready to claim"
        };

        self.emit(kind, title)
            .context(context)
            .site(SiteEventDetail::ActionNeeded { action })
    }

    fn store_ready_drops(&self) {
        let stored = serde_json::to_string(&self.ready_drops)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the Drops told as ready could not be stored");
        }
    }
}
