// ! A Twitch campaign of one category counts only on the channels Twitch offers it on, and only
// their "Drops & More" answer to this account says which. The public list may give the channels it
// found offering it, and the campaign's text may name one: they are asked about like the others,
// never taken for offering it.

use super::channels::counts_for;
use super::*;
use miner_kit::feed::refresh_interval;

// ! How long the answer of a channel stands for these campaigns: one may begin, or give its last
// reward, during a broadcast.
pub(super) const OFFERS_KEPT: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);
// ! A channel Twitch left without an answer gives its place to the others this long, and a refused
// ask is never tried again later than this.
const OFFERS_RETRY_MAX: Duration = Duration::from_secs(10 * 60);
const NAMED_MAX: usize = 10;
const TWITCH_ADDRESS: &str = "twitch.tv/";
const LOGIN_CHARS: std::ops::RangeInclusive<usize> = 3..=25;

#[derive(Default)]
pub(super) struct QuestOffers {
    retry: ReadRetry,
    // ! By channel id.
    unanswered: HashMap<String, Timestamp>,
    view: scheduler::QuestOffers,
    told: HashMap<String, Option<QueueBlock>>,
    // ! By campaign id: the channels the public list gives, as long as it is fresh.
    listed: HashMap<String, Vec<Channel>>,
    // ! The channels named by the campaigns' texts, live now.
    named: Vec<Channel>,
}

impl QuestOffers {
    pub(super) fn view(&self) -> &scheduler::QuestOffers {
        &self.view
    }

    fn listed(&self, campaign: &Campaign) -> &[Channel] {
        self.listed.get(&campaign.id).map_or(&[], Vec::as_slice)
    }

    pub(super) fn hinted<'a>(
        &'a self,
        campaign: &'a Campaign,
    ) -> impl Iterator<Item = &'a Channel> {
        self.listed(campaign)
            .iter()
            .chain(&self.named)
            .filter(|channel| counts_for(channel, campaign))
    }

    pub(super) fn set_named(&mut self, channels: Vec<Channel>) {
        self.named = channels;
    }

    pub(super) fn asked(
        &mut self,
        channels: &[Channel],
        answers: &HashMap<String, Vec<String>>,
        now: Timestamp,
    ) {
        for channel in channels {
            if !answers.contains_key(&channel.id) {
                self.unanswered.insert(channel.id.clone(), now);
            }
        }

        if channels.iter().any(|c| answers.contains_key(&c.id)) {
            self.retry.succeeded(tokio::time::Instant::now());
        }
    }

    pub(super) fn failed(&mut self) {
        self.retry
            .failed(tokio::time::Instant::now(), OFFERS_RETRY_MAX, None);
    }
}

// ! The channels a text names by their address, `twitch.tv/name` or `/name`, and nothing else of it.
pub(super) fn named_channels(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();

    for word in text.split_whitespace() {
        let word = word.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '/');
        let rest = match word.to_ascii_lowercase().find(TWITCH_ADDRESS) {
            Some(at) => &word[at + TWITCH_ADDRESS.len()..],
            None => match word.strip_prefix('/') {
                Some(rest) => rest,
                None => continue,
            },
        };
        let end = rest
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(rest.len());
        let (login, after) = rest.split_at(end);
        let login = login.to_ascii_lowercase();
        let address = after
            .trim_start_matches('/')
            .chars()
            .all(|c| !c.is_alphanumeric());

        if address
            && LOGIN_CHARS.contains(&login.len())
            && !found.contains(&login)
            && found.len() < NAMED_MAX
        {
            found.push(login);
        }
    }

    found
}

impl<T: TwitchApi> AccountMiner<T> {
    pub(super) fn channels_named_by(&self, campaigns: &[&Campaign]) -> Vec<String> {
        let mut logins: Vec<String> = Vec::new();

        for quest in self.quests.iter().filter(|quest| {
            campaigns
                .iter()
                .any(|campaign| campaign.needs_offer() && campaign.id == quest.id)
        }) {
            for login in named_channels(&quest.summary) {
                if !logins.contains(&login) {
                    logins.push(login);
                }
            }
        }

        logins
    }

    // ! Gives back the campaigns whose category needs no read: a channel of the public list is known
    // to offer the campaign to this account, or enough of them are still to ask about.
    pub(super) async fn read_listed_offers(
        &mut self,
        campaigns: &[&Campaign],
    ) -> HashMap<String, Vec<Channel>> {
        self.quest_offers.listed = {
            let rewards = self.context.rewards.read().await;
            let server_now = self.context.clock.corrected_now();
            let max_age = drops_api::live_channels_max_age(refresh_interval(&*rewards));

            campaigns
                .iter()
                .filter(|campaign| campaign.needs_offer())
                .filter_map(|campaign| {
                    let entry = rewards.live_channels.get(&campaign.id)?;
                    let mut channels = self.fresh_entry_channels(entry, server_now, max_age)?;

                    // ! The account's own read of a channel is the newer one.
                    channels.retain(|channel| {
                        counts_for(channel, campaign)
                            && self
                                .streamer_channels
                                .get(&channel.login)
                                .is_none_or(|own| own.live && counts_for(own, campaign))
                    });

                    Some((campaign.id.clone(), channels))
                })
                .collect()
        };

        let now = Timestamp::now();

        campaigns
            .iter()
            .filter_map(|campaign| {
                let listed = self.quest_offers.listed(campaign);
                let usable = || listed.iter().filter(|channel| self.can_offer(channel));

                (usable().any(|channel| self.offers(channel, &campaign.id))
                    || usable()
                        .filter(|channel| self.offer_due(campaign, channel, now))
                        .count()
                        >= QUEST_OFFERS_ASKED)
                    .then(|| (campaign.id.clone(), listed.to_vec()))
            })
            .collect()
    }

    fn can_offer(&self, channel: &Channel) -> bool {
        channel.live
            && channel.broadcast_id.is_some()
            && channel.id != self.id
            && !self.settings.exclusions.excludes_channel(&channel.id)
    }

    fn listed_candidates<'a>(
        &'a self,
        campaign: &'a Campaign,
    ) -> impl Iterator<Item = &'a Channel> {
        self.settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| streamer.enabled)
            .filter_map(|streamer| self.streamer_channels.get(&streamer.login))
            .filter(|channel| counts_for(channel, campaign) && self.can_offer(channel))
    }

    // ! An excluded channel is never asked about: whether it offers the campaign stays unknown.
    fn excluded_live(
        &self,
        campaign: &Campaign,
        directory: &HashMap<String, Vec<Channel>>,
    ) -> bool {
        campaign
            .played()
            .filter_map(|game| directory.get(&game.id))
            .flatten()
            .chain(self.streamer_channels.values())
            .chain(self.quest_offers.listed(campaign))
            .any(|channel| {
                channel.live
                    && counts_for(channel, campaign)
                    && self.settings.exclusions.excludes_channel(&channel.id)
            })
    }

    // ! The live channels of its category: those of the account's list first, then the ones of the
    // public list, the ones a text names, the others as Twitch orders them.
    fn offer_candidates<'a>(
        &'a self,
        campaign: &'a Campaign,
        directory: &'a HashMap<String, Vec<Channel>>,
    ) -> impl Iterator<Item = &'a Channel> {
        self.listed_candidates(campaign).chain(
            self.quest_offers
                .hinted(campaign)
                .chain(
                    campaign
                        .played()
                        .filter_map(|game| directory.get(&game.id))
                        .flatten(),
                )
                .filter(|channel| self.can_offer(channel)),
        )
    }

    // ! An answer already there is asked again once it is old or from before the campaign began,
    // but never under a watch Twitch credits.
    fn offer_due(&self, campaign: &Campaign, channel: &Channel, now: Timestamp) -> bool {
        !self.quest_offers.unanswered.contains_key(&channel.id)
            && !self.answered(campaign, channel, now)
    }

    fn answered(&self, campaign: &Campaign, channel: &Channel, now: Timestamp) -> bool {
        let credited = || {
            self.drops_watch()
                .is_some_and(|(_, watched)| watched.id == channel.id)
                && !self.uncredited()
        };

        self.offered(channel).is_some_and(|offered| {
            (now.duration_since(offered.read_at) < OFFERS_KEPT
                && offered.read_at >= campaign.starts_at)
                || credited()
        })
    }

    // ! A few channels each pass, with the campaigns they are asked for.
    pub(super) fn quest_offers_to_ask(
        &mut self,
        campaigns: &[&Campaign],
        directory: &HashMap<String, Vec<Channel>>,
        now: Timestamp,
    ) -> (Vec<Channel>, HashSet<String>) {
        let mut channels: Vec<Channel> = Vec::new();
        let mut campaign_ids: HashSet<String> = HashSet::new();

        self.quest_offers
            .unanswered
            .retain(|_, at| now.duration_since(*at).unsigned_abs() < OFFERS_RETRY_MAX);

        if !self.quest_offers.retry.due(tokio::time::Instant::now()) {
            return (channels, campaign_ids);
        }

        // ! One ignored for channel points pauses the channels offering it, farmed or not.
        let paused_for = self.campaigns.values().filter(|campaign| {
            campaign.needs_offer()
                && campaign.active_at(now)
                && scheduler::ignored_on(&self.settings, campaign, ExclusionSide::ChannelPoints)
        });
        let asked = paused_for
            .flat_map(|campaign| {
                self.listed_candidates(campaign)
                    .map(move |channel| (campaign, channel))
            })
            .chain(
                campaigns
                    .iter()
                    .filter(|campaign| campaign.needs_offer())
                    .flat_map(|campaign| {
                        self.offer_candidates(campaign, directory)
                            .map(move |channel| (*campaign, channel))
                    }),
            );

        for (campaign, channel) in asked {
            if channels.len() < QUEST_OFFERS_ASKED
                && !channels.iter().any(|known| known.id == channel.id)
                && self.offer_due(campaign, channel, now)
            {
                channels.push(channel.clone());
                campaign_ids.insert(campaign.id.clone());
            }
        }

        (channels, campaign_ids)
    }

    // ! Why a campaign with no channel to watch waits, each change told once in the logs: the line
    // of a campaign offered is the proof that Twitch gives it to this account.
    pub(super) fn settle_quest_offers(
        &mut self,
        campaigns: &[&Campaign],
        directory: &HashMap<String, Vec<Channel>>,
    ) {
        let now = Timestamp::now();

        for campaign in campaigns.iter().filter(|campaign| campaign.needs_offer()) {
            if self.quest_offers.listed(campaign).is_empty()
                && !campaign
                    .played()
                    .any(|game| directory.contains_key(&game.id))
            {
                continue;
            }

            let offering = self
                .live_by_campaign
                .get(&campaign.id)
                .and_then(|live| live.first())
                .map(|channel| channel.login.clone());
            let candidates: HashMap<&str, &Channel> = self
                .offer_candidates(campaign, directory)
                .map(|channel| (channel.id.as_str(), channel))
                .collect();
            let answered = candidates
                .values()
                .filter(|channel| self.answered(campaign, channel, now))
                .count();
            let silent = candidates
                .keys()
                .filter(|id| self.quest_offers.unanswered.contains_key(**id))
                .count();
            let block = if offering.is_some() {
                None
            } else if candidates.is_empty() {
                Some(if self.excluded_live(campaign, directory) {
                    QueueBlock::ExcludedChannels
                } else {
                    QueueBlock::NoLiveChannel
                })
            } else if answered > 0 && answered + silent >= candidates.len() {
                Some(QueueBlock::NotOffered)
            } else {
                Some(QueueBlock::OffersUnread)
            };

            match block.filter(|block| *block != QueueBlock::NoLiveChannel) {
                Some(block) => self
                    .quest_offers
                    .view
                    .blocks
                    .insert(campaign.id.clone(), block),
                None => self.quest_offers.view.blocks.remove(&campaign.id),
            };

            if block == Some(QueueBlock::OffersUnread)
                || self.quest_offers.told.insert(campaign.id.clone(), block) == Some(block)
            {
                continue;
            }

            match (offering, block) {
                (Some(channel), _) => tracing::info!(
                    account = %self.login,
                    campaign = %campaign.name,
                    channel,
                    "Twitch offers this reward campaign to the account on a live channel",
                ),
                (None, Some(QueueBlock::NotOffered)) => tracing::info!(
                    account = %self.login,
                    campaign = %campaign.name,
                    channels = answered,
                    "no channel read so far offers this reward campaign to the account",
                ),
                (None, _) => {}
            }
        }

        let known = &self.campaigns;
        let view = &mut self.quest_offers.view;

        view.blocks.retain(|id, _| known.contains_key(id));
        view.offering.clear();

        for (channel_id, offered) in &self.offered_drops {
            for id in &offered.campaign_ids {
                if known.get(id).is_some_and(Campaign::needs_offer) {
                    view.offering
                        .entry(id.clone())
                        .or_default()
                        .insert(channel_id.clone());
                }
            }
        }

        self.quest_offers
            .told
            .retain(|id, _| known.contains_key(id));
    }
}
