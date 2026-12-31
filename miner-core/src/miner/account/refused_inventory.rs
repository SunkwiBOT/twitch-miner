// ! For an account with a very long history, Twitch may refuse the whole Drops inventory for hours.
// Its running campaigns are then read one at a time, and what the last good read said stands for the
// others, over a restart too. An answer that shows no progress at all is no proof that there is none:
// nothing is learnt from it.

use serde::{Deserialize, Serialize};

use super::claims::UncheckedClaim;
use super::inventory::{merge_inventory, settle_period, Held};
use super::publisher_links::{KeptLink, PublisherLinks};
use super::*;
use crate::domain::counted_minutes;
use crate::twitch::channels::LOOKUP_BATCH;
use crate::twitch::creator_badges::EventProgress;
use crate::twitch::drops::{claim_id, inventory_refused, Inventory};

// ! The watched streams owe Twitch a minute every minute.
pub(super) const BY_CAMPAIGN_MAX: Duration = Duration::from_secs(15);
// ! After answers that showed nothing: the next ones would not either.
const BY_CAMPAIGN_RETRY: Duration = Duration::from_secs(30 * 60);
// ! A read of hundreds of campaigns is not written at every pass: what moved since comes back with
// the live progress, and the claims have their own record.
const KEPT_EVERY: Duration = Duration::from_secs(30 * 60);

pub(crate) fn kept_inventory_key(account_id: &str) -> String {
    format!("kept_inventory:{account_id}")
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct KeptInventory {
    read_at: Timestamp,
    campaigns: Vec<Campaign>,
    // ! The campaigns listed at that read that the account had not begun.
    not_begun: HashSet<String>,
}

#[derive(Default)]
pub(super) struct RefusedInventory {
    // ! What the disk had at the start, until a read answers or fails.
    kept: Option<KeptInventory>,
    kept_at: Option<tokio::time::Instant>,
    // ! The campaigns asked for one at a time that Twitch did not answer for.
    unanswered: HashSet<String>,
    // ! Those of them no read ever told of: taken as not begun, one already earned would be watched
    // again.
    unknown: HashSet<String>,
    // ! `KeptInventory::not_begun` while that read is the last one: the catalogue describes them,
    // and may come after it.
    not_begun: HashSet<String>,
    silent_until: Option<tokio::time::Instant>,
    // ! Since when, once the log said that Twitch refuses the list.
    told_since: Option<tokio::time::Instant>,
    // ! Twitch refused the list at the last read.
    refusing: bool,
    pub links: PublisherLinks,
}

impl RefusedInventory {
    pub fn new(kept: Option<KeptInventory>, links: Vec<KeptLink>) -> Self {
        Self {
            kept,
            links: PublisherLinks::new(links),
            ..Self::default()
        }
    }

    pub fn unanswered(&self) -> &HashSet<String> {
        &self.unanswered
    }

    pub fn told(&self) -> bool {
        self.told_since.is_some()
    }

    pub fn refusing(&self) -> bool {
        self.refusing
    }

    // ! While the list is refused, one drop finds out for all those of its publisher account.
    pub fn holds_claims_of(&self, campaign: &Campaign, now: tokio::time::Instant) -> bool {
        if self.refusing {
            self.links.holds(campaign, now)
        } else {
            !campaign.claims_delivered()
        }
    }

    // ! An account farming no campaign asks for no list: its claims by hand follow the usual rules.
    pub fn not_asked(&mut self) {
        self.refusing = false;
        self.told_since = None;
    }

    pub fn known(&self, campaign: &Campaign) -> bool {
        !self.unknown.contains(&campaign.id)
    }

    pub fn keep_again(&mut self) {
        self.kept_at = None;
    }

    // ! For how long it had been refused, when the log said so.
    pub fn answered_whole(&mut self) -> Option<Duration> {
        self.unanswered.clear();
        self.unknown.clear();
        self.silent_until = None;
        self.refusing = false;

        self.told_since.take().map(|since| since.elapsed())
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! `refused`: Twitch's answer without its list. An error when nothing more came out of it.
    pub(super) async fn read_by_campaign(&mut self, mut refused: Inventory) -> Result<Inventory> {
        self.stand_on_last_read().await;
        self.begin_refusal();
        self.tell_refusal();
        self.take_told_links(&refused.campaigns);

        let asked = self.campaigns_to_ask(&refused).await;
        let silent = self
            .refused_inventory
            .silent_until
            .is_some_and(|until| tokio::time::Instant::now() < until);
        let progress = if silent {
            HashMap::new()
        } else {
            self.ask_by_campaign(&asked).await?
        };
        let begun: Vec<Campaign> = asked
            .iter()
            .filter_map(|campaign| told(campaign, &self.id, &progress))
            .collect();

        if begun.is_empty() {
            if !progress.is_empty() {
                self.refused_inventory.silent_until =
                    Some(tokio::time::Instant::now() + BY_CAMPAIGN_RETRY);
            }

            if refused.campaigns.is_empty() {
                self.settle_awarded_claims(&refused);

                return Err(inventory_refused());
            }
        }

        let answered = |campaign: &Campaign| {
            !begun.is_empty()
                && campaign
                    .drops
                    .iter()
                    .any(|drop| progress.contains_key(&drop.id))
        };
        let unanswered: Vec<&Campaign> = asked
            .iter()
            .filter(|campaign| !answered(campaign))
            .collect();
        let unknown = unanswered
            .iter()
            .filter(|campaign| !self.told_before(campaign))
            .map(|campaign| campaign.id.clone())
            .collect();

        self.refused_inventory.unanswered = unanswered
            .iter()
            .map(|campaign| campaign.id.clone())
            .collect();
        self.refused_inventory.unknown = unknown;

        refused.campaigns.extend(begun);

        Ok(refused)
    }

    pub(super) fn begin_refusal(&mut self) {
        if std::mem::replace(&mut self.refused_inventory.refusing, true) {
            return;
        }

        self.refused_inventory
            .links
            .take_from_list(self.campaigns.values());
        self.refused_inventory
            .links
            .tell(self.campaigns.values_mut());
    }

    // ! One warning for as long as it lasts, one line once it answers.
    pub(super) fn tell_refusal(&mut self) {
        if self.refused_inventory.told_since.is_none() {
            self.refused_inventory.told_since = Some(tokio::time::Instant::now());

            tracing::warn!(
                account = %self.login,
                "Twitch refuses this account's Drops inventory: its campaigns are read one at a time until it answers again",
            );
        }
    }

    pub(super) fn tell_refusal_over(&self, lasted: Duration) {
        tracing::info!(
            account = %self.login,
            minutes = lasted.as_secs() / 60,
            "Twitch gives this account's Drops inventory again",
        );
    }

    // ! Each claim is looked for in its own campaign's answer, at every pass until one tells.
    pub(super) async fn settle_by_campaign(&mut self) {
        if !self.refused_inventory.refusing || self.status == AccountStatus::LoginRequired {
            return;
        }

        let mut asked: Vec<Campaign> = self
            .campaigns
            .values()
            .filter(|campaign| {
                campaign.kind == CampaignKind::Drops
                    && self
                        .unchecked_claims
                        .iter()
                        .any(|claim| claim.campaign_id() == campaign.id)
            })
            .cloned()
            .collect();

        if asked.is_empty() {
            return;
        }

        asked.sort_by(|a, b| a.id.cmp(&b.id));

        let progress = match self.ask_by_campaign(&asked).await {
            Ok(progress) => progress,
            Err(error) => return self.handle_error(error).await,
        };
        let answered = Inventory {
            campaigns: asked
                .iter()
                .filter_map(|campaign| told(campaign, &self.id, &progress))
                .collect(),
            partial: true,
            ..Inventory::default()
        };

        for campaign in &answered.campaigns {
            self.refused_inventory.unanswered.remove(&campaign.id);
        }

        let mut settled = Vec::new();
        let mut presumed = Vec::new();
        let tells = |campaigns: &[Campaign], claim: &UncheckedClaim| {
            campaigns
                .iter()
                .any(|campaign| campaign.id == claim.campaign_id())
        };

        for (claim, reached) in self.checked_claims(&answered) {
            if reached || tells(&answered.campaigns, &claim) {
                settled.push((claim, reached));
            } else if !(claim.untold() && tells(&asked, &claim)) {
                self.unchecked_claims.push(claim);
            } else if claim.accepted() {
                // ! Nothing tells of it for minutes: Twitch took it and did not say that the account
                // is not linked, so it counts as made.
                presumed.push(claim);
            } else {
                self.claim_lost(&claim);
            }
        }

        // ! Its award comes with a later inventory: it is this claim's, never another Drop's.
        let mut given: Vec<&mut UncheckedClaim> = settled
            .iter_mut()
            .filter(|(_, reached)| *reached)
            .map(|(claim, _)| claim)
            .chain(&mut presumed)
            .collect();

        for index in 0..given.len() {
            let (done, others) = given.split_at_mut(index + 1);
            let claim = &*done[index];

            self.claims.kept.expect_awards(claim.awards_after());

            for other in others
                .iter_mut()
                .map(|other| &mut **other)
                .chain(&mut self.unchecked_claims)
            {
                other.follows(claim);
            }
        }

        self.settle_checked_claims(settled);

        for claim in &presumed {
            self.claim_presumed(claim);
        }
    }

    // ! The running campaigns with a Drop left to claim, those the account began first.
    async fn campaigns_to_ask(&self, refused: &Inventory) -> Vec<Campaign> {
        let now = Timestamp::now();
        let catalog = self.context.catalog.read().await;
        let left = |campaign: &&Campaign| {
            campaign.kind == CampaignKind::Drops
                && campaign.active_at(now)
                && !refused.campaigns.iter().any(|told| told.id == campaign.id)
                && campaign.drops.iter().any(|drop| {
                    drop.repeat.is_some() || !(drop.claimed || self.claims.was_claimed(&drop.id))
                })
        };
        let mut asked: Vec<Campaign> = self
            .campaigns
            .values()
            .chain(
                catalog
                    .campaigns
                    .iter()
                    .filter(|campaign| !self.campaigns.contains_key(&campaign.id)),
            )
            .filter(left)
            .cloned()
            .collect();

        asked.sort_by(|a, b| {
            (!a.in_inventory, a.ends_at, &a.id).cmp(&(!b.in_inventory, b.ends_at, &b.id))
        });

        asked
    }

    // ! Stops at the first request that fails: Twitch is busy, and the campaigns not answered for
    // stay as they were known.
    async fn ask_by_campaign(
        &self,
        asked: &[Campaign],
    ) -> Result<HashMap<String, Option<EventProgress>>> {
        let mut progress = HashMap::new();
        let reads = async {
            for campaigns in asked.chunks(LOOKUP_BATCH) {
                let ids: Vec<String> = campaigns.iter().map(|c| c.id.clone()).collect();

                progress.extend(self.client.drop_progress(&ids).await?);
            }

            Ok::<(), Error>(())
        };

        match tokio::time::timeout(BY_CAMPAIGN_MAX, reads).await {
            Ok(Err(Error::Unauthorized)) => return Err(Error::Unauthorized),
            Ok(Err(error)) => {
                tracing::debug!(account = %self.login, %error, "the progress of some campaigns was not read");
            }
            Ok(Ok(())) => {}
            Err(_) => {
                tracing::debug!(account = %self.login, "the progress of the campaigns took too long");
            }
        }

        Ok(progress)
    }

    // ! A campaign under way that Twitch did not answer for shows what an older read said.
    pub(super) fn shows_unanswered(&self) -> bool {
        self.refused_inventory.unanswered.iter().any(|id| {
            self.campaigns
                .get(id)
                .is_some_and(|campaign| campaign.in_inventory)
        })
    }

    // ! Not begun at the last read, a campaign running then is known as such.
    fn told_before(&self, campaign: &Campaign) -> bool {
        self.campaigns.get(&campaign.id).is_some_and(|known| {
            known.in_inventory
                || self
                    .inventory_answered_at
                    .is_some_and(|at| campaign.starts_at <= at)
        })
    }

    // ! After a start, the last read is the one the disk kept, with the claims made since. The
    // campaigns it knew as not begun join it as the catalogue gives them; any other stays out until
    // a read tells of it.
    pub(super) async fn stand_on_last_read(&mut self) {
        if let Some(kept) = self.refused_inventory.kept.take() {
            if self.inventory_read_at.is_none() {
                let now = Timestamp::now();

                self.inventory_read_at = Some(kept.read_at);
                self.inventory_answered_at = Some(kept.read_at);
                self.refused_inventory.not_begun = kept.not_begun;

                let claims = &self.claims;

                self.campaigns.extend(
                    kept.campaigns
                        .into_iter()
                        .filter(|campaign| campaign.ends_at > now)
                        .map(|mut campaign| {
                            take_claims(&mut campaign, claims, now);

                            (campaign.id.clone(), campaign)
                        }),
                );
            }
        }

        let missing: Vec<Campaign> = self
            .context
            .catalog
            .read()
            .await
            .campaigns
            .iter()
            .filter(|campaign| {
                self.refused_inventory.not_begun.contains(&campaign.id)
                    && !self.campaigns.contains_key(&campaign.id)
            })
            .cloned()
            .collect();

        if missing.is_empty() {
            return;
        }

        let ids: HashSet<String> = missing.iter().map(|c| c.id.clone()).collect();
        let badges = self.context.badges.read().await;
        let merged = merge_inventory(
            missing,
            Inventory {
                partial: true,
                ..Inventory::default()
            },
            &Held {
                user_id: &self.id,
                quests: &[],
                badges: &badges.badges,
                owned: &OwnedBadges::new(&self.owned_badges),
                campaigns: &self.campaigns,
                claims: &self.claims,
            },
            Timestamp::now(),
        );

        drop(badges);

        self.campaigns.extend(
            merged
                .campaigns
                .into_iter()
                .filter(|(id, _)| ids.contains(id)),
        );
        self.refused_inventory
            .links
            .tell(self.campaigns.values_mut());
    }

    pub(super) fn keep_inventory(&mut self, now: tokio::time::Instant) {
        self.refused_inventory.kept = None;
        self.refused_inventory.not_begun.clear();

        let Some(read_at) = self.inventory_read_at.filter(|_| {
            self.refused_inventory
                .kept_at
                .is_none_or(|at| now.duration_since(at) >= KEPT_EVERY)
        }) else {
            return;
        };
        let (begun, not_begun): (Vec<&Campaign>, Vec<&Campaign>) = self
            .campaigns
            .values()
            .filter(|campaign| campaign.kind == CampaignKind::Drops && campaign.ends_at > read_at)
            .partition(|campaign| campaign.in_inventory);
        let kept = KeptInventory {
            read_at,
            campaigns: begun
                .into_iter()
                .map(|campaign| Campaign {
                    live_channels: Vec::new(),
                    live_channels_read_at: None,
                    ..campaign.clone()
                })
                .collect(),
            not_begun: not_begun
                .into_iter()
                .filter(|campaign| campaign.starts_at <= read_at)
                .map(|campaign| campaign.id.clone())
                .collect(),
        };
        let stored = serde_json::to_string(&kept)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&kept_inventory_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        self.refused_inventory.kept_at = Some(now);

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the Drops inventory could not be stored");
        }
    }
}

// ! The claims are kept as they are made, the inventory only now and then.
fn take_claims(campaign: &mut Campaign, claims: &ClaimRegistry, now: Timestamp) {
    let mut claimed: Vec<String> = Vec::new();

    for drop in &mut campaign.drops {
        if let Some(repeat) = drop.repeat {
            let period = claims.kept.periods.get(&drop.id);
            let known = drop
                .next_period_at
                .zip(repeat.every())
                .and_then(|(next, every)| next.checked_sub(every).ok())
                .map(|at| Award {
                    at,
                    count: drop.periods_done,
                });

            drop.claimed |= period.is_some_and(|period| period.count > drop.periods_done);
            settle_period(drop, known.as_ref(), period, now);
        } else if claims.kept_claimed(&drop.id) {
            drop.claimed = true;
            drop.current_minutes = drop.required_minutes;
        }

        if drop.claimed {
            drop.instance_id = None;
            claimed.push(drop.id.clone());
        }
    }

    for drop_id in &claimed {
        campaign.open_after(drop_id);
    }
}

// ! The campaign as the account has it, once the answer shows it began it.
fn told(
    campaign: &Campaign,
    user_id: &str,
    progress: &HashMap<String, Option<EventProgress>>,
) -> Option<Campaign> {
    let of = |drop_id: &str| progress.get(drop_id).copied().flatten();

    if !campaign
        .drops
        .iter()
        .any(|drop| of(&drop.id).is_some_and(|me| shows_progress(&me)))
    {
        return None;
    }

    let mut campaign = campaign.clone();

    campaign.in_inventory = true;

    for drop in &mut campaign.drops {
        let me = of(&drop.id);

        // ! Not told here: the rewards it waits for say it, or its own minutes.
        if !drop.precondition_drop_ids.is_empty() || me.is_some_and(|me| me.minutes > 0) {
            drop.preconditions_met = None;
        }

        let Some(me) = me else {
            continue;
        };

        drop.current_minutes = counted_minutes(me.minutes, drop.required_minutes);
        drop.current_subs = me.subs;
        drop.claimed = me.status == QuestStatus::Claimed;

        match me.status {
            QuestStatus::Claimed => drop.instance_id = None,
            QuestStatus::Claimable if drop.instance_id.is_none() => {
                drop.instance_id = Some(claim_id(user_id, &campaign.id, &drop.id));
            }
            _ => {}
        }
    }

    Some(campaign)
}

fn shows_progress(me: &EventProgress) -> bool {
    me.minutes > 0
        || me.subs > 0
        || matches!(
            me.status,
            QuestStatus::InProgress | QuestStatus::Claimable | QuestStatus::Claimed
        )
}
