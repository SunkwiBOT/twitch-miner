// ! Only the Drops inventory says whether a publisher account is linked, and a finished Drop of one
// that is not looks ready to claim. While Twitch refuses the inventory, the answer of a claim says it
// instead, for every Drop of that account: they wait for it, over a restart too.

use miner_kit::pace::spread_retry;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

use super::*;
use crate::domain::LinkStanding;

// ! Its user may link it meanwhile. Spread, those asked in one pass are not asked again together.
const ASKED_AGAIN: Duration = Duration::from_secs(6 * 60 * 60);

// ! A game can have several publisher accounts, each with its own page to link it.
pub(super) type LinkKey = (String, Option<String>);

pub(super) fn link_key(campaign: &Campaign) -> LinkKey {
    (campaign.category.id.clone(), campaign.link_url.clone())
}

pub(super) fn needs_account(campaign: &Campaign) -> bool {
    campaign.kind == CampaignKind::Drops && campaign.needs_link
}

pub(crate) fn kept_links_key(account_id: &str) -> String {
    format!("kept_links:{account_id}")
}

struct Link {
    // ! None while a claim was only accepted, or failed.
    linked: Option<bool>,
    held_until: Instant,
    // ! When a claim said it is not.
    refused_at: Option<Instant>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct KeptLink {
    category: String,
    link_url: Option<String>,
    linked: bool,
    held_until: Timestamp,
}

#[derive(Default)]
pub(super) struct PublisherLinks {
    known: HashMap<LinkKey, Link>,
    // ! The store held none since the last list that answered.
    unstored: bool,
}

impl PublisherLinks {
    pub fn new(kept: Vec<KeptLink>) -> Self {
        let (now, clock) = (Instant::now(), Timestamp::now());

        Self {
            known: kept
                .into_iter()
                .map(|link| {
                    let left = Duration::try_from(link.held_until.duration_since(clock))
                        .unwrap_or_default()
                        // ! A clock behind at the start would hold it for longer than it was.
                        .min(spread_retry(ASKED_AGAIN));

                    (
                        (link.category, link.link_url),
                        Link {
                            linked: Some(link.linked),
                            held_until: now + left,
                            refused_at: None,
                        },
                    )
                })
                .collect(),
            unstored: false,
        }
    }

    fn kept(&self) -> Vec<KeptLink> {
        let (now, clock) = (Instant::now(), Timestamp::now());

        self.known
            .iter()
            .filter_map(|((category, link_url), link)| {
                Some(KeptLink {
                    category: category.clone(),
                    link_url: link_url.clone(),
                    linked: link.linked?,
                    held_until: clock + link.held_until.saturating_duration_since(now),
                })
            })
            .collect()
    }

    pub fn holds(&self, campaign: &Campaign, now: Instant) -> bool {
        self.known
            .get(&link_key(campaign))
            .is_some_and(|link| now < link.held_until)
    }

    // ! Said not linked, and not to be asked about yet.
    fn waits(&self, key: &LinkKey) -> bool {
        self.known
            .get(key)
            .is_some_and(|link| link.linked == Some(false) && Instant::now() < link.held_until)
    }

    fn refused_within(&self, campaign: &Campaign, gap: Duration) -> bool {
        self.known
            .get(&link_key(campaign))
            .and_then(|link| link.refused_at)
            .is_some_and(|at| at.elapsed() < gap)
    }

    fn hold(&mut self, campaign: &Campaign, wait: Duration) {
        let held_until = Instant::now() + wait;

        self.known
            .entry(link_key(campaign))
            .and_modify(|link| link.held_until = held_until)
            .or_insert(Link {
                linked: None,
                held_until,
                refused_at: None,
            });
    }

    fn learn(&mut self, key: LinkKey, linked: bool, refused_at: Option<Instant>) {
        let now = Instant::now();

        self.known.insert(
            key,
            Link {
                linked: Some(linked),
                held_until: if linked {
                    now
                } else {
                    now + spread_retry(ASKED_AGAIN)
                },
                refused_at,
            },
        );
    }

    // ! Those the inventory last said not linked are not asked about at once.
    pub fn take_from_list<'a>(&mut self, campaigns: impl Iterator<Item = &'a Campaign>) {
        for campaign in campaigns.filter(|c| c.link_standing() == LinkStanding::NotLinked) {
            self.known
                .entry(link_key(campaign))
                .or_insert_with(|| Link {
                    linked: Some(false),
                    held_until: Instant::now() + spread_retry(ASKED_AGAIN),
                    refused_at: None,
                });
        }
    }

    pub fn tell<'a>(&self, campaigns: impl Iterator<Item = &'a mut Campaign>) {
        for campaign in campaigns.filter(|campaign| needs_account(campaign)) {
            if let Some(linked) = self.known.get(&link_key(campaign)).and_then(|l| l.linked) {
                campaign.linked = Some(linked);
            }
        }
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! Twitch answers « not connected » for the badges and emotes it gives itself too.
    fn given_by_link(&self, campaign_id: &str, drop_id: &str) -> bool {
        self.campaigns
            .get(campaign_id)
            .filter(|campaign| needs_account(campaign))
            .and_then(|campaign| campaign.drops.iter().find(|drop| drop.id == drop_id))
            .is_some_and(|drop| Campaign::drops_need_link(std::slice::from_ref(drop)))
    }

    // ! Asked again by hand, a publisher account a claim just said not linked costs no request.
    pub(super) fn refused_for_link(&self, campaign_id: &str, drop_id: &str) -> bool {
        self.refused_inventory.refusing()
            && self.given_by_link(campaign_id, drop_id)
            && self.campaigns.get(campaign_id).is_some_and(|campaign| {
                self.refused_inventory
                    .links
                    .refused_within(campaign, INVENTORY_MANUAL_GAP.unsigned_abs())
            })
    }

    // ! `target`: the campaign and the drop the instance is of. Out of it comes `NotLinked` only for
    // a reward given by the publisher account.
    pub(super) async fn send_claim(
        &mut self,
        target: Option<(&str, &str)>,
        instance: &str,
    ) -> Result<ClaimOutcome> {
        let answer = self.client.claim_drop(instance).await;
        let Some((campaign_id, _)) =
            target.filter(|(campaign_id, drop_id)| self.given_by_link(campaign_id, drop_id))
        else {
            return answer.map(|outcome| match outcome {
                ClaimOutcome::NotLinked => ClaimOutcome::Claimed,
                outcome => outcome,
            });
        };
        let campaign = &self.campaigns[campaign_id];
        let wait = match &answer {
            _ if !self.refused_inventory.refusing() => None,
            // ! The others would fail alike in this pass.
            Err(_) => Some(TICK),
            Ok(ClaimOutcome::NotLinked) => None,
            // ! Accepted, not given yet: the others wait to see it arrive.
            Ok(_) if campaign.linked != Some(true) => Some(ASKED_AGAIN),
            Ok(_) => None,
        };

        if let Some(wait) = wait {
            self.refused_inventory.links.hold(campaign, wait);
        }

        answer
    }

    pub(super) fn learn_link(&mut self, campaign_id: &str, drop_id: &str, linked: bool) {
        if !self.refused_inventory.refusing() || !self.given_by_link(campaign_id, drop_id) {
            return;
        }

        let key = link_key(&self.campaigns[campaign_id]);
        let links = &mut self.refused_inventory.links;
        let known = links.known.get(&key).and_then(|link| link.linked);

        // ! Each of its Drops says so.
        if linked && known == Some(true) {
            return;
        }

        links.learn(key, linked, (!linked).then(Instant::now));
        links.tell(self.campaigns.values_mut());
        self.store_links();
    }

    // ! A list cut short still says it of the campaigns it names, but never against a claim Twitch
    // just refused: were they to disagree, each read would send that claim again. Only a whole list
    // ends that wait (`forget_links`).
    pub(super) fn take_told_links(&mut self, listed: &[Campaign]) {
        let links = &mut self.refused_inventory.links;
        let mut changed = false;

        for campaign in listed.iter().filter(|campaign| needs_account(campaign)) {
            let Some(linked) = campaign.linked else {
                continue;
            };
            let key = link_key(campaign);

            if linked && links.waits(&key) {
                continue;
            }

            if links.known.get(&key).and_then(|link| link.linked) != Some(linked) {
                links.learn(key, linked, None);
                changed = true;
            }
        }

        if changed {
            links.tell(self.campaigns.values_mut());
            self.store_links();
        }
    }

    fn store_links(&mut self) {
        self.refused_inventory.links.unstored = false;

        let stored = serde_json::to_string(&self.refused_inventory.links.kept())
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&kept_links_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the publisher accounts known as linked or not could not be stored");
        }
    }

    // ! The inventory says it again. One stored that could not be read goes too.
    pub(super) fn forget_links(&mut self) {
        let links = &mut self.refused_inventory.links;

        links.known.clear();

        if std::mem::replace(&mut links.unstored, true) {
            return;
        }

        if let Err(error) = self.context.store.delete_setting(&kept_links_key(&self.id)) {
            tracing::warn!(account = %self.login, %error, "the publisher accounts known as linked or not could not be forgotten");
        }
    }
}
