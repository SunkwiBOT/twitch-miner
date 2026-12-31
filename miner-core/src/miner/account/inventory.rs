use super::publisher_links::{link_key, LinkKey};
use super::*;
use crate::badges::GlobalBadge;
use crate::domain::{Benefit, Evolution};
use crate::twitch::drops::Inventory;
use crate::twitch::quests::QuestsRead;

pub(super) struct Held<'a> {
    pub user_id: &'a str,
    pub quests: &'a [Quest],
    pub badges: &'a [GlobalBadge],
    pub owned: &'a OwnedBadges,
    pub campaigns: &'a HashMap<String, Campaign>,
    pub claims: &'a ClaimRegistry,
}

// ! Longest a pass waits for the creator badges alone, the inventory failing: the watched streams
// owe Twitch a minute every minute.
const CREATORS_ALONE_MAX: Duration = Duration::from_secs(5);
const QUESTS_BESIDE_MAX: Duration = Duration::from_secs(10);

pub(super) struct Merged {
    pub campaigns: HashMap<String, Campaign>,
    // ! Listed as claimed, or gone from the list as its reward's count rose.
    pub granted: HashSet<String>,
    pub drop_dates: HashMap<String, Timestamp>,
    pub awards: HashMap<String, Award>,
    pub kept: KeptClaims,
}

pub(crate) fn kept_claims_key(account_id: &str) -> String {
    format!("kept_claims:{account_id}")
}

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) async fn refresh_inventory(&mut self) -> Result<Option<Error>> {
        self.refresh_inventory_with(self.settings.farm.masters.badges)
            .await
    }

    // ! `Ok` carries the quests read's failure: the inventory is applied without them. Quests
    // and the badge collection are read for an account farming badges and for a read asked by
    // hand: left unread, the quests it knew count as not read this pass.
    pub(super) async fn refresh_inventory_with(
        &mut self,
        quests_asked: bool,
    ) -> Result<Option<Error>> {
        let read = match self
            .client
            .inventory(self.refused_inventory.refusing())
            .await
        {
            Ok(inventory) if inventory.partial => self.read_by_campaign(inventory).await,
            read => {
                if read.is_ok() {
                    if let Some(lasted) = self.refused_inventory.answered_whole() {
                        self.tell_refusal_over(lasted);
                    }

                    self.forget_links();
                }

                read
            }
        };
        let mut inventory = match read {
            Ok(inventory) => inventory,
            Err(Error::Unauthorized) => return Err(Error::Unauthorized),
            Err(error) => {
                self.stand_on_last_read().await;

                if twitch::busy(&error) {
                    self.begin_refusal();
                }

                self.read_beside(&error, quests_asked).await?;

                return Err(error);
            }
        };
        let names = std::mem::take(&mut inventory.names);
        let quests_failed = if quests_asked {
            self.read_quests().await?
        } else {
            None
        };

        let creators_asked_at = tokio::time::Instant::now();

        self.follow_creator_progress().await?;

        let checked = self.checked_claims(&inventory);

        // ! Twitch's list can go back to an older state: what it once said claimed stays so.
        self.claims.drops.extend(
            inventory
                .campaigns
                .iter()
                .flat_map(|campaign| &campaign.drops)
                .filter(|drop| drop.claimed && drop.repeat.is_none())
                .map(|drop| drop.id.clone()),
        );

        let mut catalog = self.context.catalog.read().await.campaigns.clone();

        catalog.retain(|campaign| self.refused_inventory.known(campaign));

        let badges = self.context.badges.read().await;
        self.context
            .box_arts
            .remember_categories(badges.categories());
        let merged = merge_inventory(
            catalog,
            inventory,
            &Held {
                user_id: &self.id,
                quests: &self.quests,
                badges: &badges.badges,
                owned: &OwnedBadges::new(&self.owned_badges),
                campaigns: &self.campaigns,
                claims: &self.claims,
            },
            Timestamp::now(),
        );

        drop(badges);

        let mut campaigns = merged.campaigns;

        self.refused_inventory.links.tell(campaigns.values_mut());
        self.badge_dates = award_dates(
            &self.owned_badges,
            campaigns.values(),
            &merged.awards,
            &names,
        );

        if self.claims.kept != merged.kept {
            self.claims.kept = merged.kept;
            self.refused_inventory.keep_again();
            self.store_kept_claims();
        }

        self.drop_dates = merged.drop_dates;
        self.claims
            .settle_quest_windows(&self.quests, &mut campaigns);
        campaigns.extend(
            self.creator_campaigns()
                .into_iter()
                .map(|campaign| (campaign.id.clone(), campaign)),
        );

        let now = Timestamp::now();
        let excluded = &self.settings.ignored_drop_ids();
        // ! A real category id only: quests carry an empty `game.id` and
        // never count as siblings of one another.
        let lifted_categories: HashSet<String> = campaigns
            .values()
            .filter(|campaign| !campaign.category.id.is_empty())
            .filter(|campaign| campaign.finished(now, excluded))
            .filter(|campaign| {
                self.campaigns
                    .get(&campaign.id)
                    .is_none_or(|previous| !previous.finished(now, excluded))
            })
            .map(|campaign| campaign.category.id.clone())
            .collect();

        let classic_progress = classic_progress(&self.campaigns, &campaigns);
        // ! The inventory read can be the only one telling a credited minute.
        let watch_credited = self.drops_watch().is_some_and(|(campaign_id, _)| {
            self.campaigns
                .get(&campaign_id)
                .zip(campaigns.get(&campaign_id))
                .is_some_and(|(previous, next)| credited(previous, next))
        });

        let granted = self.granted_drops(&merged.granted, &checked);

        self.campaigns = campaigns;
        self.context
            .box_arts
            .remember_categories(self.campaigns.values().flat_map(Campaign::played));
        self.context
            .box_arts
            .fill_categories(self.campaigns.values_mut().flat_map(|campaign| {
                std::iter::once(&mut campaign.category).chain(&mut campaign.categories)
            }));

        if watch_credited {
            self.drop_credit_at = Timestamp::now();
        }

        let mut unread: HashSet<String> = if quests_asked && quests_failed.is_none() {
            self.quests_left_out.clone()
        } else {
            self.quests.iter().map(|quest| quest.id.clone()).collect()
        };

        unread.extend(self.creators.untold_since(creators_asked_at));
        unread.extend(self.refused_inventory.unanswered().iter().cloned());

        let mut newly_set_aside_classic: Vec<(String, String)> = Vec::new();

        for (campaign_id, drop_id, retry_at, notify) in setaside::observe_all(
            &mut self.set_aside,
            &self.campaigns,
            excluded,
            &self.settings.farm.reward_priority(),
            &unread,
            &lifted_categories,
            now,
        ) {
            self.set_aside_campaign(&campaign_id, &drop_id, retry_at, notify);

            // ! Only a watch that never earned a minute, with no other watched
            // channel taking the credit, says the account itself is held.
            if let Some(entry) = classic_only(&self.campaigns, &campaign_id) {
                if !self.stall_explained.contains(&campaign_id) {
                    newly_set_aside_classic.push(entry);
                }
            }
        }

        match self
            .drops_hold
            .observe(&newly_set_aside_classic, classic_progress)
        {
            Some(drops_hold::HoldChange::Flagged) => tracing::warn!(
                account = %self.login,
                campaigns = %self.drops_hold.campaign_names().join(", "),
                "Twitch is not crediting this account's Drops minutes",
            ),
            Some(drops_hold::HoldChange::Cleared) => {
                tracing::info!(account = %self.login, "Twitch is crediting this account's Drops again")
            }
            None => {}
        }

        self.settle_checked_claims(checked);

        for (campaign_id, drop_id) in granted {
            self.drop_granted(&campaign_id, &drop_id);
        }

        Ok(quests_failed)
    }

    // ! `Ok` carries what kept the quests and the badge collection unread: what was known stands.
    async fn read_quests(&mut self) -> Result<Option<Error>> {
        let listed: Vec<String> = self
            .context
            .rewards
            .read()
            .await
            .quests
            .iter()
            .filter(|quest| quest.active_at(Timestamp::now()))
            .map(|quest| quest.id.clone())
            .collect();

        match self.client.quests(&listed).await {
            Ok(read) => {
                self.apply_quests(read).await;

                Ok(None)
            }
            Err(Error::Unauthorized) => Err(Error::Unauthorized),
            Err(error) => {
                self.tell_quests_unread(&error);

                Ok(Some(error))
            }
        }
    }

    async fn apply_quests(&mut self, mut read: QuestsRead) {
        self.take_listed(&mut read).await;
        read.keep_known(&self.quests);

        for (campaign_id, drop_id) in self.granted_quests(&read.quests) {
            self.drop_granted(&campaign_id, &drop_id);
        }

        {
            let badges = self.context.badges.read().await;
            let owned = OwnedBadges::new(&read.owned);

            for quest in &mut read.quests {
                quest.attach_badges(&badges.badges, &owned);
                quest.keep_chests_held(&self.quests);
            }
        }

        let now = Timestamp::now();

        self.lane_refused.retain(|_, until| *until > now);

        // ! A lane equipped since, on Twitch, is no longer refused.
        for lane in read
            .quests
            .iter_mut()
            .flat_map(|quest| &mut quest.groups)
            .filter_map(|group| group.lane.as_mut())
        {
            lane.refused = !lane.equipped && self.lane_refused.contains_key(&lane.lane);
        }

        self.context
            .box_arts
            .remember_categories(read.quests.iter().flat_map(|quest| {
                quest
                    .category
                    .iter()
                    .chain(quest.groups.iter().flat_map(|group| &group.categories))
            }));
        self.quests_at = Some(tokio::time::Instant::now());
        self.quests_unread = 0;
        self.quests_unread_told = false;
        self.quests_left_out = std::mem::take(&mut read.progress.unread);

        if read.progress.by_campaign && !self.quests_by_campaign_told {
            tracing::info!(
                account = %self.login,
                "Twitch does not give the progress of all the quests at once: it is read one campaign at a time",
            );
        }

        self.quests_by_campaign_told = read.progress.by_campaign;

        let first = self.badges_read_at.is_none();
        let before = std::mem::replace(&mut self.quests, read.quests);
        let owned_before = std::mem::replace(&mut self.owned_badges, read.owned);

        self.selected_badge = read.selected;
        self.badges_read_at = Some(Timestamp::now());
        self.tell_out_of_reach();
        self.refresh_daily_goals().await;

        if !first {
            self.tell_badges_obtained(&owned_before);
            self.tell_quest_progress(&before);
        }
    }

    fn tell_quests_unread(&mut self, error: &Error) {
        self.quests_unread += 1;

        // ! One failed read may be a passing hiccup, which the next one clears; from the
        // second on, no quest is farmed and the user has to know why.
        if self.quests_unread_told {
            tracing::debug!(account = %self.login, %error, "quests and badges not read");
        } else if twitch::transient(error) && self.quests_unread == 1 {
            tracing::info!(
                account = %self.login,
                %error,
                "Twitch did not give the quests and badges: read again in {} minutes",
                INVENTORY_INTERVAL.as_secs() / 60,
            );
        } else {
            self.quests_unread_told = true;

            tracing::warn!(account = %self.login, %error, "quests and the badge collection not read");
        }
    }

    async fn take_listed(&mut self, read: &mut QuestsRead) {
        let rewards = self.context.rewards.read().await;
        let given = read.quests.iter().filter(|quest| !quest.sitewide).count();
        let counts = (rewards.quests.len(), given);

        read.take_listed(&rewards.quests, Timestamp::now());

        if counts != (0, 0) && self.rewards_told.replace(counts) != Some(counts) {
            tracing::info!(
                account = %self.login,
                listed = counts.0,
                given = counts.1,
                "reward campaigns of one category: in the public list, in Twitch's answer to the account",
            );
        }
    }

    // ! The Drops this account farmed that Twitch gave without a claim of the miner, a badge say.
    // One it could claim before was claimed by its user on Twitch: they know.
    fn granted_drops(
        &self,
        given: &HashSet<String>,
        checked: &[(claims::UncheckedClaim, bool)],
    ) -> Vec<(String, String)> {
        self.campaigns
            .values()
            .filter(|campaign| {
                campaign.kind == CampaignKind::Drops
                    && campaign.in_inventory
                    && self.campaign_channels.contains_key(&campaign.id)
            })
            .flat_map(|campaign| campaign.drops.iter().map(move |drop| (campaign, drop)))
            .filter(|(_, before)| {
                given.contains(&before.id)
                    && before.repeat.is_none()
                    && !before.claimed
                    && (before.instance_id.is_none() || self.claims.undelivered(&before.id))
                    && !checked.iter().any(|(claim, _)| claim.is_of(&before.id))
            })
            .map(|(campaign, drop)| (campaign.id.clone(), drop.id.clone()))
            .collect()
    }

    // ! The same for the rewards of one category, told by the quests alone. A badge is told by the
    // collection.
    fn granted_quests(&self, read: &[Quest]) -> Vec<(String, String)> {
        self.quests
            .iter()
            .filter(|quest| !quest.sitewide && self.campaign_channels.contains_key(&quest.id))
            .flat_map(|quest| {
                let groups = read
                    .iter()
                    .find(|next| next.id == quest.id)
                    .map_or(&[][..], |next| &next.groups);

                quest.groups.iter().filter_map(move |before| {
                    let after = groups.iter().find(|group| group.id == before.id)?;

                    (after.status == QuestStatus::Claimed).then_some((quest, before, after))
                })
            })
            .filter(|(_, before, after)| {
                before.repeat.is_none()
                    && before.open()
                    && (before.status != QuestStatus::Claimable
                        || self.claims.undelivered(&before.id))
                    && after.rewards.iter().all(|reward| reward.badges.is_empty())
            })
            .map(|(quest, before, _)| (quest.id.clone(), before.id.clone()))
            .collect()
    }

    pub(super) fn store_kept_claims(&self) {
        let stored = serde_json::to_string(&self.claims.kept)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&kept_claims_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the claimed Drops could not be stored");
        }
    }

    // ! Quests and creator badges tell their progress on their own: an inventory Twitch fails to give,
    // for hours at times, or for good on an account with hundreds of campaigns begun, neither hides
    // that one is obtained nor lets one to claim run out, and one Twitch never credits gives its place
    // up as ever. Bounded, for the pass to go on in time for the next minute; not asked at all while
    // Twitch is out of reach. Dropping a read halfway changes nothing: it is applied whole once
    // answered.
    async fn read_beside(&mut self, inventory: &Error, quests_asked: bool) -> Result<()> {
        if matches!(inventory, Error::Transport(_)) {
            return Ok(());
        }

        let asked_at = tokio::time::Instant::now();
        // ! Half the interval: the tries of a failing inventory are as far apart as one.
        let quests_due = self
            .quests_at
            .is_none_or(|at| asked_at.duration_since(at) >= INVENTORY_INTERVAL / 2);
        let mut quests_read = false;

        if quests_asked && quests_due {
            match tokio::time::timeout(QUESTS_BESIDE_MAX, self.read_quests()).await {
                Ok(read) => quests_read = read?.is_none(),
                Err(_) => self.tell_quests_unread(&Error::Transport(NetworkErrorKind::Timeout)),
            }

            if quests_read {
                self.join_quests();
            }
        }

        match tokio::time::timeout(CREATORS_ALONE_MAX, self.follow_creator_progress()).await {
            Ok(read) => read?,
            Err(_) => {
                tracing::debug!(account = %self.login, "the progress of the creator badges took too long");
            }
        }

        self.join_creators();

        let mut unread: HashSet<String> = self
            .campaigns
            .values()
            .filter(|campaign| {
                !campaign.of_creator()
                    && !(quests_read
                        && campaign.kind == CampaignKind::Quest
                        && !self.quests_left_out.contains(&campaign.id))
            })
            .map(|campaign| campaign.id.clone())
            .collect();

        unread.extend(self.creators.untold_since(asked_at));

        for (campaign_id, drop_id, retry_at, notify) in setaside::observe_all(
            &mut self.set_aside,
            &self.campaigns,
            &self.settings.ignored_drop_ids(),
            &self.settings.farm.reward_priority(),
            &unread,
            &HashSet::new(),
            Timestamp::now(),
        ) {
            self.set_aside_campaign(&campaign_id, &drop_id, retry_at, notify);
        }

        Ok(())
    }

    // ! The quests just read take the place of those the campaigns hold, the others left alone.
    fn join_quests(&mut self) {
        let now = Timestamp::now();
        let owned = OwnedBadges::new(&self.owned_badges);
        let mut quests = quest_campaigns(&self.quests, &self.id, now);

        for campaign in quests.values_mut() {
            mark_owned(campaign, &owned);
        }

        self.claims.settle_quest_windows(&self.quests, &mut quests);

        let watch_credited = self.drops_watch().is_some_and(|(campaign_id, _)| {
            self.campaigns
                .get(&campaign_id)
                .zip(quests.get(&campaign_id))
                .is_some_and(|(previous, next)| credited(previous, next))
        });

        if watch_credited {
            self.drop_credit_at = now;
        }

        self.campaigns
            .retain(|_, campaign| campaign.kind != CampaignKind::Quest);
        self.campaigns.extend(quests);
    }

    async fn follow_creator_progress(&mut self) -> Result<()> {
        let asked_at = tokio::time::Instant::now();

        match self.read_creator_progress().await {
            Err(Error::Unauthorized) => Err(Error::Unauthorized),
            Err(error) => {
                tracing::debug!(account = %self.login, %error, "the progress of the creator badges was not read");

                Ok(())
            }
            Ok(()) => {
                self.settle_creator_claims(asked_at);

                Ok(())
            }
        }
    }

    // ! An account farming neither side reads no inventory, yet knows its campaigns from the
    // catalogue: a channel streaming one ignored on the channel points side stays paused. What an
    // inventory read gave (one asked by hand, or the last before both sides went off) stays as read:
    // its claimable rewards, repeating progress, link state and the campaigns only it knew.
    pub(super) async fn campaigns_from_catalog(&mut self) {
        let catalog = self.context.catalog.read().await.campaigns.clone();
        let badges = self.context.badges.read().await;
        let merged = merge_inventory(
            catalog,
            Inventory::default(),
            &Held {
                user_id: &self.id,
                quests: &self.quests,
                badges: &badges.badges,
                owned: &OwnedBadges::new(&self.owned_badges),
                campaigns: &self.campaigns,
                claims: &self.claims,
            },
            Timestamp::now(),
        );

        drop(badges);

        let mut campaigns = merged.campaigns;

        campaigns.extend(
            std::mem::take(&mut self.campaigns)
                .into_iter()
                .filter(|(_, campaign)| campaign.in_inventory),
        );
        self.campaigns = campaigns;
    }

    // ! Twitch sends no live progress for a quest: each inventory read writes the groups that moved.
    pub(super) fn tell_quest_progress(&mut self, before: &[Quest]) {
        struct Moved {
            quest_id: String,
            group_id: String,
            text: String,
            previous: Option<u32>,
            current: u32,
            required: u32,
        }

        let now = Timestamp::now();
        let seen: HashMap<&str, (u32, QuestStatus)> = before
            .iter()
            .flat_map(|quest| &quest.groups)
            .map(|group| (group.id.as_str(), (group.current_minutes, group.status)))
            .collect();
        let moved: Vec<Moved> = self
            .quests
            .iter()
            .filter(|quest| quest.mined_at(now))
            .flat_map(|quest| quest.groups.iter().map(move |group| (quest, group)))
            .filter(|(_, group)| {
                matches!(
                    group.status,
                    QuestStatus::InProgress | QuestStatus::Claimable
                ) && seen.get(group.id.as_str()) != Some(&(group.current_minutes, group.status))
            })
            .map(|(quest, group)| {
                let (current, required) = (group.current_minutes, group.required_minutes);
                let mut text = format!("{}: {current}/{required} min", group.label());

                if let Some(repeat) = group.repeat {
                    text.push_str(&format!(
                        ", period {}/{}",
                        (group.grant_count + 1).min(repeat.times),
                        repeat.times
                    ));
                }

                text.push_str(&format!(" ({})", quest.name));

                if let Some(at) = group.waiting_until(now) {
                    text.push_str(&format!(
                        ", next window at {} UTC",
                        at.strftime("%Y-%m-%d %H:%M")
                    ));
                }

                Moved {
                    quest_id: quest.id.clone(),
                    group_id: group.id.clone(),
                    text,
                    previous: seen.get(group.id.as_str()).map(|(minutes, _)| *minutes),
                    current,
                    required,
                }
            })
            .collect();

        for moved in moved {
            let event = self
                .emit(EventKind::DropProgress, moved.text)
                .context(EventContext {
                    current: Some(moved.current),
                    previous_minutes: moved.previous,
                    required: Some(moved.required),
                    ..EventContext::drop(&moved.quest_id, &moved.group_id)
                });

            self.publish(event);
        }
    }

    // ! The queue leaves an evolution out of reach, or the opening of a chest the account does not
    // hold, aside silently: why is logged once per group, and again only once it was reachable in
    // between.
    fn tell_out_of_reach(&mut self) {
        let now = Timestamp::now();
        let owned = OwnedBadges::new(&self.owned_badges);
        let mut locked: Vec<(String, String)> = Vec::new();

        for quest in self.quests.iter().filter(|quest| quest.mined_at(now)) {
            if self.settings.badges.evolutions {
                for (badge, evolution) in quest.locked_evolutions(&owned) {
                    locked.push((badge.key(), locked_evolution_text(quest, badge, evolution)));
                }
            }

            for group in quest
                .unheld_chests()
                .filter(|group| !owns_all(&owned, group))
            {
                locked.push((group.id.clone(), unheld_chest_text(quest, group)));
            }
        }

        self.out_of_reach_told
            .retain(|key| locked.iter().any(|(locked, _)| locked == key));

        for (key, text) in locked {
            if self.out_of_reach_told.insert(key) {
                tracing::info!(account = %self.login, "{text}");
            }
        }
    }

    pub(super) fn quest_group(&self, group_id: &str) -> Option<&QuestGroup> {
        self.quests
            .iter()
            .flat_map(|quest| &quest.groups)
            .find(|group| group.id == group_id)
    }

    pub(super) fn note_claimed(&mut self, drop_id: &str) {
        let quest_grant = self.quest_group(drop_id).map(|group| group.grant_count);
        let periods_done = self
            .campaigns
            .values()
            .flat_map(|c| &c.drops)
            .find(|d| d.id == drop_id && d.repeat.is_some())
            .map(|drop| drop.periods_done);

        self.claims
            .note_claimed(drop_id, quest_grant, periods_done, Timestamp::now());
    }
}

fn locked_evolution_text(quest: &Quest, badge: &BadgeRef, evolution: &Evolution) -> String {
    let reason = match &evolution.from {
        Some(from) => format!(
            "it evolves from the {} badge, which this account does not own",
            from.title
        ),
        None => "the badge list does not name the badge it evolves from".to_owned(),
    };

    format!("{} ({}) is not farmed: {reason}", badge.title, quest.name)
}

fn owns_all(owned: &OwnedBadges, group: &QuestGroup) -> bool {
    let mut badges = group
        .rewards
        .iter()
        .flat_map(|reward| &reward.badges)
        .peekable();

    badges.peek().is_some() && badges.all(|badge| owned.has_key(&badge.key()))
}

fn unheld_chest_text(quest: &Quest, group: &QuestGroup) -> String {
    let chest = group
        .rewards
        .iter()
        .map(|reward| reward.name.as_str())
        .find(|name| !name.is_empty())
        .unwrap_or("a chest");

    format!(
        "{} ({}) is not farmed: it opens {chest}, which this account does not hold (Twitch gives it elsewhere, for a subscription say)",
        group.label(),
        quest.name
    )
}

// ! Whether any classic Drops campaign's current minutes moved
// forward since the previous inventory read: the only thing that clears
// `DropsHold` once it was raised. A Quest or a channel's own event never counts, even one
// progressing normally: its minutes are tracked and credited differently.
fn classic_progress(old: &HashMap<String, Campaign>, new: &HashMap<String, Campaign>) -> bool {
    new.values().any(|next| {
        next.kind == CampaignKind::Drops
            && old
                .get(&next.id)
                .is_some_and(|previous| credited(previous, next))
    })
}

// ! Whether a drop of the campaign gained a minute between two inventory reads.
fn credited(previous: &Campaign, next: &Campaign) -> bool {
    next.drops.iter().any(|drop| {
        previous
            .drops
            .iter()
            .find(|p| p.id == drop.id)
            .is_some_and(|p| drop.current_minutes > p.current_minutes)
    })
}

// ! `DropsHold` only ever watches classic Drops campaigns: a Quest campaign
// set aside (its badges and channel points work through a different path)
// never feeds it.
fn classic_only(
    campaigns: &HashMap<String, Campaign>,
    campaign_id: &str,
) -> Option<(String, String)> {
    campaigns
        .get(campaign_id)
        .filter(|c| c.kind == CampaignKind::Drops)
        .map(|c| (campaign_id.to_owned(), c.name.clone()))
}

fn quest_campaigns(quests: &[Quest], user_id: &str, now: Timestamp) -> HashMap<String, Campaign> {
    quests
        .iter()
        .filter(|quest| quest.mined_at(now))
        .filter_map(|quest| quest.to_campaign(user_id, now))
        .map(|campaign| (campaign.id.clone(), campaign))
        .collect()
}

pub(super) fn merge_inventory(
    catalog: Vec<Campaign>,
    inventory: Inventory,
    held: &Held,
    now: Timestamp,
) -> Merged {
    let mut merged: HashMap<String, Campaign> = catalog
        .into_iter()
        .map(|campaign| (campaign.id.clone(), campaign))
        .collect();
    let from_inventory: HashSet<String> = inventory
        .campaigns
        .iter()
        .flat_map(|c| c.drops.iter().map(|d| d.id.clone()))
        .collect();
    let partial = inventory.partial;
    // ! Missing from a list Twitch refused, a campaign under way still is.
    let untold: Vec<Campaign> = held
        .campaigns
        .values()
        .filter(|campaign| {
            partial
                && campaign.kind == CampaignKind::Drops
                && campaign.in_inventory
                && campaign.ends_at > now
                && !inventory
                    .campaigns
                    .iter()
                    .any(|told| told.id == campaign.id)
        })
        .cloned()
        .collect();

    for campaign in inventory.campaigns.into_iter().chain(untold) {
        match merged.get_mut(&campaign.id) {
            Some(existing) => {
                existing.linked = campaign.linked.or(existing.linked);
                existing.in_inventory = true;

                if !campaign.needs_link {
                    existing.needs_link = false;
                    existing.link_url = None;
                } else if existing.link_url.is_none() {
                    existing.link_url = campaign.link_url.clone();
                }

                for drop in &campaign.drops {
                    if let Some(target) = existing.drops.iter_mut().find(|d| d.id == drop.id) {
                        if target.repeat.is_some() {
                            target.current_minutes = drop.current_minutes;
                            target.claimed = drop.claimed;
                            target.periods_done = drop.periods_done;
                            target.next_period_at = drop.next_period_at;
                        } else {
                            target.current_minutes =
                                target.current_minutes.max(drop.current_minutes);
                            target.claimed = target.claimed || drop.claimed;
                        }

                        target.event_triggered = target.event_triggered || drop.event_triggered;
                        target.current_subs = target.current_subs.max(drop.current_subs);
                        target.instance_id =
                            drop.instance_id.clone().or(target.instance_id.clone());
                        target.preconditions_met =
                            drop.preconditions_met.or(target.preconditions_met);
                    } else {
                        existing.drops.push(drop.clone());
                    }
                }

                if existing.allowed_channels.is_empty() {
                    existing.allowed_channels = campaign.allowed_channels.clone();
                }
            }
            None => {
                merged.insert(campaign.id.clone(), campaign);
            }
        }
    }

    merged.extend(quest_campaigns(held.quests, held.user_id, now));

    for campaign in merged.values_mut() {
        if campaign.kind != CampaignKind::Quest {
            attach_badges(campaign, held.badges);
        }

        mark_owned(campaign, held.owned);
    }

    let mut claimed_periods: HashMap<String, Award> = HashMap::new();
    let mut drop_dates: HashMap<String, Timestamp> = HashMap::new();
    for campaign in merged
        .values_mut()
        .filter(|c| c.kind != CampaignKind::Quest)
    {
        for drop in &mut campaign.drops {
            let awarded = awards_in_window(drop, &inventory.awards);
            let every_benefit = every_benefit_awarded(drop, &awarded);

            if let Some(repeat) = drop.repeat {
                let award = every_benefit
                    .then(|| awarded.iter().min_by_key(|award| award.count).copied())
                    .flatten()
                    .map(|award| periods_held(drop, repeat, *award));
                let claimed = held
                    .claims
                    .kept
                    .periods
                    .get(&drop.id)
                    .filter(|claimed| award.is_none_or(|award| award.count < claimed.count));

                if let Some(claimed) = claimed {
                    claimed_periods.insert(drop.id.clone(), *claimed);
                }

                settle_period(drop, award.as_ref(), claimed, now);
            }
        }
    }

    for (id, previous) in held.campaigns {
        if let Some(next) = merged.get_mut(id).filter(|c| c.kind != CampaignKind::Quest) {
            // ! An answer without the link state keeps the last one Twitch gave: it decides whether a claim is worth sending.
            if previous.in_inventory {
                next.linked = next.linked.or(previous.linked);
            }

            for drop in next.drops.iter_mut().filter(|d| d.repeat.is_none()) {
                if let Some(old) = previous.drops.iter().find(|d| d.id == drop.id) {
                    drop.current_minutes = drop.current_minutes.max(old.current_minutes);
                }
            }
        }
    }

    // ! The link is per game account: a campaign never started takes the state of another of its game.
    // In a `partial` read, one under way takes it too: only from a campaign with the same page to
    // link it.
    let account = |campaign: &Campaign| {
        let (category, link_url) = link_key(campaign);

        (category, link_url.filter(|_| partial))
    };
    let mut linked_games: HashMap<LinkKey, bool> = HashMap::new();

    for campaign in merged.values().filter(|c| c.kind != CampaignKind::Quest) {
        if let Some(linked) = campaign.linked.filter(|_| !campaign.category.id.is_empty()) {
            *linked_games.entry(account(campaign)).or_default() |= linked;
        }
    }

    for campaign in merged
        .values_mut()
        .filter(|c| c.kind != CampaignKind::Quest && c.linked.is_none() && c.needs_link)
    {
        campaign.linked = linked_games.get(&account(campaign)).copied();
    }

    let (mut kept, granted) = settle_claims(
        &mut merged,
        &from_inventory,
        partial,
        &inventory.awards,
        held,
        now,
    );

    kept.periods = claimed_periods;

    for campaign in merged.values().filter(|c| c.kind != CampaignKind::Quest) {
        for drop in campaign.drops.iter().filter(|d| d.claimed) {
            let awarded = awards_in_window(drop, &inventory.awards);

            if every_benefit_awarded(drop, &awarded) {
                if let Some(at) = awarded.iter().map(|award| award.at).max() {
                    drop_dates.insert(drop.id.clone(), at);
                }
            }
        }
    }

    Merged {
        campaigns: merged,
        granted,
        drop_dates,
        awards: inventory.awards,
        kept,
    }
}

// ! Which Drops the account holds. Twitch's list decides for those it names, a claim made here
// aside (the list can be late). For the others, and for all of a `partial` read: what was claimed
// before, then the awards. An award names a reward, which Twitch gives again and again, in any
// campaign: only its count rising since the last read tells of a claim, and of one Drop only when no
// other can be the one.
fn settle_claims(
    campaigns: &mut HashMap<String, Campaign>,
    listed: &HashSet<String>,
    partial: bool,
    awards: &HashMap<String, Award>,
    held: &Held,
    now: Timestamp,
) -> (KeptClaims, HashSet<String>) {
    let claims = held.claims;
    let before = |benefit: &Benefit| claims.kept.awards_of(&benefit.id);
    let mut granted = HashSet::new();
    let mut rewards: HashMap<String, RewardRead> = HashMap::new();

    for campaign in campaigns
        .values_mut()
        .filter(|c| c.kind != CampaignKind::Quest)
    {
        let known = held.campaigns.get(&campaign.id).filter(|c| c.in_inventory);

        for drop in &mut campaign.drops {
            let kept = claims.was_claimed(&drop.id);
            let told_now = drop.claimed && !kept;

            if drop.claimed {
                granted.insert(drop.id.clone());
            }

            if drop.repeat.is_none() {
                drop.claimed |= claims.drops.contains(&drop.id)
                    || (kept && (partial || !listed.contains(&drop.id)));
            }

            let left = !drop.claimed && !listed.contains(&drop.id) && was_open(known, drop);

            for benefit in &drop.benefits {
                let read = rewards
                    .entry(benefit.id.clone())
                    .or_insert_with(|| RewardRead {
                        risen: awards
                            .get(&benefit.id)
                            .map_or(0, |award| award.count.saturating_sub(before(benefit))),
                        ..RewardRead::default()
                    });

                read.givers += 1;
                read.told += u32::from(told_now);
                read.left += u32::from(left);
            }
        }
    }

    for campaign in campaigns
        .values_mut()
        .filter(|c| c.kind != CampaignKind::Quest)
    {
        let known = held.campaigns.get(&campaign.id).filter(|c| c.in_inventory);

        for drop in campaign
            .drops
            .iter_mut()
            .filter(|drop| drop.repeat.is_none() && !drop.claimed && !listed.contains(&drop.id))
        {
            if !every_benefit_awarded(drop, &awards_in_window(drop, awards)) {
                continue;
            }

            let mut reads = drop
                .benefits
                .iter()
                .map(|benefit| (benefit, &rewards[&benefit.id]));

            if claims.kept.awards.is_some()
                && was_open(known, drop)
                && reads
                    .clone()
                    .all(|(_, read)| read.risen >= read.told + read.left)
            {
                granted.insert(drop.id.clone());
                drop.claimed = true;
            } else if reads.all(|(benefit, read)| {
                benefit.kind.held_once() || (read.givers == 1 && read.risen > 0)
            }) {
                drop.claimed = true;
            }
        }
    }

    (claims.kept.after(campaigns, awards, now), granted)
}

// ! What one read says of a reward.
#[derive(Default)]
struct RewardRead {
    // ! Its awards since the last read.
    risen: u32,
    givers: u32,
    // ! The Drops giving it that Twitch's list says claimed for the first time.
    told: u32,
    // ! Those that left the list unclaimed.
    left: u32,
}

// ! Listed and still to earn at the last read, by the minutes: only its watch can have earned it.
fn was_open(known: Option<&Campaign>, drop: &TimedDrop) -> bool {
    known
        .and_then(|campaign| campaign.drops.iter().find(|d| d.id == drop.id))
        .is_some_and(|before| !before.claimed && !before.event_triggered && before.subs_met())
}

// ! Twitch counts a repeated reward's periods with its award; a claim made here counts until it does, and lapses with its period.
pub(super) fn settle_period(
    drop: &mut TimedDrop,
    award: Option<&Award>,
    claimed: Option<&Award>,
    now: Timestamp,
) {
    let Some(repeat) = drop.repeat else {
        return;
    };
    let Some(last) = award
        .into_iter()
        .chain(claimed)
        .max_by_key(|award| (award.count, award.at))
    else {
        return;
    };

    drop.periods_done = last.count;
    drop.next_period_at = None;

    match repeat
        .every()
        .and_then(|every| last.at.checked_add(every).ok())
    {
        Some(next) if next > now => {
            drop.next_period_at = Some(next);
            drop.claimed = true;
        }
        Some(_) if drop.claimed => {
            drop.claimed = false;
            drop.current_minutes = 0;
            drop.instance_id = None;
        }
        _ => {}
    }
}

pub(super) fn close_period(drop: &mut TimedDrop) {
    drop.claimed = true;
    drop.instance_id = None;

    if let Some(repeat) = drop.repeat {
        drop.periods_done += 1;
        drop.next_period_at = repeat
            .every()
            .and_then(|every| Timestamp::now().checked_add(every).ok());
    }
}

// ! Twitch's count covers the reward id in every campaign: never more periods than this drop's window held by the award.
pub(super) fn periods_held(drop: &TimedDrop, repeat: Repeat, award: Award) -> Award {
    let held = repeat.every().map_or(repeat.times, |every| {
        let spans = award.at.duration_since(drop.starts_at).as_secs() / every.as_secs().max(1);

        u32::try_from(spans).unwrap_or(0).saturating_add(1)
    });

    Award {
        count: award.count.min(repeat.times).min(held),
        ..award
    }
}

// ! A reward id can serve several campaigns: an award counts only out of the
// inventory and inside the drop's window.
fn awards_in_window<'a>(drop: &TimedDrop, awards: &'a HashMap<String, Award>) -> Vec<&'a Award> {
    drop.benefits
        .iter()
        .filter_map(|benefit| awards.get(&benefit.id))
        .filter(|award| in_window(drop, award))
        .collect()
}

fn in_window(drop: &TimedDrop, award: &Award) -> bool {
    drop.starts_at <= award.at && award.at < drop.ends_at
}

fn every_benefit_awarded(drop: &TimedDrop, awarded: &[&Award]) -> bool {
    !drop.benefits.is_empty() && awarded.len() == drop.benefits.len()
}

// ! What the inventory read right after a claim says of it: Twitch's own mark while its list names the
// drop, else one more award of every reward than before the claim.
pub(super) fn claim_reached(inventory: &Inventory, drop: &TimedDrop, before: &KeptClaims) -> bool {
    let listed = inventory
        .campaigns
        .iter()
        .flat_map(|campaign| &campaign.drops)
        .find(|listed| listed.id == drop.id);

    match listed {
        Some(listed) => listed.claimed,
        None => {
            !drop.benefits.is_empty()
                && drop.benefits.iter().all(|benefit| {
                    inventory
                        .awards
                        .get(&benefit.id)
                        .is_some_and(|award| award.count > before.awards_of(&benefit.id))
                })
        }
    }
}

// ! What the Journal and the site say of a badge new in the collection.
pub(super) const BADGE_OBTAINED: &str = "BADGE_OBTAINED";

impl<T: TwitchApi> AccountMiner<T> {
    // ! The channel the badge's campaign or quest was last watched on, when the miner earned it.
    fn badge_channel(&self, badge: &BadgeRef) -> Option<String> {
        let key = badge.key();
        let gives = |badges: &[BadgeRef]| badges.iter().any(|given| given.key() == key);
        let campaign = self
            .campaigns
            .values()
            .find(|campaign| {
                campaign
                    .drops
                    .iter()
                    .flat_map(|drop| &drop.benefits)
                    .any(|benefit| gives(&benefit.badges))
            })
            .map(|campaign| campaign.id.as_str())
            .or_else(|| {
                self.quests
                    .iter()
                    .find(|quest| {
                        quest
                            .groups
                            .iter()
                            .flat_map(|group| &group.rewards)
                            .any(|reward| gives(&reward.badges))
                    })
                    .map(|quest| quest.id.as_str())
            })?;

        self.campaign_channels.get(campaign).cloned()
    }

    // ! A badge in the collection now that was not at the last read: told once, the first read
    // after a start telling nothing (it only learns what the account already had).
    fn tell_badges_obtained(&mut self, before: &[BadgeRef]) {
        let obtained: Vec<BadgeRef> = self
            .owned_badges
            .iter()
            .filter(|badge| !before.iter().any(|old| old.key() == badge.key()))
            .cloned()
            .collect();

        for badge in obtained {
            let site = SiteEventDetail::BadgeObtained {
                badge: BadgeEvent {
                    id: badge.key(),
                    name: badge.title.clone(),
                    image_url: badge.image_url.clone(),
                    campaign_id: None,
                    campaign_name: None,
                },
            };
            let event = self
                .emit(EventKind::Info, format!("Badge obtained: {}", badge.title))
                .context(EventContext {
                    miner: Some(MinerKind::Badges),
                    badge: Some(badge.title.clone()),
                    badge_key: Some(badge.key()),
                    reason: Some(BADGE_OBTAINED.to_owned()),
                    channel: self.badge_channel(&badge),
                    ..EventContext::default()
                })
                .site(site);

            self.publish(event);
        }
    }
}
