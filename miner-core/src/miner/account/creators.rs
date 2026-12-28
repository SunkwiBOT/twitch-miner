// ! « Farm creator badges »: the badge events of the account's channels join its campaigns as
// `CREATOR_BADGE` ones, farmed and shown like the others. Nothing is read while it is off.

use super::*;

use crate::api::CreatorEventsRead;
use crate::miner::creator_events::EVENTS_INTERVAL;
use crate::twitch::creator_badges::{CreatorEvent, EventBadge, EventProgress};
use miner_kit::ready_drops::WaitingDrop;

// ! Past this without Twitch telling its progress, an event is no longer watched: its badge may be
// obtained already.
const PROGRESS_KEPT: Duration = Duration::from_secs(PROGRESS_STALL_MINUTES as u64 * 60);

// ! How long the last progress of an event over is asked for.
pub(super) const ENDED_KEPT: Duration = Duration::from_secs(6 * 60 * 60);

// ! An event over with minutes in or a badge to claim: said lost only once Twitch has answered since.
struct Ended {
    event: CreatorEvent,
    since: tokio::time::Instant,
}

#[derive(Default)]
pub(super) struct Creators {
    events: Vec<CreatorEvent>,
    ended: Vec<Ended>,
    // ! By reward group, one per badge.
    progress: HashMap<String, EventProgress>,
    // ! By event, when Twitch last told the progress of its badge for watching.
    told_at: HashMap<String, tokio::time::Instant>,
    // ! The channels only followed that stream now with a badge to farm, by id: those of the
    // channel list are read with it.
    channels: HashMap<String, Channel>,
    refused: HashSet<String>,
    // ! How many of the list's channels were known at the last read: one Twitch answers for later
    // is read at once, not at the next pass.
    listed: usize,
    read_at: Option<tokio::time::Instant>,
    retry: ReadRetry,
    by_hand: bool,
    pub(super) state: CreatorEventsRead,
    pub(super) state_at: Option<Timestamp>,
}

struct Moved {
    event_id: String,
    group_id: String,
    text: String,
    previous: u32,
    current: u32,
    required: u32,
}

fn badge_context(event: &CreatorEvent, badge: &EventBadge) -> EventContext {
    EventContext {
        badge: Some(badge.badge.title.clone()),
        badge_key: Some(badge.badge.key()),
        drop_name: Some(badge.badge.title.clone()),
        reward: badge.badge.image_url.clone(),
        channel: Some(event.channel.login.clone()),
        channel_name: Some(event.channel.display_name.clone()),
        avatar: event.avatar_url.clone(),
        creator_badge: Some(true),
        ..EventContext::drop(&event.id, &badge.group_id)
    }
}

impl Creators {
    fn known(&self) -> impl Iterator<Item = &CreatorEvent> {
        self.events
            .iter()
            .chain(self.ended.iter().map(|ended| &ended.event))
    }

    // ! The events whose progress Twitch did not tell since then.
    pub(super) fn untold_since(&self, since: tokio::time::Instant) -> Vec<String> {
        self.events
            .iter()
            .map(|event| &event.id)
            .filter(|id| self.told_at.get(*id).is_none_or(|at| *at < since))
            .cloned()
            .collect()
    }

    fn told_lately(&self, event_id: &str) -> bool {
        self.told_at
            .get(event_id)
            .is_some_and(|at| at.elapsed() < PROGRESS_KEPT)
    }

    // ! Twitch says nothing of a badge never watched for: not started, it is farmed like any other.
    // Where minutes were known that tells nothing, until it lasts: left unread then, its channel would
    // never be watched again, so never bring a minute.
    fn unsaid(&self, group_id: &str) -> Option<EventProgress> {
        let blank = self
            .progress
            .get(group_id)
            .is_none_or(|known| known.minutes == 0 && known.subs == 0);
        let lasting = || {
            self.events.iter().any(|event| {
                !self.told_lately(&event.id)
                    && event.badges.iter().any(|badge| badge.group_id == group_id)
            })
        };

        (!self.earned(group_id) && (blank || lasting())).then(EventProgress::default)
    }

    pub(super) fn refused_drops(&self) -> impl Iterator<Item = &String> {
        self.refused.iter()
    }

    fn badge(&self, event_id: &str, group_id: &str) -> Option<(&CreatorEvent, &EventBadge)> {
        let event = self.known().find(|event| event.id == event_id)?;

        Some((
            event,
            event
                .badges
                .iter()
                .find(|badge| badge.group_id == group_id)?,
        ))
    }

    fn earned(&self, group_id: &str) -> bool {
        self.progress.get(group_id).is_some_and(|progress| {
            matches!(
                progress.status,
                QuestStatus::Claimable | QuestStatus::Claimed
            )
        })
    }

    // ! What its event would take away if it ended now: a badge to claim, or minutes watched.
    fn at_stake(&self, badge: &EventBadge) -> Option<u32> {
        let progress = self.progress.get(&badge.group_id)?;

        match progress.status {
            QuestStatus::Claimed => None,
            QuestStatus::Claimable => Some(badge.required_minutes),
            _ => {
                Some(progress.minutes).filter(|minutes| badge.required_minutes > 0 && *minutes > 0)
            }
        }
    }

    pub(super) fn read_again(&mut self) {
        self.read_at = None;
    }

    fn read_by_hand(&mut self) {
        self.read_at = None;
        self.retry.forget();
        self.by_hand = true;
    }

    pub(super) fn went_offline(&mut self, channel_id: &str) {
        if let Some(channel) = self.channels.get_mut(channel_id) {
            channel.live = false;
        }
    }

    // ! `true` the first time only.
    pub(super) fn refuse(&mut self, group_id: &str) -> bool {
        self.refused.insert(group_id.to_owned())
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! The followed channels with them: one followed a moment ago is asked about too.
    pub(super) fn read_creators_by_hand(&mut self) {
        self.followed_at = None;
        self.creators.read_by_hand();
    }

    // ! `at`: the time the events are over by.
    pub(super) async fn refresh_creators(&mut self, now: tokio::time::Instant, at: Timestamp) {
        if !self.settings.farm.masters.creator_badges {
            if !self.creators.events.is_empty() {
                self.campaigns.retain(|_, campaign| !campaign.of_creator());
            }

            self.creators = Creators::default();

            return;
        }

        let listed = self.streamer_channels.len();
        let due = self.creators.listed != listed
            || self
                .creators
                .read_at
                .is_none_or(|at| now.duration_since(at) >= EVENTS_INTERVAL);

        if !due || !self.creators.retry.due(now) {
            return;
        }

        match self.read_creators(now, at).await {
            Ok(Some(state)) => {
                self.creators.listed = listed;
                self.creators.read_at = Some(now);
                self.creators.retry.succeeded(now);
                self.creators.by_hand = false;
                self.creators.state = state;
                self.creators.state_at = Some(Timestamp::now());
            }
            Ok(None) => {}
            Err(error) => {
                self.creators
                    .retry
                    .failed(now, EVENTS_INTERVAL, retried(&error));

                if self.creators.by_hand || self.creators.retry.lasts(now) {
                    self.creators.state = CreatorEventsRead::Failed;
                }

                self.handle_error(error).await;
            }
        }
    }

    // ! `None` while another account reads them.
    async fn read_creators(
        &mut self,
        now: tokio::time::Instant,
        at: Timestamp,
    ) -> Result<Option<CreatorEventsRead>> {
        self.read_follows(now).await?;

        let channels = self.creator_channels();
        let events = self.context.creator_events.clone();

        if !events
            .read(&self.client, &channels, self.creators.by_hand, now)
            .await?
        {
            return Ok(None);
        }

        let before = std::mem::replace(&mut self.creators.events, events.running(&channels, at));
        let creators = &mut self.creators;

        creators.ended.retain(|ended| {
            creators
                .events
                .iter()
                .all(|event| event.id != ended.event.id)
        });

        for event in before {
            if events.over(&event, at)
                && event.badges.iter().any(|b| creators.at_stake(b).is_some())
            {
                creators.ended.push(Ended { event, since: now });
            }
        }

        let due = !creators.ended.is_empty()
            || creators
                .events
                .iter()
                .any(|event| !creators.told_lately(&event.id));
        let read = if due {
            self.read_creator_progress().await
        } else {
            Ok(())
        };

        self.settle_ended(now);
        self.join_creators();
        read?;
        self.read_creator_streams().await?;

        Ok(Some(events.state(&channels)))
    }

    // ! The channels turned on in the list, in its order, then the followed ones it does not turn off.
    fn creator_channels(&self) -> Vec<String> {
        let mut seen: HashSet<&str> = HashSet::from([self.id.as_str()]);
        let streamers = &self.settings.channel_points.streamers;
        let off: HashSet<&str> = streamers
            .iter()
            .filter(|streamer| !streamer.enabled)
            .map(|streamer| streamer.login.as_str())
            .collect();

        streamers
            .iter()
            .filter(|streamer| streamer.enabled)
            .filter_map(|streamer| self.streamer_channels.get(&streamer.login))
            .map(|channel| &channel.id)
            .chain(
                self.followed
                    .iter()
                    .filter(|channel| !off.contains(channel.login.as_str()))
                    .map(|channel| &channel.id),
            )
            .filter(|id| {
                !id.is_empty() && !self.settings.exclusions.excludes_channel(id) && seen.insert(id)
            })
            .cloned()
            .collect()
    }

    // ! A badge Twitch says is held stays so: the answers right after a claim can still say it waits.
    pub(super) async fn read_creator_progress(&mut self) -> Result<()> {
        let ids: Vec<String> = self
            .creators
            .known()
            .map(|event| event.id.clone())
            .collect();

        if ids.is_empty() {
            return Ok(());
        }

        let answer = self.client.creator_event_progress(&ids).await?;
        let now = tokio::time::Instant::now();
        let mut read: HashMap<String, EventProgress> = answer
            .into_iter()
            .filter_map(|(group_id, said)| {
                let progress = said.or_else(|| self.creators.unsaid(&group_id))?;

                Some((group_id, progress))
            })
            .collect();

        let mut told_at = std::mem::take(&mut self.creators.told_at);

        told_at.retain(|event_id, _| ids.contains(event_id));
        told_at.extend(
            self.creators
                .known()
                .filter(|event| {
                    event
                        .badges
                        .iter()
                        .filter(|badge| badge.required_minutes > 0)
                        .all(|badge| read.contains_key(&badge.group_id))
                })
                .map(|event| (event.id.clone(), now)),
        );
        self.creators.told_at = told_at;

        let mut moved: Vec<Moved> = Vec::new();
        let mut obtained: Vec<(String, String)> = Vec::new();
        let mut progress = std::mem::take(&mut self.creators.progress);

        progress.retain(|group_id, _| {
            self.creators
                .known()
                .flat_map(|event| &event.badges)
                .any(|badge| &badge.group_id == group_id)
        });

        for event in self.creators.known() {
            for badge in &event.badges {
                let Some(next) = read.remove(&badge.group_id) else {
                    continue;
                };
                // ! The live updates told these already, often before this read has them.
                let told = self
                    .campaigns
                    .get(&event.id)
                    .and_then(|campaign| campaign.drops.iter().find(|d| d.id == badge.group_id))
                    .map(|drop| drop.current_minutes);

                match progress.insert(badge.group_id.clone(), next) {
                    Some(held) if held.status == QuestStatus::Claimed => {
                        progress.insert(badge.group_id.clone(), held);
                    }
                    Some(_) if next.status == QuestStatus::Claimed => {
                        obtained.push((event.id.clone(), badge.group_id.clone()));
                    }
                    Some(last)
                        if badge.required_minutes > 0
                            && told.unwrap_or(last.minutes) < next.minutes =>
                    {
                        moved.push(Moved {
                            event_id: event.id.clone(),
                            group_id: badge.group_id.clone(),
                            text: format!(
                                "{}: {}/{} min ({})",
                                badge.badge.title,
                                next.minutes,
                                badge.required_minutes,
                                event.channel.display_name
                            ),
                            previous: told.unwrap_or(last.minutes),
                            current: next.minutes,
                            required: badge.required_minutes,
                        });
                    }
                    _ => {}
                }
            }
        }

        self.creators.progress = progress;

        for moved in moved {
            let event = self
                .emit(EventKind::DropProgress, moved.text)
                .context(EventContext {
                    current: Some(moved.current),
                    previous_minutes: Some(moved.previous),
                    required: Some(moved.required),
                    ..EventContext::drop(&moved.event_id, &moved.group_id)
                });

            self.publish(event);
        }

        for (event_id, group_id) in obtained {
            self.creator_badge_obtained(&event_id, &group_id);
        }

        Ok(())
    }

    pub(super) fn creator_badge_obtained(&mut self, event_id: &str, group_id: &str) {
        let Some((event, badge)) = self.creators.badge(event_id, group_id) else {
            return;
        };
        let context = badge_context(event, badge);

        self.creators.refused.remove(group_id);
        self.creators
            .progress
            .entry(group_id.to_owned())
            .or_default()
            .status = QuestStatus::Claimed;

        if let Some(drop) = self
            .campaigns
            .get_mut(event_id)
            .and_then(|campaign| campaign.drops.iter_mut().find(|drop| drop.id == group_id))
        {
            drop.claimed = true;
            drop.instance_id = None;
        }

        let event = self
            .emit(EventKind::CreatorBadgeObtained, String::new())
            .context(context);

        self.publish(event);
    }

    // ! One by one, never counted with the Drops ready beside it: each names its own chat.
    pub(super) fn creator_badge_ready(
        &mut self,
        waiting: &WaitingDrop,
        reminder: bool,
    ) -> Option<MinerEvent> {
        let (event, badge) = self
            .creators
            .badge(&waiting.campaign_id, &waiting.drop_id)?;
        let context = EventContext {
            ends_at: Some(waiting.ends_at),
            reminder: Some(reminder),
            ..badge_context(event, badge)
        };

        Some(
            self.emit(EventKind::CreatorBadgeReady, String::new())
                .context(context),
        )
    }

    fn settle_ended(&mut self, now: tokio::time::Instant) {
        for ended in std::mem::take(&mut self.creators.ended) {
            let told_at = self.creators.told_at.get(&ended.event.id);

            if told_at.is_some_and(|at| *at >= ended.since) {
                self.tell_event_over(&ended.event);
            } else if now.duration_since(ended.since) >= ENDED_KEPT {
                self.tell_event_unsettled(&ended.event);
            } else {
                self.creators.ended.push(ended);
            }
        }
    }

    // ! Twitch never answered: its badge may be obtained as well as lost.
    fn tell_event_unsettled(&mut self, over: &CreatorEvent) {
        for badge in &over.badges {
            if self.creators.at_stake(badge).is_none() {
                continue;
            }

            let event = self
                .emit(EventKind::Info, String::new())
                .context(EventContext {
                    notice: Some(Notice::CreatorEventUnsettled),
                    miner: Some(MinerKind::Badges),
                    ..badge_context(over, badge)
                });

            self.publish(event);
        }
    }

    // ! Stopped early by its channel or not: what was watched, or left to claim, is gone with it.
    fn tell_event_over(&mut self, over: &CreatorEvent) {
        for badge in &over.badges {
            let Some(minutes) = self.creators.at_stake(badge) else {
                continue;
            };
            let event = self
                .emit(EventKind::CreatorBadgeLost, String::new())
                .context(EventContext {
                    current: Some(minutes),
                    required: Some(badge.required_minutes),
                    ..badge_context(over, badge)
                });

            self.publish(event);
        }
    }

    pub(super) fn creator_campaigns(&self) -> Vec<Campaign> {
        let followed: HashSet<&str> = self
            .followed
            .iter()
            .map(|channel| channel.id.as_str())
            .collect();

        self.creators
            .events
            .iter()
            .map(|event| {
                let mut campaign = event.to_campaign(
                    &self.id,
                    followed.contains(event.channel.id.as_str()),
                    &self.creators.progress,
                );

                for drop in &mut campaign.drops {
                    if self.creators.refused.contains(&drop.id) {
                        drop.instance_id = None;
                    }

                    // ! A live update can be ahead of the last progress read.
                    drop.current_minutes = self
                        .campaigns
                        .get(&event.id)
                        .and_then(|known| known.drops.iter().find(|old| old.id == drop.id))
                        .map_or(drop.current_minutes, |old| {
                            drop.current_minutes.max(old.current_minutes)
                        });
                }

                campaign
            })
            .collect()
    }

    pub(super) fn join_creators(&mut self) {
        let campaigns = self.creator_campaigns();

        self.campaigns.retain(|_, campaign| !campaign.of_creator());
        self.campaigns.extend(
            campaigns
                .into_iter()
                .map(|campaign| (campaign.id.clone(), campaign)),
        );
    }

    async fn read_creator_streams(&mut self) -> Result<()> {
        let logins: Vec<String> = self
            .creators
            .events
            .iter()
            .filter(|event| {
                event.live
                    && !self.streamer_channels.contains_key(&event.channel.login)
                    && event.badges.iter().any(|badge| {
                        badge.required_minutes > 0 && !self.creators.earned(&badge.group_id)
                    })
            })
            .map(|event| event.channel.login.clone())
            .collect();

        if let Some(read) = self.read_channels(&logins).await? {
            self.creators.channels = read
                .into_iter()
                .map(|channel| (channel.id.clone(), channel))
                .collect();
        }

        Ok(())
    }

    // ! Each event's own channel is its only stream, on whatever category: it never goes through
    // the directories the other campaigns' channels come from.
    pub(super) fn place_creators(&mut self) {
        for campaign in self.campaigns.values_mut() {
            let Some(creator) = &mut campaign.creator else {
                continue;
            };

            creator.banned = self.channel_bans.contains_key(&creator.id);
            creator.progress_read = self.creators.told_lately(&campaign.id);
            let channel = self
                .streamer_channels
                .get(&creator.login)
                .or_else(|| self.creators.channels.get(&creator.id));

            if let Some(channel) = channel {
                creator.live = channel.live;
            }

            self.live_by_campaign.insert(
                campaign.id.clone(),
                channel
                    .filter(|channel| channel.live)
                    .cloned()
                    .into_iter()
                    .collect(),
            );
        }
    }
}
