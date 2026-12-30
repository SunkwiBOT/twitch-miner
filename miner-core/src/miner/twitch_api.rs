use std::collections::HashMap;
use std::net::IpAddr;

use jiff::Timestamp;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::domain::{BadgeRef, Category, Channel, TrackLane, WatchStreak};
use crate::error::Result;
use crate::spam::SpamReward;
use crate::twitch::auth::{self, TokenSet, Validation};
use crate::twitch::channels::{BatchRead, FollowsRead, Profile};
use crate::twitch::chat::Chat;
use crate::twitch::creator_badges::{CreatorEvent, EventProgress, EventState};
use crate::twitch::drops::{ClaimOutcome, DropSession, Inventory};
use crate::twitch::playback::Playback;
use crate::twitch::points::{Goal, PointsContext};
use crate::twitch::pubsub::{PubSub, PubSubEvent};
use crate::twitch::quests::QuestsRead;
use crate::twitch::recordings::{PlayerReport, Recording};
use crate::twitch::rewards::RewardsContext;
use crate::twitch::spade;
use crate::twitch::TwitchClient;

pub(crate) trait TwitchApi {
    async fn validate(&self) -> Result<Option<Validation>>;

    async fn refresh_tokens(&self, refresh_token: &str) -> Result<TokenSet>;

    async fn profile(&self) -> Result<Profile>;

    fn set_login(&mut self, login: &str);

    async fn inventory(&self, refusing: bool) -> Result<Inventory>;

    async fn drop_progress(
        &self,
        campaign_ids: &[String],
    ) -> Result<HashMap<String, Option<EventProgress>>>;

    async fn claim_drop(&self, instance_id: &str) -> Result<ClaimOutcome>;

    async fn drop_session(&self, channel_id: &str) -> Result<Option<DropSession>>;

    async fn quests(&self, listed: &[String]) -> Result<QuestsRead>;

    async fn creator_events(&self, channel_ids: &[String]) -> Result<Vec<CreatorEvent>>;

    async fn badged_channels(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Option<Vec<String>>>>;

    async fn creator_event_states(
        &self,
        event_ids: &[String],
    ) -> Result<HashMap<String, EventState>>;

    async fn creator_event_progress(
        &self,
        event_ids: &[String],
    ) -> Result<HashMap<String, Option<EventProgress>>>;

    async fn select_badge(&self, badge: &BadgeRef) -> Result<Option<BadgeRef>>;

    async fn select_lane(&self, lane: &TrackLane) -> Result<Option<String>>;

    async fn category_directory(
        &self,
        category: &Category,
        drops_enabled: bool,
    ) -> Result<Vec<Channel>>;

    async fn channels(&self, logins: &[String]) -> Result<BatchRead>;

    async fn follows(&self, max: usize) -> Result<FollowsRead>;

    async fn available_drops(&self, channel_ids: &[String])
        -> Result<HashMap<String, Vec<String>>>;

    async fn channel_bans(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Option<Timestamp>>>;

    // ! `ErrorCode::DataBlocked`, told by the calls already made.
    fn data_blocked(&self) -> bool;

    async fn points_context(&self, login: &str) -> Result<Option<PointsContext>>;

    async fn watch_streak(&self, login: &str, channel_id: &str) -> Result<Option<WatchStreak>>;

    async fn recordings(&self, channel_id: &str) -> Result<Vec<Recording>>;

    async fn report_recording(
        &self,
        beacon: &Url,
        channel: &Channel,
        recording: &Recording,
        session: &str,
        at: u64,
        report: PlayerReport,
    ) -> Result<bool>;

    async fn stream_starts(&self, channel_ids: &[String]) -> Result<HashMap<String, Timestamp>>;

    async fn claim_bonus(&self, channel_id: &str, claim_id: &str) -> Result<Option<i64>>;

    async fn claim_moment(&self, moment_id: &str) -> Result<()>;

    async fn join_raid(&self, raid_id: &str) -> Result<()>;

    async fn make_prediction(&self, event_id: &str, outcome_id: &str, points: i64) -> Result<()>;

    async fn community_goals(&self, login: &str) -> Result<Vec<Goal>>;

    async fn goal_contributions(&self, login: &str) -> Result<HashMap<String, i64>>;

    async fn contribute_goal(&self, channel_id: &str, goal_id: &str, amount: i64) -> Result<()>;

    async fn custom_rewards(&self, login: &str) -> Result<Option<RewardsContext>>;

    async fn redeem_reward(&self, channel_id: &str, reward: &SpamReward) -> Result<Option<String>>;

    async fn resolve_beacon(&self, login: &str) -> Result<Url>;

    async fn send_minute_watched(&self, beacon: &Url, channel: &Channel) -> Result<bool>;

    async fn beacon_blocked_by(&self, beacon: &Url) -> Option<IpAddr>;

    async fn poll_playback(&self, playback: &mut Playback) -> Result<usize>;

    fn start_pubsub(&self, events: mpsc::Sender<PubSubEvent>, cancel: CancellationToken) -> PubSub;

    fn start_chat(&self, cancel: CancellationToken) -> Chat;
}

// ! `TwitchClient::name(self)` reaches the inherent method, which a path to the
// type picks before the trait's: these calls do not recurse.
impl TwitchApi for TwitchClient {
    async fn validate(&self) -> Result<Option<Validation>> {
        let token = self.token().await;

        auth::validate(&self.http, Some(&self.user_id), &self.identity, &token).await
    }

    async fn refresh_tokens(&self, refresh_token: &str) -> Result<TokenSet> {
        let tokens = auth::refresh(
            &self.http,
            Some(&self.user_id),
            &self.identity,
            refresh_token,
        )
        .await?;

        self.set_token(tokens.access_token.clone()).await;

        Ok(tokens)
    }

    async fn profile(&self) -> Result<Profile> {
        TwitchClient::profile(self).await
    }

    fn set_login(&mut self, login: &str) {
        login.clone_into(&mut self.login);
    }

    async fn inventory(&self, refusing: bool) -> Result<Inventory> {
        TwitchClient::inventory(self, refusing).await
    }

    async fn drop_progress(
        &self,
        campaign_ids: &[String],
    ) -> Result<HashMap<String, Option<EventProgress>>> {
        TwitchClient::drop_progress(self, campaign_ids).await
    }

    async fn claim_drop(&self, instance_id: &str) -> Result<ClaimOutcome> {
        TwitchClient::claim_drop(self, instance_id).await
    }

    async fn drop_session(&self, channel_id: &str) -> Result<Option<DropSession>> {
        TwitchClient::drop_session(self, channel_id).await
    }

    async fn quests(&self, listed: &[String]) -> Result<QuestsRead> {
        TwitchClient::quests(self, listed).await
    }

    async fn creator_events(&self, channel_ids: &[String]) -> Result<Vec<CreatorEvent>> {
        TwitchClient::creator_events(self, channel_ids).await
    }

    async fn badged_channels(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Option<Vec<String>>>> {
        TwitchClient::badged_channels(self, channel_ids).await
    }

    async fn creator_event_states(
        &self,
        event_ids: &[String],
    ) -> Result<HashMap<String, EventState>> {
        TwitchClient::creator_event_states(self, event_ids).await
    }

    async fn creator_event_progress(
        &self,
        event_ids: &[String],
    ) -> Result<HashMap<String, Option<EventProgress>>> {
        TwitchClient::creator_event_progress(self, event_ids).await
    }

    async fn select_badge(&self, badge: &BadgeRef) -> Result<Option<BadgeRef>> {
        TwitchClient::select_badge(self, badge).await
    }

    async fn select_lane(&self, lane: &TrackLane) -> Result<Option<String>> {
        TwitchClient::select_lane(self, lane).await
    }

    async fn category_directory(
        &self,
        category: &Category,
        drops_enabled: bool,
    ) -> Result<Vec<Channel>> {
        TwitchClient::category_directory(self, category, drops_enabled).await
    }

    async fn channels(&self, logins: &[String]) -> Result<BatchRead> {
        TwitchClient::channels(self, logins).await
    }

    async fn follows(&self, max: usize) -> Result<FollowsRead> {
        TwitchClient::follows(self, max).await
    }

    async fn available_drops(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Vec<String>>> {
        TwitchClient::available_drops(self, channel_ids).await
    }

    async fn channel_bans(
        &self,
        channel_ids: &[String],
    ) -> Result<HashMap<String, Option<Timestamp>>> {
        TwitchClient::channel_bans(self, channel_ids).await
    }

    fn data_blocked(&self) -> bool {
        self.http.reach.data_blocked()
    }

    async fn points_context(&self, login: &str) -> Result<Option<PointsContext>> {
        TwitchClient::points_context(self, login).await
    }

    async fn watch_streak(&self, login: &str, channel_id: &str) -> Result<Option<WatchStreak>> {
        TwitchClient::watch_streak(self, login, channel_id).await
    }

    async fn recordings(&self, channel_id: &str) -> Result<Vec<Recording>> {
        TwitchClient::recordings(self, channel_id).await
    }

    async fn report_recording(
        &self,
        beacon: &Url,
        channel: &Channel,
        recording: &Recording,
        session: &str,
        at: u64,
        report: PlayerReport,
    ) -> Result<bool> {
        TwitchClient::report_recording(self, beacon, channel, recording, session, at, report).await
    }

    async fn stream_starts(&self, channel_ids: &[String]) -> Result<HashMap<String, Timestamp>> {
        TwitchClient::stream_starts(self, channel_ids).await
    }

    async fn claim_bonus(&self, channel_id: &str, claim_id: &str) -> Result<Option<i64>> {
        TwitchClient::claim_bonus(self, channel_id, claim_id).await
    }

    async fn claim_moment(&self, moment_id: &str) -> Result<()> {
        TwitchClient::claim_moment(self, moment_id).await
    }

    async fn join_raid(&self, raid_id: &str) -> Result<()> {
        TwitchClient::join_raid(self, raid_id).await
    }

    async fn make_prediction(&self, event_id: &str, outcome_id: &str, points: i64) -> Result<()> {
        TwitchClient::make_prediction(self, event_id, outcome_id, points).await
    }

    async fn community_goals(&self, login: &str) -> Result<Vec<Goal>> {
        TwitchClient::community_goals(self, login).await
    }

    async fn goal_contributions(&self, login: &str) -> Result<HashMap<String, i64>> {
        TwitchClient::goal_contributions(self, login).await
    }

    async fn contribute_goal(&self, channel_id: &str, goal_id: &str, amount: i64) -> Result<()> {
        TwitchClient::contribute_goal(self, channel_id, goal_id, amount).await
    }

    async fn custom_rewards(&self, login: &str) -> Result<Option<RewardsContext>> {
        TwitchClient::custom_rewards(self, login).await
    }

    async fn redeem_reward(&self, channel_id: &str, reward: &SpamReward) -> Result<Option<String>> {
        TwitchClient::redeem_reward(self, channel_id, reward, None, || true).await
    }

    async fn resolve_beacon(&self, login: &str) -> Result<Url> {
        spade::resolve_beacon(self, login).await
    }

    async fn send_minute_watched(&self, beacon: &Url, channel: &Channel) -> Result<bool> {
        spade::send_minute_watched(self, beacon, channel).await
    }

    async fn beacon_blocked_by(&self, beacon: &Url) -> Option<IpAddr> {
        if self.http.proxied {
            return None;
        }

        spade::dns_block(beacon).await
    }

    async fn poll_playback(&self, playback: &mut Playback) -> Result<usize> {
        playback.poll(self).await
    }

    fn start_pubsub(&self, events: mpsc::Sender<PubSubEvent>, cancel: CancellationToken) -> PubSub {
        PubSub::start(self.clone(), events, cancel)
    }

    fn start_chat(&self, cancel: CancellationToken) -> Chat {
        Chat::start(self.clone(), cancel)
    }
}
