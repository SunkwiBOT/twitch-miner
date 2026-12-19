// ! What this account records for the user's twitch-alerts.com account, under
// its own `sync_account` switch; the sign-in is checked by `SiteAccount`.

use super::*;
use crate::account::{ClaimEntry, Platform, StatsEntry, StatsKind};

fn kind_of(purpose: &SlotPurpose) -> StatsKind {
    match purpose {
        SlotPurpose::Drop { .. } => StatsKind::Drops,
        SlotPurpose::Points { .. } => StatsKind::Points,
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! One minute Twitch took from this slot's beacon.
    pub(super) fn share_minute(&self, slot_index: usize) {
        if !self.settings.sync_account {
            return;
        }

        let slot = &self.slots[slot_index];
        let category = match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => self
                .campaigns
                .get(campaign_id)
                .map(|campaign| &campaign.category),
            SlotPurpose::Points { .. } => None,
        }
        .or(slot.channel.category.as_ref());
        let entry = self.stats_entry(
            &slot.channel.id,
            &slot.channel.login,
            kind_of(&slot.purpose),
            category,
            1,
            0,
        );

        self.context.site_account.record(&entry);
    }

    pub(super) fn share_points(&self, channel_id: &str, login: &str, earned: i64) {
        if !self.settings.sync_account {
            return;
        }

        let category = self
            .slots
            .iter()
            .find(|slot| slot.channel.id == channel_id)
            .and_then(|slot| slot.channel.category.as_ref());
        let earned = u32::try_from(earned.max(0)).unwrap_or(u32::MAX);
        let entry = self.stats_entry(channel_id, login, StatsKind::Points, category, 0, earned);

        self.context.site_account.record(&entry);
    }

    pub(super) fn share_claim(&self, campaign_id: &str, drop_id: &str, drop_name: &str) {
        if !self.settings.sync_account {
            return;
        }

        self.context.site_account.record_claim(&ClaimEntry {
            platform: Platform::Twitch,
            platform_account_id: self.id.clone(),
            campaign_id: campaign_id.to_owned(),
            drop_id: drop_id.to_owned(),
            name: drop_name.to_owned(),
            claimed_at: Timestamp::now(),
        });
    }

    fn stats_entry(
        &self,
        channel_id: &str,
        channel_login: &str,
        kind: StatsKind,
        category: Option<&Category>,
        minutes: u8,
        points_earned: u32,
    ) -> StatsEntry {
        StatsEntry {
            platform: Platform::Twitch,
            platform_account_id: self.id.clone(),
            platform_login: self.login.clone(),
            at: Timestamp::now(),
            kind,
            category_id: category
                .map(|category| category.id.clone())
                .filter(|id| !id.is_empty()),
            category_name: category
                .map(|category| category.name.clone())
                .filter(|name| !name.trim().is_empty()),
            channel_id: channel_id.to_owned(),
            channel_login: channel_login.to_owned(),
            minutes,
            points_earned,
        }
    }
}
