use super::*;

impl<T: TwitchApi> AccountMiner<T> {
    // ! The games of the Steam accounts this account takes, by name.
    pub(super) fn owned_games(&self) -> Vec<CategoryEntry> {
        self.context
            .owned_games
            .borrow()
            .of_account(&self.settings.steam_links)
    }

    // ! Once per campaign the account would mine: a campaign of an owned
    // game that can no longer be finished before it ends. The journal keeps
    // it told across restarts.
    pub(super) fn tell_owned_unfinishable(&mut self, campaigns: &[Campaign], now: Timestamp) {
        if !self.settings.farms_campaigns() {
            return;
        }

        let owned = self.owned_games();

        if owned.is_empty() {
            return;
        }

        let input = scheduler::FarmInput::new(&self.settings, &owned, self.context.spread_rank)
            .with_pauses(self.pauses(now));
        let excluded = &input.ignored;
        let due: Vec<(String, String, String)> = campaigns
            .iter()
            .filter(|campaign| {
                campaign.kind == CampaignKind::Drops
                    && !self.unfinishable_told.contains(&campaign.id)
                    && campaign.active_at(now)
                    && !campaign.finished(now, excluded)
                    && !campaign.can_finish(now, excluded, &input.pauses)
                    && !scheduler::excluded(&self.settings, campaign, now)
                    && scheduler::row_of(&input, campaign, now).is_ok()
                    && owned
                        .iter()
                        .any(|game| scheduler::category_entry_matches(campaign, game))
            })
            .map(|campaign| {
                (
                    campaign.id.clone(),
                    campaign.name.clone(),
                    campaign.category.name.clone(),
                )
            })
            .collect();

        drop(input);

        for (id, name, game) in due {
            self.unfinishable_told.insert(id.clone());

            if self.told_unfinishable_before(&id) {
                continue;
            }

            let event = self
                .emit(
                    EventKind::OwnedCampaignUnfinishable,
                    format!("{name} ({game}, owned on Steam) cannot finish before it ends"),
                )
                .context(EventContext {
                    campaign_name: Some(name),
                    category: Some(game),
                    ..EventContext::campaign(id)
                });

            self.publish(event);
        }
    }

    fn told_unfinishable_before(&self, campaign_id: &str) -> bool {
        self.context
            .store
            .told_unfinishable(&self.id, campaign_id)
            .unwrap_or_else(|error| {
                tracing::warn!(account = %self.login, %error, "the journal could not be read");

                false
            })
    }
}
