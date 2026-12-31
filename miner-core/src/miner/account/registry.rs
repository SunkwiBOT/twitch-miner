use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

use jiff::Timestamp;
use miner_kit::account::sheet::ProblemCode;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

use crate::domain::{Benefit, Campaign, CampaignKind};
use crate::twitch::drops::Award;
use crate::twitch::quests::{Quest, QuestStatus};

// ! A claim that gives nothing (an error, a refusal, or accepted and never
// delivered) is sent again after a wait that doubles at each one in a row,
// never at every inventory read.
const FAILED_CLAIM_RETRY: Duration = Duration::from_secs(2 * 60);
const FAILED_CLAIM_RETRY_MAX: Duration = Duration::from_secs(60 * 60);

struct FailedClaim {
    failures: u32,
    retry_at: Instant,
}

// ! Why a drop's claim stays undelivered: Twitch refused it until the game account is linked, or
// took it without it ever reaching the inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refusal {
    NeedsLink,
    NotInInventory,
}

impl Refusal {
    fn problem(self) -> ProblemCode {
        match self {
            Self::NeedsLink => ProblemCode::AccountLinkRequired,
            Self::NotInInventory => ProblemCode::ClaimNotInInventory,
        }
    }
}

// ! Kept over restarts: Twitch no longer lists a campaign once all of it is claimed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct KeptClaims {
    // ! The Drops claimed, until their campaign ends.
    claimed: BTreeMap<String, Timestamp>,
    // ! How many times each reward of a known campaign was awarded, at the last read; none before
    // the first one.
    pub awards: Option<BTreeMap<String, u32>>,
    // ! A repeated Drops reward claimed here, until the inventory counts it.
    pub periods: HashMap<String, Award>,
}

impl KeptClaims {
    pub fn awards_of(&self, reward: &str) -> u32 {
        self.awards
            .as_ref()
            .and_then(|awards| awards.get(reward).copied())
            .unwrap_or_default()
    }

    // ! Never fewer than before: a read can be late.
    pub fn see_awards<'a>(
        &mut self,
        rewards: impl Iterator<Item = &'a Benefit>,
        read: &HashMap<String, Award>,
    ) {
        let awards = self.awards.get_or_insert_default();

        for benefit in rewards {
            if let Some(award) = read.get(&benefit.id) {
                let seen = awards.entry(benefit.id.clone()).or_default();

                *seen = award.count.max(*seen);
            }
        }
    }

    // ! Before the first read there is no count to follow: that read gives them all.
    pub fn expect_awards<'a>(&mut self, expected: impl Iterator<Item = (&'a str, u32)>) {
        let Some(awards) = &mut self.awards else {
            return;
        };

        for (reward, count) in expected {
            let seen = awards.entry(reward.to_owned()).or_default();

            *seen = count.max(*seen);
        }
    }

    pub fn after(
        &self,
        campaigns: &HashMap<String, Campaign>,
        read: &HashMap<String, Award>,
        now: Timestamp,
    ) -> Self {
        let mut next = self.clone();
        let drops = || {
            campaigns
                .values()
                .filter(|campaign| campaign.kind != CampaignKind::Quest)
                .flat_map(|campaign| campaign.drops.iter().map(move |drop| (campaign, drop)))
        };

        next.claimed.retain(|_, ends_at| *ends_at > now);

        for (campaign, drop) in drops().filter(|(_, drop)| drop.repeat.is_none()) {
            if drop.claimed && campaign.ends_at > now {
                next.claimed.insert(drop.id.clone(), campaign.ends_at);
            } else {
                next.claimed.remove(&drop.id);
            }
        }

        next.see_awards(drops().flat_map(|(_, drop)| &drop.benefits), read);

        next
    }
}

#[derive(Default)]
pub(super) struct ClaimRegistry {
    pub drops: HashSet<String>,
    // ! The Drops the Journal says claimed here, read at start.
    pub journal: HashSet<String>,
    pub kept: KeptClaims,
    // ! A quest group repeats on rolling windows: a claim or refusal holds for its window, named by the grant count.
    windows: HashMap<String, u32>,
    refused_windows: HashMap<String, u32>,
    // ! By drop: the campaign's link state when refused, and how.
    refused: HashMap<String, (Option<bool>, Refusal)>,
    // ! Drops whose last claim Twitch answered with a refusal (`Error::refused_by_twitch`), until one goes
    // through.
    rejected: HashSet<String>,
    pub finished: HashSet<String>,
    // ! An unlinked campaign's drop never becomes `claimed`: told once, not every tick. Whether it
    // was, by its line published or the Journal's; false once the Journal said it holds none.
    told_unlinked: HashMap<String, bool>,
    // ! Set once Twitch refuses a claim on an integrity check this account
    // cannot pass: every claim attempt is paused until it elapses,
    // instead of retrying the same failing mutation every tick.
    integrity_paused_until: Option<Timestamp>,
    failed: HashMap<String, FailedClaim>,
}

impl ClaimRegistry {
    pub fn was_claimed(&self, drop_id: &str) -> bool {
        self.kept.claimed.contains_key(drop_id) || self.journal.contains(drop_id)
    }

    pub fn kept_claimed(&self, drop_id: &str) -> bool {
        self.kept.claimed.contains_key(drop_id)
    }

    pub fn keep_claimed(&mut self, drop_id: &str, ends_at: Timestamp) {
        self.kept.claimed.insert(drop_id.to_owned(), ends_at);
    }

    pub fn claim_due(&self, drop_id: &str, now: Instant) -> bool {
        self.failed
            .get(drop_id)
            .is_none_or(|failed| now >= failed.retry_at)
    }

    // ! Whether this failure starts a streak: only then is the inventory read
    // at once, in case the claim got through and only its answer was lost.
    pub fn claim_failed(&mut self, drop_id: &str, now: Instant) -> bool {
        let failed = self
            .failed
            .entry(drop_id.to_owned())
            .or_insert(FailedClaim {
                failures: 0,
                retry_at: now,
            });

        failed.failures = failed.failures.saturating_add(1);

        let wait = FAILED_CLAIM_RETRY
            .saturating_mul(1 << (failed.failures - 1).min(8))
            .min(FAILED_CLAIM_RETRY_MAX);

        failed.retry_at = now + wait;

        failed.failures == 1
    }

    pub fn claim_answered(&mut self, drop_id: &str) {
        self.rejected.remove(drop_id);
    }

    pub fn claim_settled(&mut self, drop_id: &str) {
        self.failed.remove(drop_id);
    }

    pub fn claim_rejected(&mut self, drop_id: &str) {
        self.rejected.insert(drop_id.to_owned());
    }

    // ! Drops and campaigns the account no longer reads are never asked about again.
    pub fn forget_stale(&mut self, campaigns: &HashMap<String, Campaign>) {
        let known = |drop_id: &String| {
            campaigns
                .values()
                .any(|c| c.drops.iter().any(|d| &d.id == drop_id))
        };

        self.drops.retain(known);
        self.finished
            .retain(|campaign_id| campaigns.contains_key(campaign_id));
    }

    pub fn forget_stale_failures(&mut self, campaigns: &HashMap<String, Campaign>) {
        let known = |drop_id: &String| {
            campaigns
                .values()
                .any(|c| c.drops.iter().any(|d| &d.id == drop_id))
        };

        self.failed.retain(|drop_id, _| known(drop_id));
        self.rejected.retain(known);
    }

    pub fn integrity_paused(&self, now: Timestamp) -> bool {
        self.integrity_paused_until.is_some_and(|until| now < until)
    }

    // ! Returns whether this starts a new pause window (so the caller tells
    // the operator once per window, not on every one of the drops it
    // refused while already paused).
    pub fn begin_integrity_pause(&mut self, now: Timestamp, backoff: jiff::SignedDuration) -> bool {
        let already_paused = self.integrity_paused(now);

        self.integrity_paused_until = now
            .checked_add(backoff)
            .ok()
            .or(self.integrity_paused_until);

        !already_paused
    }

    pub fn note_claimed(
        &mut self,
        drop_id: &str,
        quest_grant: Option<u32>,
        periods_done: Option<u32>,
        now: Timestamp,
    ) {
        self.failed.remove(drop_id);
        self.rejected.remove(drop_id);

        if let Some(grant) = quest_grant {
            self.windows.insert(drop_id.to_owned(), grant);
        } else if let Some(done) = periods_done {
            self.kept.periods.insert(
                drop_id.to_owned(),
                Award {
                    at: now,
                    count: done + 1,
                },
            );
        } else {
            self.drops.insert(drop_id.to_owned());
        }
    }

    pub fn refuse_window(&mut self, drop_id: &str, grant: u32) -> bool {
        self.refused_windows
            .insert(drop_id.to_owned(), grant)
            .is_none()
    }

    // ! Twitch refuses it again at every inventory read until the game account is linked: told once.
    pub fn refuse(&mut self, drop_id: &str, linked: Option<bool>, refusal: Refusal) -> bool {
        self.refused
            .insert(drop_id.to_owned(), (linked, refusal))
            .is_none()
    }

    // ! The game account linked since, or unlinked: the claim is worth sending again at once.
    pub fn forget_stale_refusals(&mut self, campaigns: &HashMap<String, Campaign>) {
        let failed = &mut self.failed;

        self.refused.retain(|drop_id, (linked, _)| {
            let same = campaigns
                .values()
                .find(|c| c.drops.iter().any(|d| &d.id == drop_id))
                .is_some_and(|c| c.linked == *linked);

            if !same {
                failed.remove(drop_id);
            }

            same
        });
    }

    // ! What keeps a drop's claim from reaching the account, as the site's sheet names it.
    pub fn claim_problem(&self, drop_id: &str) -> Option<ProblemCode> {
        if let Some((_, refusal)) = self.refused.get(drop_id) {
            return Some(refusal.problem());
        }

        (self.refused_windows.contains_key(drop_id) || self.rejected.contains(drop_id))
            .then_some(ProblemCode::ClaimRefused)
    }

    pub fn refused_drops(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .refused
            .keys()
            .chain(self.refused_windows.keys())
            .cloned()
            .collect();

        ids.sort();

        ids
    }

    pub fn undelivered(&self, drop_id: &str) -> bool {
        self.refused.contains_key(drop_id)
    }

    pub fn finish(&mut self, campaign_id: &str) -> bool {
        self.finished.insert(campaign_id.to_owned())
    }

    // ! `None`: the Journal was not asked yet.
    pub fn told_unlinked(&self, drop_id: &str) -> Option<bool> {
        self.told_unlinked.get(drop_id).copied()
    }

    pub fn note_unlinked(&mut self, drop_id: &str, told: bool) {
        self.told_unlinked.insert(drop_id.to_owned(), told);
    }

    pub fn forget_stale_told_unlinked(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.told_unlinked.retain(|drop_id, _| {
            campaigns
                .values()
                .any(|c| c.drops.iter().any(|d| &d.id == drop_id))
        });
    }

    // ! Twitch's status and minutes rule a quest group: only while it still says CLAIMABLE for the window claimed is the claim held.
    pub fn settle_quest_windows(
        &mut self,
        quests: &[Quest],
        campaigns: &mut HashMap<String, Campaign>,
    ) {
        let claimable: HashMap<&str, u32> = quests
            .iter()
            .flat_map(|quest| &quest.groups)
            .filter(|group| group.status == QuestStatus::Claimable)
            .map(|group| (group.id.as_str(), group.grant_count))
            .collect();
        let same_window =
            |group_id: &String, grant: &mut u32| claimable.get(group_id.as_str()) == Some(grant);

        self.windows.retain(same_window);
        self.refused_windows.retain(same_window);

        for campaign in campaigns
            .values_mut()
            .filter(|c| c.kind == CampaignKind::Quest)
        {
            for drop in &mut campaign.drops {
                if self.windows.contains_key(&drop.id) {
                    drop.claimed = true;
                    drop.instance_id = None;
                } else if self.refused_windows.contains_key(&drop.id) {
                    drop.instance_id = None;
                }
            }
        }
    }
}
