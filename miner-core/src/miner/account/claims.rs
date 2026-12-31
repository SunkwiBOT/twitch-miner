use super::publisher_links::{link_key, needs_account};
use super::refused_inventory::BY_CAMPAIGN_MAX;
use super::*;

// ! The `status` of the journal line telling a claim Twitch accepted but
// never delivered (`claim_unconfirmed`).
const UNCONFIRMED_CLAIM: &str = "NOT_IN_INVENTORY";
// ! How long auto-claim pauses on this account once Twitch refuses a claim
// over an integrity check it cannot pass: a `web`-type token never
// passes this check, so retrying every tick only burns a failing mutation
// every 20 s forever.
const INTEGRITY_BACKOFF: jiff::SignedDuration = jiff::SignedDuration::from_hours(6);
// ! Twitch's inventory can show a claim it accepted most of a minute later: missing from it before
// that, the claim is not told as undelivered.
const DELIVERY_WAIT: Duration = Duration::from_secs(60);

pub(super) struct UncheckedClaim {
    campaign_id: String,
    campaign_name: String,
    drop_id: String,
    drop_name: String,
    // ! Twitch answered `Claimed`: missing from the inventory, it was accepted and not delivered.
    // A claim whose answer was lost may never have reached Twitch: missing, it is only tried again.
    accepted: bool,
    held_since: tokio::time::Instant,
    // ! How many times each of its rewards was given before it.
    awards: Vec<(String, u32)>,
    // ! What it was sent with: nothing gives it again while Twitch refuses the inventory.
    instance: Option<String>,
    // ! The rewards received, read since, do not hold one more of them.
    undelivered: bool,
}

impl UncheckedClaim {
    fn may_show_late(&self) -> bool {
        self.held_since.elapsed() < DELIVERY_WAIT
    }

    // ! An inventory has been read since: its rewards said nothing either.
    pub(super) fn untold(&self) -> bool {
        self.held_since.elapsed() >= INVENTORY_INTERVAL
    }

    pub(super) fn accepted(&self) -> bool {
        self.accepted
    }

    pub(super) fn awards_after(&self) -> impl Iterator<Item = (&str, u32)> {
        self.awards
            .iter()
            .map(|(reward, count)| (reward.as_str(), count.saturating_add(1)))
    }

    // ! Another claim gave some of the same rewards first.
    pub(super) fn follows(&mut self, given: &Self) {
        for (reward, count) in &mut self.awards {
            if given.awards.iter().any(|(other, _)| other == reward) {
                *count = count.saturating_add(1);
            }
        }
    }

    // ! The rewards received come whole beside the list Twitch refuses, the claimed ones at last a
    // minute later.
    fn missing_from(&self, inventory: &crate::twitch::drops::Inventory) -> bool {
        self.accepted
            && inventory.partial
            && !inventory.awards.is_empty()
            && !self.may_show_late()
            && self.awards.iter().any(|(reward, before)| {
                inventory
                    .awards
                    .get(reward)
                    .is_none_or(|award| award.count <= *before)
            })
    }

    pub(super) fn campaign_id(&self) -> &str {
        &self.campaign_id
    }

    pub(super) fn is_of(&self, drop_id: &str) -> bool {
        self.drop_id == drop_id
    }
}

// ! What the inventory says of a claim Twitch accepted.
enum Delivery {
    Reached,
    Awaited,
    // ! Nothing is given until the publisher account is linked.
    NotLinked,
}

fn not_linked() -> Error {
    Error::ClaimRefused("the publisher account is not linked".to_owned())
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! A finished drop an unlinked game account holds back is told whether or
    // not this account claims on its own: what the user has to do is link it.
    pub(super) async fn claim_available_drops(&mut self) {
        self.tell_unlinked_drops();
        self.tell_ready_drops();

        if !self.settings.drops.auto_claim || self.claims.integrity_paused(Timestamp::now()) {
            return;
        }

        self.claims.forget_stale_refusals(&self.campaigns);
        self.claims.forget_stale_failures(&self.campaigns);

        let now = tokio::time::Instant::now();
        let settings = &self.settings;
        let ignored_drops = &settings.ignored_drop_ids();
        let unchecked = &self.unchecked_claims;
        let registry = &self.claims;
        let refused = &self.refused_inventory;
        let claimable: Vec<(String, String, String, String, Option<String>)> = self
            .campaigns
            .values()
            .filter(|c| !refused.holds_claims_of(c, now))
            .flat_map(|c| {
                c.drops
                    .iter()
                    .filter(|d| {
                        d.claimable()
                            && scheduler::auto_claims(settings, c, d, ignored_drops)
                            && !unchecked.iter().any(|claim| claim.drop_id == d.id)
                            && registry.claim_due(&d.id, now)
                    })
                    .map(move |d| {
                        (
                            c.id.clone(),
                            c.name.clone(),
                            d.id.clone(),
                            d.name.clone(),
                            d.instance_id.clone(),
                        )
                    })
            })
            .collect();

        for (campaign_id, campaign_name, drop_id, drop_name, instance) in claimable {
            let Some(instance) = instance else {
                // ! `claimable()` above already requires an instance id, on the same
                // unmutated snapshot: unreachable unless that guard changes.
                tracing::debug!(account = %self.login, drop = %drop_name, "claimable drop had no instance id");

                continue;
            };

            // ! The others wait for the next pass.
            if self.refused_inventory.refusing() && now.elapsed() >= BY_CAMPAIGN_MAX {
                break;
            }

            // ! What the claims just before told of its publisher account.
            if self.campaigns.get(&campaign_id).is_none_or(|campaign| {
                self.refused_inventory
                    .holds_claims_of(campaign, tokio::time::Instant::now())
            }) {
                continue;
            }

            let answer = self
                .send_claim(Some((&campaign_id, &drop_id)), &instance)
                .await;

            if answer.is_ok() {
                self.claims.claim_answered(&drop_id);
            }

            match answer {
                Ok(ClaimOutcome::Claimed | ClaimOutcome::AlreadyClaimed)
                    if self.creator_campaign(&campaign_id) =>
                {
                    self.claims.claim_settled(&drop_id);
                    self.creator_badge_obtained(&campaign_id, &drop_id);
                }
                Ok(ClaimOutcome::AlreadyClaimed) => {
                    self.claims.claim_settled(&drop_id);
                    self.record_claim(&campaign_id, &drop_id, false);

                    let event = self
                        .emit(
                            EventKind::Info,
                            format!("{drop_name} was already claimed on Twitch"),
                        )
                        .context(EventContext {
                            notice: Some(Notice::DropAlreadyClaimed),
                            drop_name: Some(drop_name),
                            ..EventContext::drop(&campaign_id, &drop_id)
                        });

                    self.publish(event);
                }
                Ok(outcome @ (ClaimOutcome::Claimed | ClaimOutcome::NotLinked)) => {
                    match self.delivery(&campaign_id, &drop_id, &outcome).await {
                        Ok(Delivery::Reached) => {
                            self.record_claim(&campaign_id, &drop_id, true);
                            self.tell_claimed(&campaign_id, &campaign_name, &drop_id, &drop_name);
                        }
                        Ok(Delivery::NotLinked) => {
                            tracing::debug!(account = %self.login, drop = %drop_name, "claimed without a linked publisher account: nothing is given");
                        }
                        Ok(Delivery::Awaited) => {
                            let claim = self.unchecked(
                                campaign_id,
                                campaign_name,
                                drop_id,
                                drop_name,
                                true,
                            );

                            self.check_later(claim);
                        }
                        // ! Twitch already confirmed the claim mutation itself
                        // (`Claimed`): a session lost right after, before the
                        // inventory read that would have confirmed delivery,
                        // still resolves through a later one instead of
                        // losing the claim in `handle_error`.
                        Err(Error::Unauthorized) => {
                            let claim = self.unchecked(
                                campaign_id,
                                campaign_name,
                                drop_id,
                                drop_name,
                                true,
                            );

                            self.check_later(claim);
                            self.handle_error(Error::Unauthorized).await;
                        }
                        Err(error) => self.handle_error(error).await,
                    }
                }
                Ok(ClaimOutcome::Refused(status))
                    if self.quest_group(&drop_id).is_some()
                        || self.creator_campaign(&campaign_id) =>
                {
                    let first = match self.quest_group(&drop_id).map(|g| g.grant_count) {
                        Some(grant) => self.claims.refuse_window(&drop_id, grant),
                        None => self.creators.refuse(&drop_id),
                    };

                    if first {
                        let event = self
                            .emit(
                                EventKind::Error,
                                format!("Twitch refused the claim of {drop_name} ({status})"),
                            )
                            .context(EventContext {
                                status: Some(status.to_string()),
                                drop_name: Some(drop_name.clone()),
                                ..EventContext::drop(&campaign_id, &drop_id)
                            });

                        self.publish(event);
                    }

                    if let Some(drop) = self
                        .campaigns
                        .get_mut(&campaign_id)
                        .and_then(|c| c.drops.iter_mut().find(|d| d.id == drop_id))
                    {
                        drop.instance_id = None;
                    }
                }
                Ok(ClaimOutcome::Refused(status)) => {
                    let linked = self.campaigns.get(&campaign_id).and_then(|c| c.linked);

                    self.claims
                        .claim_failed(&drop_id, tokio::time::Instant::now());

                    if self.claims.refuse(&drop_id, linked, Refusal::NeedsLink) {
                        let event = self
                            .emit(
                                EventKind::Error,
                                format!(
                                    "Twitch refused the claim of {drop_name} ({status}): link the publisher account"
                                ),
                            )
                            .context(EventContext {
                                notice: Some(Notice::ClaimNeedsLink),
                                status: Some(status.to_string()),
                                drop_name: Some(drop_name.clone()),
                                ..EventContext::campaign(&campaign_id)
                            });

                        self.publish(event);
                    } else {
                        tracing::debug!(account = %self.login, drop = %drop_name, %status, "claim still refused");
                    }

                    self.wait_for_claim_id(&campaign_id, &drop_id);
                }
                Err(error) if error.code() == ErrorCode::IntegrityCheckFailed => {
                    self.wait_for_claim_id(&campaign_id, &drop_id);

                    if self
                        .claims
                        .begin_integrity_pause(Timestamp::now(), INTEGRITY_BACKOFF)
                    {
                        let event = self
                            .emit(
                                EventKind::Error,
                                "Twitch refused a claim over an integrity check this account cannot pass: sign in again with the device code to claim drops",
                            )
                            .context(EventContext {
                                drop_name: Some(drop_name.clone()),
                                error_code: Some(ErrorCode::IntegrityCheckFailed),
                                ..EventContext::drop(&campaign_id, &drop_id)
                            });

                        self.publish(event);
                    }
                }
                Err(error) => {
                    // ! The mutation itself may have reached Twitch despite
                    // losing the answer (a network drop during its own
                    // retries): remembered here, so a later inventory read
                    // still resolves it as this app's own claim instead of
                    // retrying it (and reading a subsequent "already claimed"
                    // as one made elsewhere). The regular inventory read
                    // settles the next failures of a streak.
                    let first = self
                        .claims
                        .claim_failed(&drop_id, tokio::time::Instant::now());

                    if error.refused_by_twitch() {
                        self.claims.claim_rejected(&drop_id);
                    }

                    let claim =
                        self.unchecked(campaign_id, campaign_name, drop_id, drop_name, false);

                    if first {
                        self.check_later(claim);
                    } else {
                        self.hold_unchecked(claim);
                    }

                    self.handle_error(error).await;
                }
            }
        }
    }

    // ! See `Campaign::claims_delivered`: told once per drop, not every tick,
    // for the user to act on. One stands for all those of its publisher account.
    fn tell_unlinked_drops(&mut self) {
        self.claims.forget_stale_told_unlinked(&self.campaigns);

        let settings = &self.settings;
        let ignored_drops = &settings.ignored_drop_ids();
        let unlinked: Vec<(String, String, String)> = self
            .campaigns
            .values()
            .filter(|c| !c.claims_delivered())
            .flat_map(|c| {
                c.drops
                    .iter()
                    .filter(|d| {
                        d.claimable() && scheduler::auto_claims(settings, c, d, ignored_drops)
                    })
                    .map(move |d| (c.id.clone(), d.id.clone(), d.name.clone()))
            })
            .collect();

        for (campaign_id, drop_id, drop_name) in unlinked {
            if self.told_unlinked(&drop_id) || self.told_of_same_account(&campaign_id) {
                continue;
            }

            self.claims.note_unlinked(&drop_id, true);

            let campaign = self.campaigns.get(&campaign_id);
            let site = SiteEventDetail::ActionNeeded {
                action: ActionEvent {
                    reason: ActionReason::AccountLinkRequired,
                    campaign_id: Some(campaign_id.clone()),
                    campaign_name: campaign.map(|campaign| campaign.name.clone()),
                    drop_name: Some(drop_name.clone()),
                    url: campaign.and_then(|campaign| campaign.link_url.clone()),
                },
            };
            let event = self
                .emit(
                    EventKind::DropUnlinked,
                    format!("{drop_name} is done: link the publisher account to claim it"),
                )
                .context(EventContext {
                    drop_name: Some(drop_name),
                    ..EventContext::drop(&campaign_id, &drop_id)
                })
                .site(site);

            self.publish(event);
        }
    }

    fn told_of_same_account(&mut self, campaign_id: &str) -> bool {
        let Some(account) = self
            .campaigns
            .get(campaign_id)
            .filter(|campaign| needs_account(campaign))
            .map(link_key)
        else {
            return false;
        };
        let drops: Vec<String> = self
            .campaigns
            .values()
            .filter(|campaign| needs_account(campaign) && link_key(campaign) == account)
            .flat_map(|campaign| &campaign.drops)
            .map(|drop| drop.id.clone())
            .collect();

        drops.iter().any(|drop_id| self.told_unlinked(drop_id))
    }

    // ! The Journal is asked once of each drop.
    fn told_unlinked(&mut self, drop_id: &str) -> bool {
        if let Some(told) = self.claims.told_unlinked(drop_id) {
            return told;
        }

        match self.context.store.told_unlinked(&self.id, drop_id) {
            Ok(told) => {
                self.claims.note_unlinked(drop_id, told);

                told
            }
            Err(error) => {
                tracing::warn!(account = %self.login, %error, "the journal could not be read");

                false
            }
        }
    }

    // ! A list that answers settles the claim, whatever Twitch said of the link.
    async fn delivery(
        &mut self,
        campaign_id: &str,
        drop_id: &str,
        outcome: &ClaimOutcome,
    ) -> Result<Delivery> {
        let not_linked = *outcome == ClaimOutcome::NotLinked;

        if !(not_linked && self.refused_inventory.refusing()) {
            let delivery = self.claim_confirmed(campaign_id, drop_id).await?;

            if !not_linked
                || !self.refused_inventory.refusing()
                || matches!(delivery, Delivery::Reached)
            {
                return Ok(delivery);
            }
        }

        self.learn_link(campaign_id, drop_id, false);

        Ok(Delivery::NotLinked)
    }

    // ! `claimDropRewards` answers ELIGIBLE_FOR_ALL even when the reward never
    // reaches the account (a publisher account Twitch does not see as linked):
    // only the inventory read right after says whether it did. A repeated
    // reward, a quest group or a channel's badge is settled by its own period,
    // window or progress instead. An inventory that cannot be read now settles
    // nothing: the next one that can does.
    async fn claim_confirmed(&mut self, campaign_id: &str, drop_id: &str) -> Result<Delivery> {
        let Some(drop) = self
            .campaigns
            .get(campaign_id)
            .filter(|campaign| !campaign.of_creator())
            .and_then(|campaign| campaign.drops.iter().find(|drop| drop.id == drop_id))
            .filter(|drop| drop.repeat.is_none() && self.quest_group(drop_id).is_none())
            .cloned()
        else {
            return Ok(Delivery::Reached);
        };

        // ! Its own campaign says it, with those of the other claims (`settle_by_campaign`).
        if self.refused_inventory.refusing() {
            return Ok(Delivery::Awaited);
        }

        // ! Twitch's own inventory can lag a few seconds behind a claim it
        // just accepted: two more reads, spaced apart, before the claim is
        // left to the next inventory reads.
        const RETRY_WAITS: [std::time::Duration; 2] = [
            std::time::Duration::from_secs(3),
            std::time::Duration::from_secs(5),
        ];
        let mut waits = RETRY_WAITS.iter();

        loop {
            match self
                .client
                .inventory(self.refused_inventory.refusing())
                .await
            {
                Ok(inventory) if inventory::claim_reached(&inventory, &drop, &self.claims.kept) => {
                    self.claims
                        .kept
                        .see_awards(drop.benefits.iter(), &inventory.awards);

                    return Ok(Delivery::Reached);
                }
                Ok(inventory) if inventory.partial => {
                    self.begin_refusal();

                    return Ok(Delivery::Awaited);
                }
                Ok(_) => {
                    let Some(&wait) = waits.next() else {
                        return Ok(Delivery::Awaited);
                    };

                    tokio::time::sleep(wait).await;
                }
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) => {
                    tracing::debug!(account = %self.login, drop = %drop.name, %error, "claim not checked against the inventory");

                    if twitch::busy(&error) {
                        self.begin_refusal();
                    }

                    return Ok(Delivery::Awaited);
                }
            }
        }
    }

    fn unchecked(
        &self,
        campaign_id: String,
        campaign_name: String,
        drop_id: String,
        drop_name: String,
        accepted: bool,
    ) -> UncheckedClaim {
        let drop = self
            .campaigns
            .get(&campaign_id)
            .and_then(|campaign| campaign.drops.iter().find(|drop| drop.id == drop_id));
        let instance = drop.and_then(|drop| drop.instance_id.clone());
        let awards = drop
            .map(|drop| {
                drop.benefits
                    .iter()
                    .map(|benefit| (benefit.id.clone(), self.claims.kept.awards_of(&benefit.id)))
                    .collect()
            })
            .unwrap_or_default();

        UncheckedClaim {
            campaign_id,
            campaign_name,
            drop_id,
            drop_name,
            accepted,
            held_since: tokio::time::Instant::now(),
            awards,
            instance,
            undelivered: false,
        }
    }

    // ! Neither counted nor told nor claimed again until a read says whether it arrived: the
    // inventory's, asked for at the next tick, or its own campaign's while the inventory is refused.
    fn check_later(&mut self, claim: UncheckedClaim) {
        self.read_inventory_for_claim();
        self.hold_unchecked(claim);
    }

    // ! Refused, the inventory says no more of a claim for being asked again: it keeps its interval.
    fn read_inventory_for_claim(&mut self) {
        if !self.refused_inventory.refusing() {
            self.inventory_at = None;
        }
    }

    fn hold_unchecked(&mut self, claim: UncheckedClaim) {
        if let Some(drop) = self
            .campaigns
            .get_mut(&claim.campaign_id)
            .and_then(|c| c.drops.iter_mut().find(|d| d.id == claim.drop_id))
        {
            drop.instance_id = None;
        }

        self.unchecked_claims.push(claim);
    }

    // ! The next inventory gives its claim id again. Refused, none would: the claim keeps it, and its
    // own wait.
    fn wait_for_claim_id(&mut self, campaign_id: &str, drop_id: &str) {
        if self.refused_inventory.refusing() {
            return;
        }

        if let Some(drop) = self
            .campaigns
            .get_mut(campaign_id)
            .and_then(|c| c.drops.iter_mut().find(|d| d.id == drop_id))
        {
            drop.instance_id = None;
        }
    }

    fn give_claim_id_back(&mut self, claim: &UncheckedClaim) {
        if !self.refused_inventory.refusing() {
            return;
        }

        if let Some(drop) = self
            .campaigns
            .get_mut(&claim.campaign_id)
            .and_then(|c| c.drops.iter_mut().find(|d| d.id == claim.drop_id))
            .filter(|drop| !drop.claimed && drop.instance_id.is_none())
        {
            drop.instance_id.clone_from(&claim.instance);
        }
    }

    // ! A badge's claim whose answer was lost: its progress, read since, says it is held, or still to
    // claim. No inventory knows of it.
    pub(super) fn settle_creator_claims(&mut self, asked_at: tokio::time::Instant) {
        let untold = self.creators.untold_since(asked_at);
        let campaigns = &self.campaigns;

        self.unchecked_claims.retain(|claim| {
            untold.contains(&claim.campaign_id)
                || !campaigns
                    .get(&claim.campaign_id)
                    .is_some_and(Campaign::of_creator)
        });
    }

    pub(super) fn awaits_a_delivery(&self) -> bool {
        !self.refused_inventory.refusing()
            && self.unchecked_claims.iter().any(|claim| claim.accepted)
    }

    // ! Neither the list nor its campaign's own answer says whether it arrived.
    fn unanswered(&self, claim: &UncheckedClaim) -> bool {
        self.refused_inventory
            .unanswered()
            .contains(&claim.campaign_id)
    }

    // ! With the inventory read that settles them, before its merge. Each reward received is of one
    // claim only.
    pub(super) fn checked_claims(
        &mut self,
        inventory: &crate::twitch::drops::Inventory,
    ) -> Vec<(UncheckedClaim, bool)> {
        if self.unchecked_claims.is_empty() {
            return Vec::new();
        }

        let campaigns = &self.campaigns;
        let mut kept = self.claims.kept.clone();

        std::mem::take(&mut self.unchecked_claims)
            .into_iter()
            .map(|mut claim| {
                let drop = campaigns
                    .get(&claim.campaign_id)
                    .and_then(|c| c.drops.iter().find(|d| d.id == claim.drop_id));
                let reached =
                    drop.is_some_and(|drop| inventory::claim_reached(inventory, drop, &kept));

                if reached {
                    let after: Vec<(&str, u32)> = claim
                        .awards
                        .iter()
                        .map(|(reward, _)| {
                            (reward.as_str(), kept.awards_of(reward).saturating_add(1))
                        })
                        .collect();

                    kept.expect_awards(after.into_iter());
                } else {
                    claim.undelivered = claim.missing_from(inventory);
                }

                (claim, reached)
            })
            .collect()
    }

    // ! The rewards received come whole beside the list Twitch refused: a claim they show arrived,
    // those they do not show did not, the others wait for a read that tells of their campaign.
    pub(super) fn settle_awarded_claims(&mut self, refused: &crate::twitch::drops::Inventory) {
        let (told, waiting): (Vec<_>, Vec<_>) = self
            .checked_claims(refused)
            .into_iter()
            .partition(|(claim, reached)| *reached || claim.undelivered);

        self.unchecked_claims
            .extend(waiting.into_iter().map(|(claim, _)| claim));

        for (claim, _) in told.iter().filter(|(_, reached)| *reached) {
            if let Some(drop) = self
                .campaigns
                .get(&claim.campaign_id)
                .and_then(|c| c.drops.iter().find(|d| d.id == claim.drop_id))
            {
                self.claims
                    .kept
                    .see_awards(drop.benefits.iter(), &refused.awards);
            }
        }

        self.settle_checked_claims(told);
    }

    pub(super) fn settle_checked_claims(&mut self, checked: Vec<(UncheckedClaim, bool)>) {
        for (claim, reached) in checked {
            if reached {
                self.record_claim(&claim.campaign_id, &claim.drop_id, true);
                self.tell_claimed(
                    &claim.campaign_id,
                    &claim.campaign_name,
                    &claim.drop_id,
                    &claim.drop_name,
                );
            } else if !claim.undelivered
                && (self.unanswered(&claim)
                    || (claim.may_show_late()
                        && (claim.accepted || self.refused_inventory.refusing())))
            {
                self.hold_unchecked(claim);
            } else if claim.accepted {
                self.claim_unconfirmed(&claim);
            } else {
                self.claim_lost(&claim);
            }
        }
    }

    // ! Sent again after its own wait.
    pub(super) fn claim_lost(&mut self, claim: &UncheckedClaim) {
        tracing::debug!(account = %self.login, drop = %claim.drop_name, "a claim whose answer was lost never reached the inventory, claimed again");

        self.give_claim_id_back(claim);
    }

    // ! Twitch took it and says nothing more: no proof that its publisher account is linked.
    pub(super) fn claim_presumed(&mut self, claim: &UncheckedClaim) {
        self.count_claim(&claim.campaign_id, &claim.drop_id, true);
        self.tell_claimed(
            &claim.campaign_id,
            &claim.campaign_name,
            &claim.drop_id,
            &claim.drop_name,
        );
    }

    pub(super) fn drop_granted(&mut self, campaign_id: &str, drop_id: &str) {
        let Some((campaign_name, drop_name)) =
            self.campaigns.get(campaign_id).and_then(|campaign| {
                let drop = campaign.drops.iter().find(|drop| drop.id == drop_id)?;

                Some((campaign.name.clone(), drop.name.clone()))
            })
        else {
            return;
        };

        self.record_claim(campaign_id, drop_id, true);
        self.tell_claimed(campaign_id, &campaign_name, drop_id, &drop_name);
    }

    // ! Told once like a refusal, and tried again after a growing wait: the claim
    // goes through once the link is made.
    fn claim_unconfirmed(&mut self, claim: &UncheckedClaim) {
        let UncheckedClaim {
            campaign_id,
            drop_id,
            drop_name,
            ..
        } = claim;
        let linked = self.campaigns.get(campaign_id).and_then(|c| c.linked);

        self.claims
            .claim_failed(drop_id, tokio::time::Instant::now());

        if self.claims.refuse(drop_id, linked, Refusal::NotInInventory) {
            let event = self
                .emit(
                    EventKind::Error,
                    format!(
                        "Twitch accepted the claim of {drop_name}, but it is not in the account's inventory: link the publisher account"
                    ),
                )
                .context(EventContext {
                    notice: Some(Notice::ClaimNotInInventory),
                    status: Some(UNCONFIRMED_CLAIM.to_owned()),
                    drop_name: Some(drop_name.to_owned()),
                    ..EventContext::drop(campaign_id, drop_id)
                });

            self.publish(event);
        }

        self.wait_for_claim_id(campaign_id, drop_id);
        self.give_claim_id_back(claim);
    }

    pub(super) fn record_claim(&mut self, campaign_id: &str, drop_id: &str, fresh: bool) {
        self.count_claim(campaign_id, drop_id, fresh);
        self.learn_link(campaign_id, drop_id, true);
    }

    // ! "Already claimed" on a repeated Drops reward names a period Twitch counted already: its next inventory says which.
    fn count_claim(&mut self, campaign_id: &str, drop_id: &str, fresh: bool) {
        let counted = fresh
            || self.quest_group(drop_id).is_some()
            || self
                .campaigns
                .get(campaign_id)
                .and_then(|c| c.drops.iter().find(|d| d.id == drop_id))
                .is_none_or(|d| d.repeat.is_none());

        if counted {
            self.note_claimed(drop_id);
            self.keep_claimed(campaign_id, drop_id);
        } else {
            self.read_inventory_for_claim();
        }

        if let Some(campaign) = self.campaigns.get_mut(campaign_id) {
            campaign.open_after(drop_id);
        }

        if let Some(drop) = self
            .campaigns
            .get_mut(campaign_id)
            .and_then(|c| c.drops.iter_mut().find(|d| d.id == drop_id))
        {
            if counted {
                close_period(drop);
            } else {
                drop.claimed = true;
                drop.instance_id = None;
            }

            if fresh {
                drop.current_minutes = drop.required_minutes;
            }
        }
    }

    fn keep_claimed(&mut self, campaign_id: &str, drop_id: &str) {
        let ends_at = self
            .campaigns
            .get(campaign_id)
            .filter(|campaign| campaign.kind != CampaignKind::Quest && !campaign.of_creator())
            .filter(|campaign| {
                campaign
                    .drops
                    .iter()
                    .any(|drop| drop.id == drop_id && drop.repeat.is_none())
            })
            .map(|campaign| campaign.ends_at);

        if let Some(ends_at) = ends_at {
            self.claims.keep_claimed(drop_id, ends_at);
        } else if !self.claims.kept.periods.contains_key(drop_id) {
            return;
        }

        self.store_kept_claims();
    }

    pub(super) fn tell_claimed(
        &mut self,
        campaign_id: &str,
        campaign_name: &str,
        drop_id: &str,
        drop_name: &str,
    ) {
        if self.creator_campaign(campaign_id) {
            self.creator_badge_obtained(campaign_id, drop_id);

            return;
        }

        self.stats.drops_claimed += 1;
        self.share_claim(campaign_id, drop_id, drop_name);

        let required = self
            .campaigns
            .get(campaign_id)
            .and_then(|c| c.drops.iter().find(|d| d.id == drop_id))
            .map(|d| d.required_minutes);
        let event = self
            .emit(
                EventKind::DropClaimed,
                format!("Claimed {drop_name} ({campaign_name})"),
            )
            .context(EventContext {
                required,
                ..EventContext::drop(campaign_id, drop_id)
            });

        self.publish(event);
        self.tell_finished(campaign_id, campaign_name);
    }

    // ! A channel's own badge is no Drop: it is never counted nor told as one.
    pub(super) fn creator_campaign(&self, campaign_id: &str) -> bool {
        self.campaigns
            .get(campaign_id)
            .is_some_and(Campaign::of_creator)
    }

    pub(super) fn tell_finished(&mut self, campaign_id: &str, campaign_name: &str) {
        let now = Timestamp::now();
        let finished = self
            .campaigns
            .get(campaign_id)
            .filter(|c| c.finished(now, &self.settings.ignored_drop_ids()))
            .map(|c| SiteEventDetail::CampaignFinished {
                campaign: CampaignEvent {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    game_name: Some(c.category.name.clone()),
                    drops_claimed: u32::try_from(c.drops.iter().filter(|d| d.claimed).count())
                        .unwrap_or(u32::MAX),
                },
            });

        if let Some(site) = finished.filter(|_| self.claims.finish(campaign_id)) {
            let event = self
                .emit(
                    EventKind::CampaignFinished,
                    format!("Finished {campaign_name}"),
                )
                .context(EventContext::campaign(campaign_id))
                .site(site);

            self.publish(event);
            self.look_up_again();
        }
    }

    pub(super) async fn claim_instance(&mut self, instance: &str) -> Result<CommandAnswer> {
        // ! While the inventory is refused, only a claim says whether the account is linked by now.
        let unlinked = !self.refused_inventory.refusing()
            && self.campaigns.values().any(|campaign| {
                !campaign.claims_delivered()
                    && campaign
                        .drops
                        .iter()
                        .any(|drop| drop.instance_id.as_deref() == Some(instance))
            });

        let target = self.campaigns.values().find_map(|campaign| {
            campaign
                .drops
                .iter()
                .find(|drop| drop.instance_id.as_deref() == Some(instance))
                .map(|drop| {
                    (
                        campaign.id.clone(),
                        campaign.name.clone(),
                        drop.id.clone(),
                        drop.name.clone(),
                    )
                })
        });

        let ids = target
            .as_ref()
            .map(|(campaign_id, _, drop_id, _)| (campaign_id.as_str(), drop_id.as_str()));

        if unlinked
            || ids.is_some_and(|(campaign_id, drop_id)| self.refused_for_link(campaign_id, drop_id))
        {
            return Err(not_linked());
        }

        match self.send_claim(ids, instance).await {
            Ok(
                outcome @ (ClaimOutcome::Claimed
                | ClaimOutcome::NotLinked
                | ClaimOutcome::AlreadyClaimed),
            ) => {
                let fresh = outcome != ClaimOutcome::AlreadyClaimed;

                self.read_inventory_for_claim();

                match target {
                    Some((campaign_id, campaign_name, drop_id, drop_name)) => {
                        if fresh {
                            match self.delivery(&campaign_id, &drop_id, &outcome).await {
                                Ok(Delivery::Reached) => {}
                                Ok(Delivery::NotLinked) => {
                                    self.push_snapshot();

                                    return Err(not_linked());
                                }
                                Ok(Delivery::Awaited) => {
                                    let claim = self.unchecked(
                                        campaign_id,
                                        campaign_name,
                                        drop_id.clone(),
                                        drop_name,
                                        true,
                                    );

                                    self.check_later(claim);
                                    self.settle_by_campaign().await;
                                    self.push_snapshot();

                                    return Ok(CommandAnswer {
                                        pending: self
                                            .unchecked_claims
                                            .iter()
                                            .any(|claim| claim.is_of(&drop_id)),
                                    });
                                }
                                Err(error) => {
                                    self.session_refused().await;
                                    self.push_snapshot();

                                    return Err(error);
                                }
                            }
                        }

                        self.record_claim(&campaign_id, &drop_id, fresh);

                        // ! A channel's badge is told once obtained, wherever it was claimed.
                        if fresh || self.creator_campaign(&campaign_id) {
                            self.tell_claimed(&campaign_id, &campaign_name, &drop_id, &drop_name);
                        }
                    }
                    None if fresh => {
                        self.stats.drops_claimed += 1;

                        let event = self.emit(EventKind::DropClaimed, "Drop claimed");

                        self.publish(event);
                    }
                    None => {}
                }
            }
            Ok(ClaimOutcome::Refused(status)) => {
                let context = match target {
                    Some((campaign_id, _, drop_id, drop_name)) => EventContext {
                        drop_name: Some(drop_name),
                        ..EventContext::drop(campaign_id, drop_id)
                    },
                    None => EventContext::default(),
                };
                let event = self
                    .emit(
                        EventKind::Error,
                        format!("Twitch refused the claim ({status})"),
                    )
                    .context(EventContext {
                        status: Some(status.clone()),
                        ..context
                    });

                self.publish(event);
                self.push_snapshot();

                return Err(Error::ClaimRefused(status));
            }
            Err(error) => {
                match &error {
                    Error::Unauthorized => self.session_refused().await,
                    other => self.set_problem(other.code()),
                }

                self.push_snapshot();

                return Err(error);
            }
        }

        self.push_snapshot();

        Ok(CommandAnswer::default())
    }

    // ! `points` is what Twitch announced the chest gives, when it said.
    pub(super) async fn claim_bonus(
        &mut self,
        channel_id: &str,
        claim_id: &str,
        points: Option<i64>,
    ) {
        let login = match self.watch_settings(channel_id) {
            Some(watch) if watch.claim_bonus => watch.login,
            Some(_) => return,
            None => match self.bonus_chest_channel(channel_id) {
                Some(channel) => channel.login.clone(),
                None => return,
            },
        };

        if self
            .bonus_claims
            .get(channel_id)
            .is_some_and(|claimed| claimed == claim_id)
        {
            return;
        }

        self.bonus_claims
            .insert(channel_id.to_owned(), claim_id.to_owned());
        // ! Twitch's `points-earned` message with reason `CLAIM` is the
        // single source for this chest's earned points; only the balance
        // (for the curve) comes from the claim mutation itself.
        match self.client.claim_bonus(channel_id, claim_id).await {
            Ok(balance) => {
                self.stats.bonuses_claimed += 1;

                let name = self.channel_name(&login);

                if let Some(state) = self.streamer_points.get_mut(&login) {
                    if let Some(balance) = balance {
                        state.balance = balance;
                        state.balance_unknown = false;
                    }

                    state.last_bonus_at = Some(Timestamp::now());
                }

                let event = self
                    .emit(
                        EventKind::BonusClaimed,
                        format!("Bonus chest claimed on {name}"),
                    )
                    .context(EventContext {
                        balance,
                        chest_points: points,
                        ..EventContext::channel(&login)
                    });

                self.publish(event);
            }
            Err(Error::Gql { code, .. }) if BONUS_GONE.contains(&code.as_str()) => {
                tracing::debug!(account = %self.login, channel = %login, %code, "bonus chest already gone");
            }
            // ! Any other permanent refusal (`FORBIDDEN`, ...): keep the
            // marker the same way, or this claim is retried every points
            // interval forever instead of once.
            Err(error) if !twitch::transient(&error) => {
                tracing::debug!(account = %self.login, channel = %login, %error, "bonus chest claim refused for good, not retried");
            }
            Err(error) => {
                self.bonus_claims.remove(channel_id);
                self.handle_error(error).await;
            }
        }
    }

    pub(super) fn streamer_login(&self, channel_id: &str) -> Option<String> {
        self.streamer_channels
            .values()
            .find(|channel| channel.id == channel_id)
            .map(|channel| channel.login.clone())
    }

    // ! Any channel the account follows in its list, watches, or watched this session.
    pub(super) fn channel_login(&self, channel_id: &str) -> Option<String> {
        self.streamer_login(channel_id)
            .or_else(|| {
                self.slots
                    .iter()
                    .find(|slot| slot.channel.id == channel_id)
                    .map(|slot| slot.channel.login.clone())
            })
            .or_else(|| self.watched_logins.get(channel_id).cloned())
    }
}
