// ! When Twitch rotates a hash the error is `PersistedQueryNotFound`: update
// it here. Until then `fallback_text` answers for the queries it knows.

use serde_json::{json, Value};

pub const FOLLOWS_PAGE: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Inventory,
    DropProgress,
    GameDirectory,
    StreamInfo,
    PlaybackAccessToken,
    ClaimDrop,
    ChannelPointsContext,
    ClaimCommunityPoints,
    ClaimMoment,
    JoinRaid,
    MakePrediction,
    RewardList,
    ContributeCommunityGoal,
    UserPointsContribution,
    ChannelFollows,
    SearchSuggestions,
    AvailableDrops,
    DropCurrentSession,
    CustomRewards,
    RedeemCustomReward,
    Quests,
    QuestProgress,
    QuestCampaignProgress,
    OwnedBadges,
    SelectBadge,
    QuestTracks,
    DropGroupTypes,
    TrackSelections,
    SetTrackSelection,
    EarnedChests,
    ChannelBans,
    CurrentUser,
    ChannelNames,
    StreamStarts,
    CreatorEvents,
    CreatorEvent,
    CreatorEventProgress,
    ChannelBadges,
    OneChannelBadges,
    MissedStreamRecordings,
}

// ! Twitch has no persisted query of ours for these: the TV client may send
// the query's text.
const QUESTS_QUERY: &str = "query Quests { rewardCampaignsAvailableToUser { id name brand startsAt endsAt summary externalURL aboutURL isSitewide game { id displayName slug boxArtURL } image { image1xURL } rewardGroups { id unlockRequirements { minuteWatchedGoal subsGoal turboSubsGoal eventTriggerGoal } categories { id displayName slug boxArtURL } rewards { id name thumbnailImage { image1xURL } } } } }";

const QUEST_PROGRESS_QUERY: &str = "query QuestProgress { currentUser { login selectedBadge { setID version title imageURL } inventory { viewerRewardDropCampaignsInProgress { id rewardGroups { id name track lane progressCriteria { repeatableConfig { repeatableTimes resetIntervalSeconds } } self { status currentMinutesWatched currentSubs grantCount nextEligibleAt currentWindow { expiresAt } } rewards { id dropDetail { badge { setID version title imageURL } } } } } completedRewardCampaigns { id } } } }";

// ! The same progress, one campaign at a time: for some accounts Twitch never manages to read it all
// at once.
const QUEST_CAMPAIGN_PROGRESS_QUERY: &str = "query QuestCampaignProgress($id: ID!) { dropsCampaign(id: $id) { id rewardGroups { id name track lane progressCriteria { repeatableConfig { repeatableTimes resetIntervalSeconds } } self { status currentMinutesWatched currentSubs grantCount nextEligibleAt currentWindow { expiresAt } } rewards { id dropDetail { badge { setID version title imageURL } } } } } }";

// ! Every lane of a campaign's tracks, the groups not started included: the progress names only
// the groups the account has begun. A reward's `POOL` kind names a chest.
// ! A Drops campaign's reward groups (a time-based drop's id is its group's) with the kind of
// requirement the inventory does not tell: only `EVENT_TRIGGERED` changes how a drop is read.
const DROP_GROUP_TYPES_QUERY: &str = "query DropGroupTypes($id: ID!) { dropsCampaign(id: $id) { id rewardGroups { id progressCriteria { requirementType } } } }";

// ! What the account has of one campaign: Twitch answers it while it refuses the whole inventory.
const DROP_PROGRESS_QUERY: &str = "query DropProgress($id: ID!) { dropsCampaign(id: $id) { id rewardGroups { id self { status currentMinutesWatched currentSubs } } } }";

const QUEST_TRACKS_QUERY: &str = "query QuestTracks($id: ID!) { dropsCampaign(id: $id) { id rewardGroups { id track lane progressCriteria { repeatableConfig { repeatableTimes resetIntervalSeconds } } rewards { id distributionType } } } }";

// ! The site's own `BadgeCollectionEarnedRewards`: a chest the account holds unopened is listed
// with its `pool`. Twitch sends every reward, past the 100 asked.
const EARNED_CHESTS_QUERY: &str = "query EarnedChests { currentUser { id inventory { earnedDropRewards(first: 100) { edges { node { item { id pool { id } } } } } } } }";

const TRACK_SELECTIONS_QUERY: &str =
    "query TrackSelections($tracks: [ID!]!) { trackSelections(tracks: $tracks) { track lane } }";

const SET_TRACK_SELECTION_MUTATION: &str = "mutation SetTrackSelection($input: SetTrackSelectionInput!) { setTrackSelection(input: $input) { error } }";

const OWNED_BADGES_QUERY: &str = "query OwnedBadges($login: String!) { channelViewer(userLogin: $login, channelLogin: $login) { earnedBadges { setID version title imageURL } } }";

const SELECT_BADGE_MUTATION: &str = "mutation SelectBadge($input: SelectGlobalBadgeInput!) { selectGlobalBadge(input: $input) { user { selectedBadge { setID version title imageURL } } } }";

// ! The signed-in account's own ban or timeout in each channel (`self` is
// the viewer's relation to that user): `banStatus` is null when none holds.
const CHANNEL_BANS_QUERY: &str = "query ChannelBans($ids: [ID!]) { users(ids: $ids) { id self { banStatus { isPermanent expiresAt } } } }";

// ! The signed-in account's own names and picture, at the width the sign-in's channel read stores.
const CURRENT_USER_QUERY: &str =
    "query CurrentUser { currentUser { login displayName profileImageURL(width: 150) } }";

const CHANNEL_NAMES_QUERY: &str =
    "query ChannelNames($ids: [ID!]) { users(ids: $ids) { id login displayName } }";

// ! The live channels' answers of `StreamInfo` leave the start out.
const STREAM_STARTS_QUERY: &str =
    "query StreamStarts($ids: [ID!]) { users(ids: $ids) { id stream { id createdAt } } }";

// ! What a channel's badge event says, whether listed by its channel or read by its id.
macro_rules! creator_event {
    ($head:literal, $tail:literal) => {
        concat!(
            $head,
            " { id name status startAt endAt imageURL rewardGroups { id leaderboardConfig { maxWinners reward { id name dropDetail { badge { setID version title imageURL(size: QUADRUPLE) } } } } progressCriteria { requirementType requirements { minutesWatched subs } channels { id login displayName profileImageURL(width: 150) stream { id } } } rewards { id name dropDetail { badge { setID version title imageURL(size: QUADRUPLE) } } } } } ",
            $tail
        )
    };
}

const CREATOR_EVENTS_QUERY: &str = creator_event!(
    "query CreatorEvents($channels: [ID!]!) { channelOwnedDropCampaigns(channelIDs: $channels) { campaigns",
    "} }"
);

const CREATOR_EVENT_QUERY: &str =
    creator_event!("query CreatorEvent($id: ID!) { dropsCampaign(id: $id)", "}");

const CREATOR_EVENT_PROGRESS_QUERY: &str = "query CreatorEventProgress($id: ID!) { dropsCampaign(id: $id) { id rewardGroups { id self { status currentMinutesWatched currentSubs } } } }";

const CHANNEL_BADGES_QUERY: &str = "query ChannelBadges($channels: [ID!]) { users(ids: $channels) { id broadcastBadges { setID } } }";

const ONE_CHANNEL_BADGES_QUERY: &str = "query OneChannelBadges($login: String!, $viewer: String!) { user(login: $login) { id self { bitsBadge { totalBits } subscriptionTenure(tenureMethod: CUMULATIVE) { months } subscriptionGiftCount } broadcastBadges { setID version title imageURL(size: QUADRUPLE) } settings { leaderboard { isSubGiftEnabled isCheerEnabled timePeriod } } } channelViewer(userLogin: $viewer, channelLogin: $login) { earnedBadges { setID version } } }";

// ! What a stream missed by the account left to watch: the clips made of it, newest and most seen
// (a large channel has more in a day than one list holds), and its replay.
const MISSED_STREAM_RECORDINGS_QUERY: &str = "query MissedStreamRecordings($channelID: ID!) { user(id: $channelID) { id recent: clips(first: 100, criteria: {filter: LAST_DAY, sort: CREATED_AT_DESC}) { edges { node { id slug durationSeconds broadcast { id } } } } popular: clips(first: 100, criteria: {filter: LAST_DAY, sort: VIEWS_DESC}) { edges { node { id slug durationSeconds broadcast { id } } } } videos(first: 20, type: ARCHIVE, sort: TIME) { edges { node { id lengthSeconds broadcastIdentifier { id } self { isRestricted } } } } } }";

// ! The texts behind the hashes, as Twitch's own site writes them, cut to what is read here.
const STREAM_INFO_QUERY: &str = "query VideoPlayerStreamInfoOverlayChannel($channel: String) { user(login: $channel) { id login displayName profileImageURL(width: 150) broadcastSettings { id title game { id displayName name slug } } stream { id viewersCount } } }";

const PLAYBACK_ACCESS_TOKEN_QUERY: &str = "query PlaybackAccessToken($login: String!, $isLive: Boolean!, $vodID: ID!, $isVod: Boolean!, $playerType: String!, $platform: String!) { streamPlaybackAccessToken(channelName: $login, params: {platform: $platform, playerBackend: \"mediaplayer\", playerType: $playerType}) @include(if: $isLive) { value signature authorization { isForbidden forbiddenReasonCode } } videoPlaybackAccessToken(id: $vodID, params: {platform: $platform, playerBackend: \"mediaplayer\", playerType: $playerType}) @include(if: $isVod) { value signature } }";

const CLAIM_DROP_MUTATION: &str = "mutation DropsPage_ClaimDropRewards($dropInstanceID: ID!) { claimDropRewards(input: {dropInstanceID: $dropInstanceID}) { status dropInstanceID isUserAccountConnected } }";

const CLAIM_COMMUNITY_POINTS_MUTATION: &str = "mutation ClaimCommunityPoints($input: ClaimCommunityPointsInput!) { claimCommunityPoints(input: $input) { claim { id } currentPoints error { code } } }";

const JOIN_RAID_MUTATION: &str =
    "mutation JoinRaid($input: JoinRaidInput!) { joinRaid(input: $input) { raidID } }";

const MAKE_PREDICTION_MUTATION: &str = "mutation MakePrediction($input: MakePredictionInput!) { makePrediction(input: $input) { error { code } } }";

const REWARD_LIST_QUERY: &str = "query RewardList($channelID: ID!, $shouldIncludeAllSuspendedStreaks: Boolean) { channel(id: $channelID) { id self { id watchStreakMilestone(shouldIncludeAllSuspendedStreaks: $shouldIncludeAllSuspendedStreaks) { watchStreakMilestone { id value category achievementTimestamp } watchStreakThreshold watchStreakCopoBonus state missedStreams { broadcastIdentifiers { id } } expiresAt } } } }";

const CONTRIBUTE_GOAL_MUTATION: &str = "mutation ContributeCommunityPointsCommunityGoal($input: ContributeCommunityPointsCommunityGoalInput!) { contributeCommunityPointsCommunityGoal(input: $input) { error { code } } }";

const USER_CONTRIBUTION_QUERY: &str = "query UserPointsContribution($channelLogin: String!) { user(login: $channelLogin) { id channel { id self { id communityPoints { goalContributions { goal { id } userPointsContributedThisStream } } } } } }";

const INVENTORY_QUERY: &str = "query Inventory { currentUser { id inventory { dropCampaignsInProgress { id name status startAt endAt imageURL accountLinkURL self { isAccountConnected } game { id name slug boxArtURL } allow { channels { id name displayName } } timeBasedDrops { id name startAt endAt requiredMinutesWatched requiredSubs preconditionDrops { id } benefitEdges { benefit { id name imageAssetURL distributionType } } self { hasPreconditionsMet currentMinutesWatched currentSubs isClaimed dropInstanceID } } } gameEventDrops { id name lastAwardedAt totalCount } } } }";

const GAME_DIRECTORY_QUERY: &str = "query DirectoryPage_Game($slug: String!, $limit: Int, $options: GameStreamOptions) { game(slug: $slug) { id name displayName slug streams(first: $limit, options: $options) { edges { node { id title viewersCount game { id name displayName slug boxArtURL } broadcaster { id login displayName profileImageURL(width: 50) } } } } } }";

const AVAILABLE_DROPS_QUERY: &str = "query DropsHighlightService_AvailableDrops($channelID: ID!) { channel(id: $channelID) { id viewerDropCampaigns { id } } }";

const POINTS_CONTEXT_QUERY: &str = "query ChannelPointsContext($channelLogin: String!) { community: user(login: $channelLogin) { id channel { id self { id communityPoints { balance availableClaim { id } activeMultipliers { reasonCode factor } } } communityPointsSettings { isEnabled name image { url url2x url4x } goals { id title amountNeeded pointsContributed perStreamUserMaximumContribution status isInStock } } } } }";

const CUSTOM_REWARDS_QUERY: &str = "query ChannelPointsContext($channelLogin: String!) { community: user(login: $channelLogin) { id channel { id self { id communityPoints { balance } } communityPointsSettings { name image { url url2x url4x } customRewards { id title prompt cost backgroundColor image { url url2x url4x } defaultImage { url url2x url4x } isEnabled isPaused isInStock isUserInputRequired cooldownExpiresAt globalCooldownSetting { isEnabled globalCooldownSeconds } } } } } }";

const SEARCH_SUGGESTIONS_QUERY: &str = "query SearchTray_SearchSuggestions($queryFragment: String!, $requestID: ID, $withOfflineChannelContent: Boolean) { searchSuggestions(queryFragment: $queryFragment, requestID: $requestID, withOfflineChannelContent: $withOfflineChannelContent) { edges { node { id text content { __typename ... on SearchSuggestionChannel { id login isLive isVerified profileImageURL(width: 50) } ... on SearchSuggestionCategory { id boxArtURL(width: 60, height: 80) game { id slug } } } } } } }";

impl Operation {
    // ! The answer still says who the viewer is and what they completed, the only trace of a reward
    // given: the progress Twitch failed to read is asked for another way (`TwitchClient::quests`,
    // `AccountMiner::read_by_campaign`). Any other part lost would show an earned campaign as one
    // to begin.
    pub(super) fn kept_beside(self, body: &Value) -> bool {
        let inventory = &body["data"]["currentUser"]["inventory"];

        match self {
            Self::Inventory => inventory["gameEventDrops"].is_array(),
            Self::QuestProgress => {
                inventory["viewerRewardDropCampaignsInProgress"].is_null()
                    && inventory["completedRewardCampaigns"].is_array()
            }
            _ => false,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "Inventory",
            Self::DropProgress => "DropProgress",
            Self::GameDirectory => "DirectoryPage_Game",
            Self::StreamInfo => "VideoPlayerStreamInfoOverlayChannel",
            Self::PlaybackAccessToken => "PlaybackAccessToken",
            Self::ClaimDrop => "DropsPage_ClaimDropRewards",
            Self::ChannelPointsContext => "ChannelPointsContext",
            Self::ClaimCommunityPoints => "ClaimCommunityPoints",
            Self::ClaimMoment => "CommunityMomentCallout_Claim",
            Self::JoinRaid => "JoinRaid",
            Self::MakePrediction => "MakePrediction",
            Self::RewardList => "RewardList",
            Self::ContributeCommunityGoal => "ContributeCommunityPointsCommunityGoal",
            Self::UserPointsContribution => "UserPointsContribution",
            Self::ChannelFollows => "ChannelFollows",
            Self::SearchSuggestions => "SearchTray_SearchSuggestions",
            Self::AvailableDrops => "DropsHighlightService_AvailableDrops",
            Self::DropCurrentSession => "DropCurrentSessionContext",
            // ! The web player's version of the same query, the one tested
            // for the custom rewards; the mining keeps its own.
            Self::CustomRewards => "ChannelPointsContext",
            Self::RedeemCustomReward => "RedeemCustomReward",
            Self::Quests => "Quests",
            Self::QuestProgress => "QuestProgress",
            Self::QuestCampaignProgress => "QuestCampaignProgress",
            Self::OwnedBadges => "OwnedBadges",
            Self::SelectBadge => "SelectBadge",
            Self::QuestTracks => "QuestTracks",
            Self::DropGroupTypes => "DropGroupTypes",
            Self::TrackSelections => "TrackSelections",
            Self::SetTrackSelection => "SetTrackSelection",
            Self::EarnedChests => "EarnedChests",
            Self::ChannelBans => "ChannelBans",
            Self::CurrentUser => "CurrentUser",
            Self::ChannelNames => "ChannelNames",
            Self::StreamStarts => "StreamStarts",
            Self::CreatorEvents => "CreatorEvents",
            Self::CreatorEvent => "CreatorEvent",
            Self::CreatorEventProgress => "CreatorEventProgress",
            Self::ChannelBadges => "ChannelBadges",
            Self::OneChannelBadges => "OneChannelBadges",
            Self::MissedStreamRecordings => "MissedStreamRecordings",
        }
    }

    fn text(self) -> Option<&'static str> {
        match self {
            Self::DropProgress => Some(DROP_PROGRESS_QUERY),
            Self::Quests => Some(QUESTS_QUERY),
            Self::QuestProgress => Some(QUEST_PROGRESS_QUERY),
            Self::QuestCampaignProgress => Some(QUEST_CAMPAIGN_PROGRESS_QUERY),
            Self::OwnedBadges => Some(OWNED_BADGES_QUERY),
            Self::SelectBadge => Some(SELECT_BADGE_MUTATION),
            Self::QuestTracks => Some(QUEST_TRACKS_QUERY),
            Self::DropGroupTypes => Some(DROP_GROUP_TYPES_QUERY),
            Self::TrackSelections => Some(TRACK_SELECTIONS_QUERY),
            Self::SetTrackSelection => Some(SET_TRACK_SELECTION_MUTATION),
            Self::EarnedChests => Some(EARNED_CHESTS_QUERY),
            Self::ChannelBans => Some(CHANNEL_BANS_QUERY),
            Self::CurrentUser => Some(CURRENT_USER_QUERY),
            Self::ChannelNames => Some(CHANNEL_NAMES_QUERY),
            Self::StreamStarts => Some(STREAM_STARTS_QUERY),
            Self::CreatorEvents => Some(CREATOR_EVENTS_QUERY),
            Self::CreatorEvent => Some(CREATOR_EVENT_QUERY),
            Self::CreatorEventProgress => Some(CREATOR_EVENT_PROGRESS_QUERY),
            Self::ChannelBadges => Some(CHANNEL_BADGES_QUERY),
            Self::OneChannelBadges => Some(ONE_CHANNEL_BADGES_QUERY),
            Self::MissedStreamRecordings => Some(MISSED_STREAM_RECORDINGS_QUERY),
            _ => None,
        }
    }

    fn fallback_text(self) -> Option<&'static str> {
        match self {
            Self::StreamInfo => Some(STREAM_INFO_QUERY),
            Self::PlaybackAccessToken => Some(PLAYBACK_ACCESS_TOKEN_QUERY),
            Self::ClaimDrop => Some(CLAIM_DROP_MUTATION),
            Self::ClaimCommunityPoints => Some(CLAIM_COMMUNITY_POINTS_MUTATION),
            Self::JoinRaid => Some(JOIN_RAID_MUTATION),
            Self::MakePrediction => Some(MAKE_PREDICTION_MUTATION),
            Self::RewardList => Some(REWARD_LIST_QUERY),
            Self::ContributeCommunityGoal => Some(CONTRIBUTE_GOAL_MUTATION),
            Self::UserPointsContribution => Some(USER_CONTRIBUTION_QUERY),
            Self::Inventory => Some(INVENTORY_QUERY),
            Self::GameDirectory => Some(GAME_DIRECTORY_QUERY),
            Self::AvailableDrops => Some(AVAILABLE_DROPS_QUERY),
            Self::ChannelPointsContext => Some(POINTS_CONTEXT_QUERY),
            Self::CustomRewards => Some(CUSTOM_REWARDS_QUERY),
            Self::SearchSuggestions => Some(SEARCH_SUGGESTIONS_QUERY),
            _ => None,
        }
    }

    // ! A request, or a batch of them, whose hash Twitch refused, sent again with its query's text.
    pub(super) fn as_text(self, body: &Value) -> Option<Value> {
        let text = self.fallback_text()?;

        Some(match body {
            Value::Array(requests) => requests
                .iter()
                .map(|request| self.text_request(text, request))
                .collect(),
            request => self.text_request(text, request),
        })
    }

    fn text_request(self, text: &str, request: &Value) -> Value {
        let mut variables = match self {
            Self::ClaimDrop => request["variables"]["input"].clone(),
            _ => request["variables"].clone(),
        };

        // ! A text names the variables it takes: one more than these would refuse it.
        if let Some(variables) = variables.as_object_mut() {
            variables.retain(|name, _| text.contains(&format!("${name}:")));
        }

        json!({
            "operationName": self.name(),
            "query": text,
            "variables": variables,
        })
    }

    pub fn hash(self) -> &'static str {
        match self {
            Self::Inventory => "d86775d0ef16a63a33ad52e80eaff963b2d5b72fada7c991504a57496e1d8e4b",
            Self::GameDirectory => {
                "cb5dc816e139dcb8a118f14b4b677d59abc224a4b016c4bc2bb00a47fe0ddec4"
            }
            Self::StreamInfo => "198492e0857f6aedead9665c81c5a06d67b25b58034649687124083ff288597d",
            Self::PlaybackAccessToken => {
                "ed230aa1e33e07eebb8928504583da78a5173989fadfb1ac94be06a04f3cdbe9"
            }
            Self::ClaimDrop => "a455deea71bdc9015b78eb49f4acfbce8baa7ccbedd28e549bb025bd0f751930",
            Self::ChannelPointsContext => {
                "7fe050e3761eb2cf258d70ee1a21cbd76fa8cf3d7e7b12fc437e7029d446b5e3"
            }
            Self::ClaimCommunityPoints => {
                "46aaeebe02c99afdf4fc97c7c0cba964124bf6b0af229395f1f6d1feed05b3d0"
            }
            Self::ClaimMoment => "e2d67415aead910f7f9ceb45a77b750a1e1d9622c936d832328a0689e054db62",
            Self::JoinRaid => "c6a332a86d1087fbbb1a8623aa01bd1313d2386e7c63be60fdb2d1901f01a4ae",
            Self::MakePrediction => {
                "b44682ecc88358817009f20e69d75081b1e58825bb40aa53d5dbadcc17c881d8"
            }
            Self::RewardList => "0b1471876d7647993731b9e3c6a13bf304c67fb31d07f06a945d42286ee377c4",
            Self::UserPointsContribution => {
                "23ff2c2d60708379131178742327ead913b93b1bd6f665517a6d9085b73f661f"
            }
            Self::ContributeCommunityGoal => {
                "5774f0ea5d89587d73021a2e03c3c44777d903840c608754a1be519f51e37bb6"
            }
            Self::ChannelFollows => {
                "eecf815273d3d949e5cf0085cc5084cd8a1b5b7b6f7990cf43cb0beadf546907"
            }
            Self::SearchSuggestions => {
                "1d2cd6ae289d7baa682ef4437ab010c8ea42749ebb81c052f87a8a857ea93378"
            }
            Self::AvailableDrops => {
                "9a62a09bce5b53e26e64a671e530bc599cb6aab1e5ba3cbd5d85966d3940716f"
            }
            Self::DropCurrentSession => {
                "4d06b702d25d652afb9ef835d2a550031f1cf762b193523a92166f40ea3d142b"
            }
            Self::CustomRewards => {
                "374314de591e69925fce3ddc2bcf085796f56ebb8cad67a0daa3165c03adc345"
            }
            Self::RedeemCustomReward => {
                "d56249a7adb4978898ea3412e196688d4ac3cea1c0c2dfd65561d229ea5dcc42"
            }
            Self::DropProgress
            | Self::Quests
            | Self::QuestProgress
            | Self::QuestCampaignProgress
            | Self::OwnedBadges
            | Self::SelectBadge
            | Self::QuestTracks
            | Self::DropGroupTypes
            | Self::TrackSelections
            | Self::SetTrackSelection
            | Self::EarnedChests
            | Self::ChannelBans
            | Self::CurrentUser
            | Self::ChannelNames
            | Self::StreamStarts
            | Self::CreatorEvents
            | Self::CreatorEvent
            | Self::CreatorEventProgress
            | Self::ChannelBadges
            | Self::OneChannelBadges
            | Self::MissedStreamRecordings => "",
        }
    }

    pub fn request(self, mut variables: Value) -> Value {
        if !variables.is_object() {
            variables = json!({});
        }

        match self {
            Self::Inventory => variables["fetchRewardCampaigns"] = json!(false),
            Self::PlaybackAccessToken => {
                variables["isLive"] = json!(true);
                variables["isVod"] = json!(false);
                variables["vodID"] = json!("");
                variables["platform"] = json!("web");
                variables["playerType"] = json!("site");
            }
            Self::RewardList => {
                variables["shouldIncludeAllSuspendedStreaks"] = json!(false);
            }
            Self::ChannelFollows => {
                variables["limit"] = json!(FOLLOWS_PAGE);
                variables["order"] = json!("ASC");
            }
            Self::DropCurrentSession => variables["channelLogin"] = json!(""),
            Self::CustomRewards => {
                variables["includeGoalTypes"] = json!(["CREATOR", "BOOST"]);
            }
            _ => {}
        }

        if let Some(query) = self.text() {
            return json!({
                "operationName": self.name(),
                "query": query,
                "variables": variables,
            });
        }

        json!({
            "operationName": self.name(),
            "variables": variables,
            "extensions": {"persistedQuery": {"version": 1, "sha256Hash": self.hash()}}
        })
    }
}

// ! `DROPS_ENABLED` is the broadcaster's own toggle for classic per-game Drops:
// irrelevant to a sitewide Twitch event, where any live channel of the
// category counts regardless of it, so a sitewide read leaves it out.
pub fn directory_variables(slug: &str, limit: usize, drops_enabled: bool) -> Value {
    let system_filters: &[&str] = if drops_enabled {
        &["DROPS_ENABLED"]
    } else {
        &[]
    };

    json!({
        "limit": limit, "slug": slug, "imageWidth": 50, "includeCostreaming": false,
        "options": {
            "broadcasterLanguages": [], "freeformTags": null, "includeRestricted": ["SUB_ONLY_LIVE"],
            "recommendationsContext": {"platform": "web"}, "sort": "RELEVANCE",
            "systemFilters": system_filters, "tags": [], "requestID": "JIRA-VXP-2397"
        },
        "sortTypeIsRecency": false
    })
}
