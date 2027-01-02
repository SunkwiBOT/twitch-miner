mod bans;
mod beside;
mod bets;
mod betting;
mod breaks;
mod channels;
mod claims;
mod creators;
mod daily;
mod drops_hold;
mod equip;
mod inventory;
mod listed;
mod milestones;
mod owned;
mod points;
mod profile;
mod publisher_links;
mod quest_offers;
mod ready;
mod refused_inventory;
mod registry;
mod session;
mod setaside;
mod shared_stats;
mod sheet;
mod slot_loop;
mod slots;
mod snapshot;
mod sockets;
mod streak_saves;
mod support;
mod unlinked;

pub(crate) use inventory::kept_claims_key;
pub(crate) use publisher_links::kept_links_key;
pub(crate) use ready::store_key as ready_drops_key;
pub(crate) use refused_inventory::kept_inventory_key;
pub(crate) use streak_saves::store_key as streak_saves_key;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use jiff::Timestamp;
use reqwest::StatusCode;
use tokio::sync::{broadcast, mpsc, oneshot, watch, RwLock};
use tokio_util::sync::CancellationToken;
use url::Url;

use super::channel_reads::ChannelReads;
use super::creator_events::CreatorEvents;
use super::record_event;
use super::twitch_api::TwitchApi;
use crate::api::{
    AccountSnapshot, AccountStats, AccountStatus, BeaconHost, BesideFallbackView, CampaignProgress,
    CommandAnswer, DropProgressView, DropState, LiveTransport, LiveUpdatesState, ReachedMilestone,
    SlotView, StreamerView, SupportRedeemResponse, SupportRewardView, FOLLOWS_MAX,
};
use crate::badges::{attach_badges, award_dates, mark_owned, BadgeCatalog, OwnedBadges};
use crate::catalog::Catalog;
use crate::config::{
    AccountSettings, BonusChests, CategoryEntry, ChatPresence, ExclusionList, ExclusionSide,
    FarmMasters, SlotsMode, StreamerSettings, SUPPORT_LOGIN,
};
use crate::daily_watch::{self, DailyWatchGoal, DailyWatchProgress};
use crate::domain::{
    counted_minutes, BadgeRef, BoxArts, Campaign, CampaignKind, Category, Channel, ChannelRef,
    PointsState, Repeat, TimedDrop, TrackLane,
};
use crate::drops_api;
use crate::error::{Error, ErrorCode, NetworkErrorKind, Result};
use crate::events::{EventContext, EventKind, LiveUpdate, MinerEvent, MinerKind, Notice};
use crate::reward_campaigns::RewardCatalog;
use crate::scheduler::{
    self, BesideFallback, ExcludedBy, LeftOutCampaign, PassedOver, PausedStreamer, PointsPause,
    PointsReason, QueueBlock, QueueItem, QueueReason, SlotPurpose, StreakBonus, StreamerState,
    WatchSignals, WatchTier,
};
use crate::spam::BurstSpends;
use crate::store::{AccountRecord, AccountSource, Credential, Store};
use crate::twitch::chat::{self, Chat, ChatMention};
use crate::twitch::drops::{Award, ClaimOutcome};
use crate::twitch::playback::{self, Playback};
use crate::twitch::points::Goal;
use crate::twitch::pubsub::{self, ChannelNeeds, PubSub, PubSubEvent, RaidJoins};
use crate::twitch::quests::{Quest, QuestGroup, QuestStatus};
use crate::twitch::{
    self, TwitchClient, TwitchHttp, DIRECTORY_READS_AT_ONCE, POINTS_READS_AT_ONCE,
};
use miner_kit::account::sheet::AccountSheet;
use miner_kit::account::site_events::{
    ActionEvent, ActionReason, BadgeEvent, CampaignEvent, PointsGainEvent, PointsGainReason,
    PredictionEvent as SitePrediction, SiteEventDetail,
};
use miner_kit::balances::KeptBalances;
use miner_kit::channel_breaks::{self, ChannelBreaks};
use miner_kit::clock::Sleep;
use miner_kit::predictions::{self, BetResult, BettingDesk, PredictionEvent, Skip, StrategyResult};
use miner_kit::read_retry::{AccountRead, FailingRead};
use miner_kit::ready_drops::ReadyDrops;
use miner_kit::sync::sleep_until_some;
use miner_kit::vault::Vault;

use inventory::*;
use registry::{ClaimRegistry, KeptClaims, Refusal};
use streak_saves::StreakSaves;

type ReadRetry = miner_kit::read_retry::ReadRetry<ErrorCode>;

const TICK: Duration = miner_kit::read_retry::PASS;
const INVENTORY_INTERVAL: Duration = Duration::from_secs(5 * 60);
// ! A read asked by hand waits this long after the last one: clicks never turn into a burst of
// inventory and quests reads Twitch could throttle.
const INVENTORY_MANUAL_GAP: jiff::SignedDuration = jiff::SignedDuration::from_mins(1);
const CHANNELS_INTERVAL: Duration = Duration::from_secs(90);
// ! Two accounts read the same channel's change at most a channel read and a pass's phase and
// drift apart.
pub(crate) const STREAM_CHANGE_SPREAD: Duration =
    CHANNELS_INTERVAL.saturating_add(TICK.saturating_mul(2));
const STREAM_UP_READ: Duration = Duration::from_secs(30);
const BEACON_INTERVAL: Duration = Duration::from_secs(60);
const BEACON_UNREACHABLE_AFTER: u32 = 3;
// ! Failed video polls in a row (about a minute) before the account shows it; from there each
// poll waits twice as long as the one before, up to the cap.
const PLAYBACK_PROBLEM_AFTER: u32 = 4;
const PLAYBACK_BACKOFF_MAX: Duration = Duration::from_secs(5 * 60);
const VALIDATE_INTERVAL: Duration = Duration::from_secs(55 * 60);
// ! The account's own names and picture are read again at start, at each « Refresh the account
// now » and otherwise once a day.
const PROFILE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const REFUSAL_RECHECK_GAP: Duration = Duration::from_secs(60);
const FOLLOWS_INTERVAL: Duration = Duration::from_secs(30 * 60);
// ! How often the live followed channels are read, and how many of them: a
// followed channel only fills a points slot no listed streamer takes.
const FOLLOWED_LIVE_INTERVAL: Duration = Duration::from_secs(5 * 60);
const FOLLOWED_LIVE_MAX: usize = 100;
const POINTS_INTERVAL: Duration = Duration::from_secs(30 * 60);
const RESYNC_GAP: Duration = Duration::from_secs(60);
const DROP_SESSION_INTERVAL: Duration = Duration::from_secs(60);
// ! A watch elsewhere moves its session counter at every read: this many reads without a move
// say it ended.
const ELSEWHERE_STALE_READS: u32 = 5;
const ELSEWHERE_STALE: Duration = DROP_SESSION_INTERVAL.saturating_mul(ELSEWHERE_STALE_READS);
const GOALS_INTERVAL: Duration = Duration::from_secs(10 * 60);
const SUPPORT_REDEEM_INTERVAL: Duration = Duration::from_secs(10 * 60);
const SUPPORT_REFUSED_WAIT: Duration = Duration::from_secs(6 * 60 * 60);
const PREDICTION_FORGOTTEN_AFTER: Duration = Duration::from_secs(24 * 60 * 60);
const LOOKUP_TOP: usize = 8;
const LOOKUP_ROTATING: usize = 4;
const DIRECTORIES_MAX: usize = 10;
const ALLOWED_CHANNELS_MAX: usize = 60;
const CATEGORIES_READ: usize = 3;
const QUEST_OFFERS_ASKED: usize = 20;
const EQUIP_RETRY: Duration = Duration::from_secs(10 * 60);
const MENTION_COOLDOWN: Duration = Duration::from_secs(60);
const OWN_SPEND_WAIT: Duration = Duration::from_secs(2 * 60);
// ! Real minutes sent for a campaign's Drop slot without Twitch moving its
// own progress counter, before the campaign is set aside for the account.
const PROGRESS_STALL_MINUTES: u32 = 30;
// ! A Drop channel without a credited minute for this long gives way to
// another live channel of the campaign, kept out for the cooldown.
const CHANNEL_STALL_MINUTES: u32 = 10;
const CHANNEL_COOLDOWN: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);
// ! How long a set-aside campaign waits before Twitch is asked to credit it again,
// and a broadcast Twitch refused stays out before its offers are asked again.
const SET_ASIDE_RETRY: jiff::SignedDuration = jiff::SignedDuration::from_hours(6);
// ! A campaign ending within this window is asked again sooner, so the full
// wait does not eat the little time it has left.
const SET_ASIDE_ENDING_SOON: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);
const SET_ASIDE_RETRY_ENDING_SOON: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);
// ! How long a lane Twitch would not equip stays out before it is asked again.
const LANE_REFUSED_RETRY: jiff::SignedDuration = jiff::SignedDuration::from_hours(6);
// ! Twitch's answer stays for the broadcast anyway (`forget_stale_offers`); this only
// keeps a persistently failing "Drops & More" ask from writing the same warning every
// refresh pass.
const OFFERS_ASK_WARN_COOLDOWN: jiff::SignedDuration = jiff::SignedDuration::from_mins(15);
// ! Twitch's answer for a bonus chest another session took first, or that
// expired: nothing went wrong here.
const BONUS_GONE: [&str; 1] = ["NOT_FOUND"];
// ! Parts of Twitch's refusal codes for a bet on a prediction that closed
// before it (a streamer can lock one early): no bet, not an error.
const PREDICTION_CLOSED: [&str; 6] = [
    "LOCKED",
    "NOT_ACTIVE",
    "CLOSED",
    "ENDED",
    "RESOLVED",
    "CANCEL",
];

// ! A bet Twitch refuses for the account itself, not for the prediction: none goes for this long,
// each would be refused the same.
const BETS_REFUSED_WAIT: Duration = SUPPORT_REFUSED_WAIT;

#[derive(Debug)]
pub enum AccountCommand {
    // ! « Refresh the account now »: everything the account reads at start, read again.
    Refresh,
    RefreshInventory(oneshot::Sender<Result<()>>),
    // ! A new campaign list: the account's own reads are left alone.
    CatalogChanged,
    ClaimDrop(String, oneshot::Sender<Result<CommandAnswer>>),
    Balance {
        login: String,
        balance: i64,
    },
    SupportReward(oneshot::Sender<Result<SupportRewardView>>),
    RedeemSupport {
        cost: i64,
        balance: i64,
        reply: oneshot::Sender<Result<SupportRedeemResponse>>,
    },
    Session(oneshot::Sender<Result<()>>),
    ChangeChannel(String, oneshot::Sender<Result<()>>),
    ResumeBetting(String, oneshot::Sender<Result<()>>),
    RestartVirtualStrategy {
        strategy_id: String,
        reply: oneshot::Sender<Result<()>>,
    },
}

enum Wake {
    Bets,
    Slots,
    Settings(Box<AccountSettings>),
    QuietWindow(bool),
    Command(AccountCommand),
    PubSub(PubSubEvent),
    Mention(ChatMention),
    Tick,
}

pub struct AccountHandle {
    pub id: String,
    pub commands: mpsc::Sender<AccountCommand>,
    // ! The latest saved settings win: a save never waits behind an account busy in a long pass.
    pub settings: watch::Sender<AccountSettings>,
    pub snapshot: watch::Receiver<AccountSnapshot>,
    // ! What the site's sheet tells of the account, kept only while it syncs.
    pub sheet: watch::Receiver<AccountSheet>,
    pub cancel: CancellationToken,
    pub task: tokio::task::JoinHandle<()>,
    pub client: TwitchClient,
}

// ! What an account keeps over restarts as one setting each: unreadable, it starts over.
struct Kept<'a> {
    store: &'a Store,
    login: &'a str,
}

impl Kept<'_> {
    fn read<S: serde::de::DeserializeOwned + Default>(&self, key: &str, what: &str) -> S {
        self.store
            .get_setting(key)
            .map_err(|error| error.to_string())
            .and_then(|stored| {
                stored.map_or(Ok(S::default()), |text| {
                    serde_json::from_str(&text).map_err(|error| error.to_string())
                })
            })
            .unwrap_or_else(|error| {
                tracing::warn!(account = %self.login, %error, "{what} could not be read");

                S::default()
            })
    }
}

struct ActiveSlot {
    channel: Channel,
    purpose: SlotPurpose,
    signals: WatchSignals,
    since: Timestamp,
    beacon: Option<Url>,
    last_beacon_at: Option<Timestamp>,
    next_beacon: tokio::time::Instant,
    playback: Option<Playback>,
    next_playback: tokio::time::Instant,
    beacon_failures: u32,
    // ! Consecutive 404s on this slot's playback poll: a single one can be a
    // passing hiccup, only a second in a row says the broadcast really ended.
    not_found_streak: u32,
    // ! Failed video polls in a row, and the time they cover: a video that never plays counts
    // toward setting its campaign aside like one Twitch never credits.
    playback_failures: u32,
    failed_playback: Duration,
    playback_accumulated: Duration,
    // ! A beacon-only points channel: since when it went without credited points.
    credit_mark: Option<beside::CreditMark>,
    // ! Another live channel would take its place.
    replaceable: bool,
}

struct OwnSpend {
    amount: i64,
    at: tokio::time::Instant,
}

#[derive(Default)]
struct OwnSpends(HashMap<String, Vec<OwnSpend>>);

impl OwnSpends {
    fn add(&mut self, login: &str, amount: i64) {
        self.0.entry(login.to_owned()).or_default().push(OwnSpend {
            amount,
            at: tokio::time::Instant::now(),
        });
    }

    fn pending(&self, login: &str) -> i64 {
        self.0.get(login).map_or(0, |spends| {
            spends
                .iter()
                .filter(|spend| spend.at.elapsed() < OWN_SPEND_WAIT)
                .map(|spend| spend.amount)
                .sum()
        })
    }

    fn settle(&mut self, login: &str, amount: Option<i64>) -> Option<i64> {
        for spends in self.0.values_mut() {
            spends.retain(|spend| spend.at.elapsed() < OWN_SPEND_WAIT);
        }

        self.0.retain(|_, spends| !spends.is_empty());

        let Some(spends) = self.0.get_mut(login) else {
            return amount;
        };

        let left = match amount {
            // ! Twitch sends one message per spend: one whose amount is not
            // known is the oldest spend's.
            None => {
                spends.remove(0);

                0
            }
            Some(mut left) => {
                for spend in spends.iter_mut() {
                    let taken = spend.amount.min(left);

                    spend.amount -= taken;
                    left -= taken;
                }

                spends.retain(|spend| spend.amount > 0);

                left
            }
        };

        if spends.is_empty() {
            self.0.remove(login);
        }

        Some(left)
    }
}

// ! A channel this account last saw offline or refused by "Drops & More".
struct LeftChannel {
    at: Timestamp,
    // ! The broadcast that ended: Twitch's directory goes on listing it for a while.
    ended: Option<String>,
}

struct OfferedDrops {
    broadcast_id: String,
    read_at: Timestamp,
    campaign_ids: Vec<String>,
}

// ! What a channel refresh confirmed about the Drops watch's own stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WatchLost {
    Offline,
    Category,
    Refused,
}

impl WatchLost {
    fn describe(self) -> String {
        match self {
            Self::Offline => "the stream ended".to_owned(),
            Self::Category => "the stream left the campaign's category".to_owned(),
            Self::Refused => format!(
                "its broadcast no longer offers the campaign and was credited no minute for {CHANNEL_STALL_MINUTES} minutes"
            ),
        }
    }
}

pub struct AccountContext {
    pub store: Store,
    pub vault: Vault,
    pub http: Arc<TwitchHttp>,
    pub catalog: Arc<RwLock<Catalog>>,
    pub box_arts: BoxArts,
    pub(crate) channel_reads: ChannelReads,
    pub(crate) creator_events: CreatorEvents,
    pub badges: Arc<RwLock<BadgeCatalog>>,
    pub rewards: Arc<RwLock<RewardCatalog>>,
    pub install_id: String,
    pub spread_rank: usize,
    pub events: broadcast::Sender<MinerEvent>,
    pub stats: AccountStats,
    pub spends: BurstSpends,
    // ! The global quiet window's state, never persisted on the account: read at spawn, so a
    // freshly spawned account never runs a first pass in it, then followed as it changes.
    pub quiet_window: watch::Receiver<bool>,
    // ! The window itself, as the settings have it: a campaign's time left is counted around it.
    pub quiet_hours: watch::Receiver<crate::config::QuietWindowSettings>,
    // ! Whether the user's messages tell each Drop ready to claim, or whole campaigns.
    pub drop_ready: watch::Receiver<crate::config::DropReadyNotice>,
    pub site_account: Arc<crate::account::SiteAccount>,
    // ! The Steam library's games, as Twitch categories (empty without Steam).
    pub owned_games: watch::Receiver<crate::steam::OwnedGames>,
    // ! The device's clock against Twitch's: one for every account.
    pub clock: &'static miner_kit::clock::Clock,
    pub sleeps: Arc<miner_kit::clock::Sleeps>,
    // ! The bets of every account of the app: one for all of them.
    pub own_bets: Arc<miner_kit::predictions::OwnBets>,
    pub logs: miner_kit::logs::LogBuffer,
}

// ! A bet placed on a prediction, until its result. Its login, channel, title and outcome are
// known only when this account placed the bet itself (`place_due_bets`); `None` when Twitch's own
// echo of an external bet (`PredictionMade`) inserts the entry first.
#[derive(Default)]
struct PlacedBet {
    stake: i64,
    login: Option<String>,
    channel_id: Option<String>,
    title: Option<String>,
    outcome: Option<String>,
}

struct AccountMiner<T> {
    id: String,
    login: String,
    display_name: String,
    avatar_url: Option<String>,
    source: AccountSource,
    // ! As farmed: an excluded channel of the list is off.
    settings: AccountSettings,
    // ! The channels of the list turned on by the user, off in `settings` for being excluded, and
    // the ids they were read under: one turned off is not read again.
    excluded_on: HashMap<String, String>,
    context: AccountContext,
    client: T,
    credential: Credential,
    status: AccountStatus,
    problem: Option<ErrorCode>,
    reported: HashSet<ErrorCode>,
    noticed: HashMap<ErrorCode, u64>,
    passes: u64,
    stats: AccountStats,
    campaigns: HashMap<String, Campaign>,
    quests: Vec<Quest>,
    owned_badges: Vec<BadgeRef>,
    badge_dates: HashMap<String, Timestamp>,
    drop_dates: HashMap<String, Timestamp>,
    selected_badge: Option<BadgeRef>,
    equip_tried: HashMap<String, tokio::time::Instant>,
    lane_refused: HashMap<String, Timestamp>,
    // ! Claims Twitch accepted that no inventory shows yet: settled by the next
    // inventory reads, never counted or claimed again before that.
    unchecked_claims: Vec<claims::UncheckedClaim>,
    badges_read_at: Option<Timestamp>,
    // ! What the account shows of its Drops is no older than this.
    inventory_read_at: Option<Timestamp>,
    inventory_answered_at: Option<Timestamp>,
    inventory_at: Option<tokio::time::Instant>,
    session_retry: ReadRetry,
    inventory_retry: ReadRetry,
    refused_inventory: refused_inventory::RefusedInventory,
    drop_session_at: Option<tokio::time::Instant>,
    // ! Campaigns whose current Drop watch already earned a minute, or that
    // Twitch credited on another watched channel: a stall there is no sign
    // of an account-wide hold.
    stall_explained: HashSet<String>,
    // ! The channel Twitch's drop session last named instead of the Drop
    // slot's own, told once per change.
    session_elsewhere: Option<String>,
    // ! `Some` while that other channel is one this account does not itself
    // watch (the user watching on this same account elsewhere): blocked minutes
    // are not stalled and the channel is not rotated while it lasts.
    drops_watched_elsewhere: Option<String>,
    // ! The last session read naming a channel this account does not watch for the Drop.
    elsewhere_read: Option<slot_loop::ElsewhereRead>,
    sleep_watch: miner_kit::clock::SleepWatch,
    // ! How many of `context.sleeps` were left out of its watches.
    sleeps_seen: usize,
    // ! (campaign, channel) pairs left after a stall, until their cooldown ends.
    cooled_channels: HashMap<(String, String), Timestamp>,
    // ! Channels this account is banned or timed out from, by channel id.
    channel_bans: HashMap<String, bans::ChannelBan>,
    channel_breaks: ChannelBreaks,
    // ! When the current Drop watch last earned a minute, or began.
    drop_credit_at: Timestamp,
    // ! When the current Drop channel last earned a real minute (`None` until it does).
    drop_minute_at: Option<Timestamp>,
    live_by_campaign: HashMap<String, Vec<Channel>>,
    channels_at: Option<tokio::time::Instant>,
    channels_retry: ReadRetry,
    lookup_offset: usize,
    category_turn: usize,
    streamer_channels: HashMap<String, Channel>,
    streamer_points: HashMap<String, PointsState>,
    streak_bonuses: HashMap<String, StreakBonus>,
    streak_saves: StreakSaves,
    own_spends: OwnSpends,
    offered_drops: HashMap<String, OfferedDrops>,
    quest_offers: quest_offers::QuestOffers,
    points_at: HashMap<String, tokio::time::Instant>,
    resynced_at: Option<tokio::time::Instant>,
    pubsub_left_out: usize,
    listed: listed::ListedReads,
    // ! Sockets of this account now on PubSub because Hermes failed them.
    pubsub_fallbacks: usize,
    updates_refused: HashSet<LiveUpdate>,
    connection_refused: bool,
    goals_at: HashMap<String, tokio::time::Instant>,
    // ! By channel login: the points its open community goals still take from this account, as last
    // read (`GOALS_INTERVAL`).
    goals_left: HashMap<String, i64>,
    support_redeem_at: Option<tokio::time::Instant>,
    // ! The refusal last told, kept until a redeem goes through: Twitch is asked again only after `SUPPORT_REFUSED_WAIT`.
    support_refused: Option<String>,
    // ! The premium reward's cost as DropsAlerts' list last gave it.
    support_cost: Option<i64>,
    slots: Vec<ActiveSlot>,
    // ! By channel id. A list read after that moment is trusted again.
    left_channels: HashMap<String, LeftChannel>,
    // ! Campaign id to when this account last logged its "Drops & More" ask failing:
    // a non-sitewide Quest's live list empties out the same way a confirmed "no" would,
    // so this is worth telling the user, just not on every refresh pass.
    offers_ask_warned_at: HashMap<String, Timestamp>,
    // ! The Drops watch's stream and why the last channel refresh confirmed it lost.
    watch_lost: Option<(String, WatchLost)>,
    // ! Campaign id and broadcast id of each refusal `still_watched` confirmed, to when.
    refused_broadcasts: HashMap<(String, String), Timestamp>,
    predictions_placed: HashMap<String, PlacedBet>,
    // ! When each prediction was last heard of: what a missed result or close left behind is
    // forgotten a day later.
    predictions_seen: HashMap<String, tokio::time::Instant>,
    // ! The login of each channel watched this session by id, and the channel each campaign was
    // last watched on: a claim or a credit told once its slot moved on still names its channel.
    watched_logins: HashMap<String, String>,
    campaign_channels: HashMap<String, String>,
    // ! A bet sent once is never sent again for its prediction: Twitch repeats the prediction at every update.
    bets_tried: HashSet<String>,
    // ! Why Twitch refuses this account's bets, and when it last said so, with the category when the
    // refusal is for it alone. Told once each, until a bet goes through.
    bets_refused: HashMap<(Notice, Option<String>), tokio::time::Instant>,
    // ! The last no-bet reason the journal told for each open prediction: an
    // update bringing the same reason again is not told twice.
    no_bets_told: HashMap<String, predictions::Skip>,
    claims: ClaimRegistry,
    set_aside: setaside::SetAside,
    drops_hold: drops_hold::DropsHold,
    // ! PubSub and the balance read can both bring the same chest.
    bonus_claims: HashMap<String, String>,
    // ! `BeaconBlocked` or `BeaconUnreachable`, kept over any other problem until a beacon goes through.
    beacon_problem: Option<ErrorCode>,
    // ! Why no minute gets through, several in a row: the beacon's address not found on the channel's
    // page, no answer, a connection cut, or an answer that does not accept it. Kept until a minute is
    // really sent, whatever is watched meanwhile; shown only while a watched channel owes one.
    beacon_silent: Option<ErrorCode>,
    beacon_connect_failures: u32,
    beacon_reported: HashSet<ErrorCode>,
    // ! Set while a watched video keeps failing, once it was told: one journal line per episode.
    video_told: bool,
    raid_joins: RaidJoins,
    pending_bets: Vec<(PredictionEvent, Timestamp)>,
    last_queue: Vec<QueueItem>,
    last_left_out: Vec<LeftOutCampaign>,
    // ! From the same plan as `last_queue`.
    last_capacity: u32,
    // ! What keeps each campaign ranked above the mined one from being mined,
    // as told in the journal: only a change is told again.
    passed_over_told: HashMap<String, QueueBlock>,
    // ! Badge keys of the evolutions and group ids of the chest openings logged as out of reach,
    // each logged once while it stays so.
    out_of_reach_told: HashSet<String>,
    // ! The quest reads failed in a row, and whether that was warned: once, again after a read.
    quests_unread: u32,
    quests_at: Option<tokio::time::Instant>,
    quests_unread_told: bool,
    // ! The campaigns the last read of the quests got no answer for.
    quests_left_out: HashSet<String>,
    quests_by_campaign_told: bool,
    // ! How many campaigns of one category the public list and Twitch's own answer held, as logged.
    rewards_told: Option<(usize, usize)>,
    // ! Stored per account: the days counted for each daily watch badge.
    daily_progress: DailyWatchProgress,
    daily_goals: Vec<DailyWatchGoal>,
    // ! Badge keys of the daily watch badges told as held back, each told once while it stays so.
    daily_locked_told: HashSet<String>,
    // ! The live points channels the last plan left unwatched, as told in the
    // journal: only a change is told again.
    points_paused: Vec<PausedStreamer>,
    own_channel_told: bool,
    beside: beside::Beside,
    snapshot: watch::Sender<AccountSnapshot>,
    sheet: watch::Sender<AccountSheet>,
    pubsub: Option<PubSub>,
    chat: Option<Chat>,
    mentioned_at: HashMap<(String, String), tokio::time::Instant>,
    // ! In follow order, oldest first.
    followed: Vec<ChannelRef>,
    // ! The balances the points channels are ranked by, as they were when a place was last filled.
    balances: KeptBalances,
    followed_at: Option<tokio::time::Instant>,
    followed_live: Vec<Channel>,
    followed_live_at: Option<tokio::time::Instant>,
    // ! The followed channels on air, points or not: a Drop can be watched on one of them, even out
    // of the channels Twitch lists for its category. Read only with `followed_first` on.
    followed_on_air: Vec<Channel>,
    follows_retry: ReadRetry,
    creators: creators::Creators,
    // ! By streamer login, as stored: read once at start, written when one is reached.
    milestones_reached: HashMap<String, Vec<ReachedMilestone>>,
    betting: BettingDesk,
    // ! Why an open prediction has no bet yet, while the bet waits for its conditions: told once
    // it closes.
    held_bets: HashMap<String, (Skip, EventContext)>,
    strategy_results: Vec<StrategyResult>,
    // ! Campaigns of owned games already told as out of time.
    unfinishable_told: HashSet<String>,
    // ! Campaigns already told as not farmed until their game account is linked.
    unlinked_told: HashSet<String>,
    ready_drops: ReadyDrops,
    pubsub_events: mpsc::Receiver<PubSubEvent>,
    pubsub_sender: mpsc::Sender<PubSubEvent>,
    cancel: CancellationToken,
    session_valid_at: Option<tokio::time::Instant>,
    // ! A renewed session the store has not taken yet (`validate_session`).
    credential_unsaved: bool,
    login_checked_at: Option<tokio::time::Instant>,
    profile_at: Option<tokio::time::Instant>,
    quiet_window: bool,
}

pub fn spawn(
    record: AccountRecord,
    credential: Credential,
    context: AccountContext,
) -> AccountHandle {
    let (commands, receiver) = mpsc::channel(16);
    let (settings, settings_changes) = watch::channel(record.settings.clone());
    let cancel = CancellationToken::new();
    let client = TwitchClient::new(
        context.http.clone(),
        record.id.clone(),
        record.login.clone(),
        credential.identity.clone(),
        credential.tokens.access_token.clone(),
    );
    let (mut miner, snapshot) =
        AccountMiner::new(record, credential, context, client.clone(), cancel.clone());
    let id = miner.id.clone();
    let sheet = miner.sheet.subscribe();
    let task = tokio::spawn(async move { miner.run(receiver, settings_changes).await });

    AccountHandle {
        id,
        commands,
        settings,
        snapshot,
        sheet,
        cancel,
        task,
        client,
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    fn new(
        record: AccountRecord,
        credential: Credential,
        context: AccountContext,
        client: T,
        cancel: CancellationToken,
    ) -> (Self, watch::Receiver<AccountSnapshot>) {
        let capacity = record.settings.slots() as u32;
        let initial = AccountSnapshot {
            id: record.id.clone(),
            login: record.login.clone(),
            display_name: record.display_name.clone(),
            nickname: None,
            chosen_avatar: None,
            source: record.source,
            avatar_url: record.avatar_url.clone(),
            settings: record.settings.clone(),
            status: AccountStatus::Starting,
            problem: None,
            failing_read: None,
            state: AccountStatus::Starting.state(None),
            slots: vec![],
            capacity,
            live_update_channels: 0,
            live_updated_channels: 0,
            live_updates_state: LiveUpdatesState::Off,
            queue: vec![],
            left_out: vec![],
            streamers: vec![],
            strategy_results: vec![],
            progress: vec![],
            other_campaigns: vec![],
            quests: vec![],
            owned_badges: vec![],
            owned_badge_dates: HashMap::new(),
            drop_dates: HashMap::new(),
            refused_claims: vec![],
            badges_read_at: None,
            creator_events: Default::default(),
            creator_events_read_at: None,
            inventory_read_at: None,
            next_inventory_refresh_at: None,
            stats: context.stats.clone(),
            updated_at: Timestamp::now(),
            spam_channels: vec![],
            claims_ask_link: false,
            drops_held: None,
            live_transport: None,
            daily_watches: vec![],
            beside_fallback: None,
            // ! Overwritten centrally by `Manager::snapshot`, never known this early.
            duplicate_elsewhere: false,
            farm_rows_set_aside: Vec::new(),
            pinned_rules: None,
            follow_sync: Default::default(),
        };
        let (snapshot, receiver) = watch::channel(initial);
        let mut betting = BettingDesk::new(&record.id);

        if let Err(error) = betting.read(&context.store, Timestamp::now()) {
            tracing::warn!(account = %record.login, %error, "the betting counts could not be read");
        }

        let milestones_reached =
            milestones::stored(&context.store, &record.id, &record.login).unwrap_or_default();
        let kept = Kept {
            store: &context.store,
            login: &record.login,
        };
        let daily_progress: DailyWatchProgress =
            kept.read(&daily_watch::store_key(&record.id), "the daily watch days");
        let ready_drops: ReadyDrops =
            kept.read(&ready::store_key(&record.id), "the Drops told as ready");
        let mut streak_saves: StreakSaves = kept.read(
            &streak_saves::store_key(&record.id),
            "the tries to save watch streaks",
        );

        streak_saves.wait_no_more();

        let channel_breaks: ChannelBreaks = kept.read(
            &channel_breaks::store_key(&record.id),
            "the channels left for a while",
        );
        let mut claims = ClaimRegistry::default();

        claims.kept = kept.read(&inventory::kept_claims_key(&record.id), "the claimed Drops");
        let refused_inventory = refused_inventory::RefusedInventory::new(
            kept.read(&kept_inventory_key(&record.id), "the last Drops inventory"),
            kept.read(
                &kept_links_key(&record.id),
                "the publisher accounts known as linked or not",
            ),
        );

        claims.journal = context
            .store
            .journal_claims(&record.id)
            .unwrap_or_else(|error| {
                tracing::warn!(account = %record.login, %error, "the journal could not be read");

                HashSet::new()
            });

        let (pubsub_sender, pubsub_events) = mpsc::channel(256);
        let stats = context.stats.clone();
        let quiet_window = *context.quiet_window.borrow();
        let miner = Self {
            id: record.id,
            login: record.login,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            source: record.source,
            settings: record.settings,
            excluded_on: HashMap::new(),
            sleeps_seen: context.sleeps.count(),
            context,
            client,
            credential,
            status: AccountStatus::Starting,
            problem: None,
            reported: HashSet::new(),
            noticed: HashMap::new(),
            passes: 0,
            stats,
            campaigns: HashMap::new(),
            quests: Vec::new(),
            owned_badges: Vec::new(),
            badge_dates: HashMap::new(),
            drop_dates: HashMap::new(),
            selected_badge: None,
            equip_tried: HashMap::new(),
            lane_refused: HashMap::new(),
            unchecked_claims: Vec::new(),
            badges_read_at: None,
            inventory_read_at: None,
            inventory_answered_at: None,
            inventory_at: None,
            session_retry: ReadRetry::default(),
            inventory_retry: ReadRetry::default(),
            refused_inventory,
            drop_session_at: None,
            stall_explained: HashSet::new(),
            session_elsewhere: None,
            drops_watched_elsewhere: None,
            elsewhere_read: None,
            sleep_watch: miner_kit::clock::SleepWatch::default(),
            cooled_channels: HashMap::new(),
            channel_bans: HashMap::new(),
            channel_breaks,
            drop_credit_at: Timestamp::now(),
            drop_minute_at: None,
            live_by_campaign: HashMap::new(),
            channels_at: None,
            channels_retry: ReadRetry::default(),
            lookup_offset: 0,
            category_turn: 0,
            streamer_channels: HashMap::new(),
            streamer_points: HashMap::new(),
            streak_bonuses: HashMap::new(),
            streak_saves,
            own_spends: OwnSpends::default(),
            offered_drops: HashMap::new(),
            quest_offers: quest_offers::QuestOffers::default(),
            points_at: HashMap::new(),
            resynced_at: None,
            pubsub_left_out: 0,
            listed: listed::ListedReads::default(),
            pubsub_fallbacks: 0,
            updates_refused: HashSet::new(),
            connection_refused: false,
            goals_at: HashMap::new(),
            goals_left: HashMap::new(),
            support_redeem_at: None,
            support_refused: None,
            support_cost: None,
            slots: Vec::new(),
            left_channels: HashMap::new(),
            offers_ask_warned_at: HashMap::new(),
            watch_lost: None,
            refused_broadcasts: HashMap::new(),
            predictions_placed: HashMap::new(),
            predictions_seen: HashMap::new(),
            watched_logins: HashMap::new(),
            campaign_channels: HashMap::new(),
            bets_tried: HashSet::new(),
            bets_refused: HashMap::new(),
            no_bets_told: HashMap::new(),
            claims,
            set_aside: HashMap::new(),
            drops_hold: drops_hold::DropsHold::default(),
            bonus_claims: HashMap::new(),
            beacon_problem: None,
            beacon_silent: None,
            beacon_connect_failures: 0,
            beacon_reported: HashSet::new(),
            video_told: false,
            raid_joins: RaidJoins::default(),
            pending_bets: Vec::new(),
            last_queue: Vec::new(),
            last_left_out: Vec::new(),
            last_capacity: capacity,
            passed_over_told: HashMap::new(),
            out_of_reach_told: HashSet::new(),
            quests_unread: 0,
            quests_at: None,
            quests_unread_told: false,
            quests_left_out: HashSet::new(),
            quests_by_campaign_told: false,
            rewards_told: None,
            daily_progress,
            daily_goals: Vec::new(),
            daily_locked_told: HashSet::new(),
            points_paused: Vec::new(),
            own_channel_told: false,
            beside: beside::Beside::default(),
            snapshot,
            sheet: watch::Sender::new(AccountSheet::default()),
            pubsub: None,
            chat: None,
            mentioned_at: HashMap::new(),
            followed: Vec::new(),
            balances: KeptBalances::default(),
            followed_at: None,
            followed_live: Vec::new(),
            followed_live_at: None,
            followed_on_air: Vec::new(),
            follows_retry: ReadRetry::default(),
            creators: creators::Creators::default(),
            milestones_reached,
            betting,
            held_bets: HashMap::new(),
            strategy_results: Vec::new(),
            unfinishable_told: HashSet::new(),
            unlinked_told: HashSet::new(),
            ready_drops,
            pubsub_events,
            quiet_window,
            pubsub_sender,
            cancel,
            session_valid_at: None,
            credential_unsaved: false,
            login_checked_at: None,
            profile_at: None,
        };

        miner.remember_settings_box_arts();

        (miner, receiver)
    }

    fn emit(&mut self, kind: EventKind, title: impl Into<String>) -> MinerEvent {
        MinerEvent::new(&self.id, &self.login, kind, title)
    }

    // ! A channel this account knows by its login: watched, followed, or live for a campaign.
    fn channel_by_login(&self, login: &str) -> Option<&Channel> {
        self.streamer_channels.get(login).or_else(|| {
            self.slots
                .iter()
                .map(|slot| &slot.channel)
                .chain(self.live_by_campaign.values().flatten())
                .chain(self.followed_live.iter())
                .find(|channel| channel.login == login)
        })
    }

    fn illustrate(&self, event: &mut MinerEvent) {
        let context = &mut event.context;

        context.account_name = Some(self.display_name.clone());
        context.account_avatar = self.avatar_url.clone();

        let mut played = None;

        if let Some(login) = context.channel.clone() {
            let channel = self
                .streamer_channels
                .get(&login)
                .or_else(|| {
                    self.slots
                        .iter()
                        .map(|s| &s.channel)
                        .find(|c| c.login == login)
                })
                .or_else(|| {
                    self.live_by_campaign
                        .values()
                        .flatten()
                        .find(|c| c.login == login)
                });

            if let Some(avatar) = channel.and_then(|c| c.avatar_url.clone()) {
                context.avatar = Some(avatar);
            }

            // ! A channel's own event has no game, whatever its channel plays.
            played = channel
                .filter(|_| context.creator_badge.is_none())
                .and_then(|c| c.category.clone());
            // ! A channel this account does not know keeps the name its event read, else its login.
            context.channel_name = channel
                .map(|c| c.display_name.clone())
                .or(context.channel_name.take())
                .or(Some(login));
        }

        if let Some(campaign) = context
            .campaign_id
            .as_deref()
            .and_then(|id| self.campaigns.get(id))
        {
            if let Some(category) = campaign.own_category() {
                if let Some(art) = &category.box_art_url {
                    context.art = Some(art.clone());
                }

                context.category = Some(category.name.clone());
                context.category_slug = Some(category.slug()).filter(|slug| !slug.is_empty());
            }

            context.campaign_name = Some(campaign.name.clone());
            context.page = campaign.site_page(context.drop_id.as_deref());

            let drop = context
                .drop_id
                .as_deref()
                .and_then(|id| campaign.drops.iter().find(|d| d.id == id));

            if let Some(drop) = drop {
                context.drop_name = Some(drop.name.clone());

                if let Some(reward) = drop.benefits.first().and_then(|b| b.image_url.clone()) {
                    context.reward = Some(reward);
                }
            }
        }

        // ! An event about no campaign names the game its channel was playing.
        if context.category.is_none() {
            if let Some(category) = played {
                context.category_slug = Some(category.slug()).filter(|slug| !slug.is_empty());
                context.art = category.box_art_url;
                context.category = Some(category.name);
            }
        }

        // ! A badge event about no campaign (a daily streak, an equip, a badge
        // obtained outside a drop) still links to the badge's own page.
        if context.page.is_none() && context.creator_badge.is_none() {
            if let Some((set_id, version)) = context
                .badge_key
                .as_deref()
                .and_then(|key| key.split_once('/'))
            {
                context.page = Some(format!(
                    "/badges/{}",
                    crate::slugs::badge_slug(set_id, version)
                ));
            }
        }
    }

    fn publish(&mut self, mut event: MinerEvent) {
        if let Some(creator) = event
            .context
            .campaign_id
            .as_deref()
            .and_then(|id| self.campaigns.get(id)?.creator.as_ref())
        {
            event.context.creator_badge = Some(true);
            event.context.channel = Some(creator.login.clone());
            event.context.channel_name = Some(creator.display_name.clone());
            event.context.avatar = creator.avatar_url.clone();
        }

        if event.context.channel.is_none() {
            if let Some(campaign_id) = event.context.campaign_id.as_deref() {
                event.context.channel = self
                    .slots
                    .iter()
                    .find(|slot| {
                        matches!(&slot.purpose, SlotPurpose::Drop { campaign_id: id, .. } if id == campaign_id)
                    })
                    .map(|slot| slot.channel.login.clone())
                    .or_else(|| self.campaign_channels.get(campaign_id).cloned());
            }
        }

        self.illustrate(&mut event);
        self.name_points(&mut event);

        if event.context.creator_badge == Some(true) {
            event.title = crate::i18n::event_text(crate::i18n::FALLBACK, &event);
        }

        // ! A quest's progress is told before the quest joins the campaigns.
        if event.context.miner.is_none() {
            let drops_campaign =
                event.context.campaign_id.as_deref().filter(|_| {
                    event.kind.miner() == Some(MinerKind::Drops) || event.kind.generic()
                });

            event.context.miner = match drops_campaign {
                Some(id) if self.quests.iter().any(|quest| quest.id == id) => {
                    Some(MinerKind::Badges)
                }
                Some(id) if self.campaigns.contains_key(id) => Some(drops_miner(
                    self.campaigns.get(id),
                    event.context.drop_id.as_deref(),
                )),
                _ if event.kind.generic() => None,
                _ => {
                    let watched = event
                        .context
                        .channel
                        .as_deref()
                        .and_then(|login| self.slots.iter().find(|s| s.channel.login == login));

                    event.context.badgeless_quest =
                        watched.and_then(|slot| self.badgeless_watch(&slot.purpose));

                    watched
                        .map(|slot| miner_of(&slot.purpose, &self.campaigns))
                        .or_else(|| event.kind.miner())
                }
            };
        }

        if event.context.miner == Some(MinerKind::Badges) && event.context.badgeless_quest.is_none()
        {
            event.context.badgeless_quest = event
                .context
                .campaign_id
                .as_deref()
                .and_then(|id| self.badgeless_quest(id));
        }

        event.categorize();
        record_event(&self.context.store, &self.context.events, event);
    }

    // ! `Some(true)` or nothing, as `EventContext::badgeless_quest`.
    fn badgeless_quest(&self, campaign_id: &str) -> Option<bool> {
        self.quests
            .iter()
            .any(|quest| quest.id == campaign_id && !quest.gives_badge())
            .then_some(true)
    }

    fn badgeless_watch(&self, purpose: &SlotPurpose) -> Option<bool> {
        match purpose {
            SlotPurpose::Drop { campaign_id, .. } => self.badgeless_quest(campaign_id),
            SlotPurpose::Points { .. } => None,
        }
    }

    // ! A notification says « 450 Kappas » on a channel that named its points.
    fn name_points(&self, event: &mut MinerEvent) {
        let context = &mut event.context;
        let moved = [
            context.chest_points,
            context.points,
            context.points_won,
            context.staked,
        ];

        if moved.iter().any(Option::is_some) {
            context.points_name = context
                .channel
                .as_deref()
                .and_then(|login| self.streamer_points.get(login)?.look.as_ref()?.name.clone());
        }
    }

    fn on_mention(&mut self, mention: ChatMention) {
        let now = tokio::time::Instant::now();

        self.mentioned_at
            .retain(|_, at| now.duration_since(*at) < MENTION_COOLDOWN);

        let key = (mention.channel.clone(), mention.chatter.clone());

        if self.mentioned_at.contains_key(&key) {
            return;
        }

        self.mentioned_at.insert(key, now);

        let known = self
            .streamer_channels
            .get(&mention.channel)
            .or_else(|| {
                self.slots
                    .iter()
                    .map(|slot| &slot.channel)
                    .find(|channel| channel.login == mention.channel)
            })
            .map(|channel| (channel.display_name.clone(), channel.avatar_url.clone()));

        let (channel_name, avatar) = match known {
            Some((name, avatar)) => (Some(name), avatar),
            None => (None, None),
        };

        let event = self
            .emit(
                EventKind::ChatMention,
                format!(
                    "{} mentioned the account in {}'s chat",
                    mention.chatter, mention.channel
                ),
            )
            .detail(mention.text)
            .context(EventContext {
                chatter: Some(mention.chatter),
                miner: Some(MinerKind::Points),
                channel_name,
                avatar,
                ..EventContext::channel(mention.channel)
            });

        self.publish(event);
    }

    fn set_status(&mut self, status: AccountStatus, problem: Option<ErrorCode>) {
        self.status = status;
        self.problem = problem;
    }

    async fn run(
        &mut self,
        mut commands: mpsc::Receiver<AccountCommand>,
        mut settings: watch::Receiver<AccountSettings>,
    ) {
        if !self.effectively_mining() {
            self.set_status(AccountStatus::Paused, None);
        }

        self.betting_settings_changed();
        self.push_snapshot();

        let mut pace = miner_kit::pace::Pace::new(TICK);

        let cancel = self.cancel.clone();

        loop {
            let next_bet = self.next_bet_at();
            let next_slot = self.next_slot_at();

            let wake = tokio::select! { biased;
                _ = cancel.cancelled() => break,
                _ = sleep_until_some(next_bet) => Wake::Bets,
                _ = sleep_until_some(next_slot) => Wake::Slots,
                Ok(()) = settings.changed() => Wake::Settings(Box::new(settings.borrow_and_update().clone())),
                Ok(()) = self.context.quiet_window.changed() => {
                    Wake::QuietWindow(*self.context.quiet_window.borrow_and_update())
                }
                command = commands.recv() => match command {
                    Some(command) => Wake::Command(command),
                    None => break,
                },
                Some(event) = self.pubsub_events.recv() => Wake::PubSub(event),
                mention = next_mention(&mut self.chat) => Wake::Mention(mention),
                _ = pace.tick() => Wake::Tick,
            };

            tokio::select! { biased;
                _ = cancel.cancelled() => break,
                _ = self.wake(wake) => {}
            }
        }

        self.resync_clock(Timestamp::now());
        self.stop_all_slots("stopped").await;
        self.close_sockets().await;

        if self.credential_unsaved {
            if let Err(error) = self.save_credential() {
                tracing::warn!(account = %self.login, %error, "the renewed Twitch session was not saved");
            }
        }
    }

    async fn wake(&mut self, wake: Wake) {
        // ! Before anything else: a pause asked right after a sleep would end the watch there.
        self.resync_clock(Timestamp::now());

        match wake {
            Wake::Bets => {
                self.place_due_bets().await;
                self.push_snapshot();
            }
            Wake::Slots => {
                let moved = self.pump_slots().await;

                if self.advance_streak_save().await || moved {
                    self.push_snapshot();
                }
            }
            Wake::Settings(settings) => self.apply_settings(*settings).await,
            Wake::QuietWindow(active) => self.apply_quiet_window(active).await,
            Wake::Command(AccountCommand::Refresh) => {
                self.profile_at = None;
                self.inventory_at = None;
                self.channels_at = None;
                self.bets_refused.clear();
                self.read_creators_by_hand();
                self.tick().await;
            }
            Wake::Command(AccountCommand::CatalogChanged) => {
                self.inventory_at = None;
                self.quests_at = None;
                self.look_up_again();
                self.tick().await;
            }
            Wake::Command(AccountCommand::RefreshInventory(reply)) => {
                let read = self.refresh_inventory_asked().await;

                self.push_snapshot();
                let _ = reply.send(read);
            }
            Wake::Command(AccountCommand::ClaimDrop(instance, reply)) => {
                let _ = reply.send(self.claim_instance(&instance).await);
            }
            Wake::Command(AccountCommand::Balance { login, balance }) => {
                self.balance_read(&login, balance)
            }
            Wake::Command(AccountCommand::SupportReward(reply)) => {
                let read = self.support_reward().await;

                self.push_snapshot();
                let _ = reply.send(read);
            }
            Wake::Command(AccountCommand::RedeemSupport {
                cost,
                balance,
                reply,
            }) => {
                let answer = self.redeem_support_now(cost, balance).await;

                self.push_snapshot();
                let _ = reply.send(answer);
            }
            Wake::Command(AccountCommand::ChangeChannel(channel_id, reply)) => {
                let changed = self.change_channel(&channel_id).await;

                self.push_snapshot();
                let _ = reply.send(changed);
            }
            Wake::Command(AccountCommand::ResumeBetting(login, reply)) => {
                let resumed = self.resume_betting(&login);

                self.push_snapshot();
                let _ = reply.send(resumed);
            }
            Wake::Command(AccountCommand::RestartVirtualStrategy { strategy_id, reply }) => {
                let restarted = self.restart_virtual_strategy(&strategy_id);

                self.push_snapshot();
                let _ = reply.send(restarted);
            }
            Wake::Command(AccountCommand::Session(reply)) => {
                if self.status == AccountStatus::LoginRequired {
                    let _ = reply.send(Err(Error::Unauthorized));

                    return;
                }

                let checked = self.ensure_session().await;

                if matches!(checked, Err(Error::Unauthorized)) {
                    self.require_login().await;
                    self.push_snapshot();
                }

                let _ = reply.send(checked);
            }
            Wake::PubSub(event) => {
                let mut shown = shows(&event);

                self.handle_pubsub(event).await;

                for _ in 0..self.pubsub_events.len() {
                    let Ok(event) = self.pubsub_events.try_recv() else {
                        break;
                    };

                    shown |= shows(&event);
                    self.handle_pubsub(event).await;
                }

                if shown {
                    // ! A channel that starts gets its topics at once: a raid or a prediction may
                    // open before the next pass.
                    if self.pubsub.is_some() && self.effectively_mining() {
                        self.sync_pubsub();
                    }

                    self.push_snapshot();
                }
            }
            Wake::Mention(mention) => self.on_mention(mention),
            Wake::Tick => self.tick().await,
        }
    }

    async fn serve_waiting(&mut self) {
        self.place_due_bets().await;

        // ! Only what is queued now: a busy socket does not hold the pass.
        for _ in 0..self.pubsub_events.len() {
            let Ok(event) = self.pubsub_events.try_recv() else {
                break;
            };

            self.handle_pubsub(event).await;
        }
    }

    fn remember_settings_box_arts(&self) {
        let farm = &self.settings.farm.priority_categories;
        let excluded = self
            .settings
            .exclusions
            .categories
            .iter()
            .map(|e| &e.category);

        self.context.box_arts.remember(
            farm.iter()
                .chain(excluded)
                .filter_map(|entry| Some((entry.id.as_deref()?, entry.box_art_url.as_deref()))),
        );
    }

    async fn apply_settings(&mut self, mut settings: AccountSettings) {
        let excluded_on = settings.turn_off_excluded(|login| {
            self.streamer_channels
                .get(login)
                .map(|channel| &channel.id)
                .or_else(|| self.excluded_on.get(login))
                .map(String::as_str)
        });
        let followed_again = self.settings.exclusions.channels != settings.exclusions.channels;
        let was_mining = self.effectively_mining();
        let channels_changed = watched_logins(&self.settings) != watched_logins(&settings)
            || self.settings.farms_campaigns() != settings.farms_campaigns()
            || self.settings.farms_points() != settings.farms_points()
            || self.settings.slots_mode != settings.slots_mode;
        // ! A side turned on reads what it needs at once, not at the next inventory pass.
        let reads_changed = self.settings.farm.masters != settings.farm.masters;
        let listed = |settings: &AccountSettings| -> HashSet<String> {
            settings
                .channel_points
                .streamers
                .iter()
                .map(|streamer| streamer.login.clone())
                .collect()
        };
        let relisted = !listed(&settings).is_subset(&listed(&self.settings));

        self.settings = settings;
        self.excluded_on = excluded_on;

        // ! Which followed channels can fill a free slot changed.
        if followed_again {
            self.followed_live_at = None;
        }

        // ! A renamed channel's reached goals moved to its new name with this list.
        if relisted {
            if let Some(reached) = milestones::stored(&self.context.store, &self.id, &self.login) {
                self.milestones_reached = reached;
            }
        }

        self.remember_settings_box_arts();
        self.forget_changed_milestones();
        self.betting_settings_changed();
        self.apply_mining_transition(was_mining).await;

        if channels_changed {
            self.look_up_again();
        }

        if reads_changed {
            self.inventory_at = None;
        }

        if channels_changed || reads_changed {
            self.creators.read_again();
        }

        self.tick().await;
    }

    async fn apply_quiet_window(&mut self, active: bool) {
        if self.quiet_window == active {
            return;
        }

        let was_mining = self.effectively_mining();

        self.quiet_window = active;
        self.apply_mining_transition(was_mining).await;
        self.tick().await;
    }

    // ! Shared by a settings save and the quiet window edge: flips status
    // only on an actual mining-state change, and never while waiting for
    // sign-in. Doing so would hide the prompt behind "Paused" and, once the
    // window lifted, send the account through `require_login` again and
    // re-notify `SessionExpired` for a login it is still waiting on.
    async fn apply_mining_transition(&mut self, was_mining: bool) {
        if self.effectively_mining() == was_mining || self.status == AccountStatus::LoginRequired {
            return;
        }

        if self.effectively_mining() {
            self.set_status(AccountStatus::Starting, None);
        } else {
            self.stop_all_slots("paused").await;
            self.set_status(AccountStatus::Paused, None);
        }
    }

    // ! `enabled` is the manual switch; a scheduled pause or the global quiet
    // window stop mining too, independently of it.
    fn effectively_mining(&self) -> bool {
        self.settings.enabled
            && !self.quiet_window
            && !self
                .settings
                .paused_until
                .is_some_and(|until| Timestamp::now() < until)
    }

    // ! A pass that comes long after the previous one means the account did
    // not run in between (the machine slept, or the loop was held up): no
    // video was watched then, so every wall-clock "no credit since" window
    // restarts fresh instead of counting that gap as a stall.
    fn resync_clock(&mut self, wall: Timestamp) {
        self.context.sleeps.look();

        for sleep in self.context.sleeps.after(self.sleeps_seen) {
            self.sleeps_seen += 1;
            self.split_watches(sleep);
        }

        let Some(gap) = self.sleep_watch.woke(wall) else {
            return;
        };

        tracing::info!(
            account = %self.login,
            gap_secs = gap.as_secs(),
            "woke from sleep: resetting the Drops credit windows",
        );

        self.drop_credit_at = wall;
        self.beside.drop_rate = None;

        for slot in &mut self.slots {
            slot.credit_mark = None;
        }
    }

    // ! The time asleep is not time watched: each watch ends where it began, and starts again.
    fn split_watches(&mut self, sleep: Sleep) {
        let watched: Vec<(Channel, SlotPurpose)> = self
            .slots
            .iter()
            .filter(|slot| slot.since < sleep.from)
            .map(|slot| (slot.channel.clone(), slot.purpose.clone()))
            .collect();

        for (channel, purpose) in watched {
            let mut stopped = self
                .emit(
                    EventKind::WatchStopped,
                    format!("Stopped watching {} (asleep)", channel.display_name),
                )
                .context(EventContext {
                    miner: Some(miner_of(&purpose, &self.campaigns)),
                    badgeless_quest: self.badgeless_watch(&purpose),
                    ..EventContext::channel(&channel.login)
                });
            stopped.at = sleep.from;
            self.publish(stopped);

            let mut started = self.watch_started(&channel, &purpose);
            started.at = sleep.to;
            self.publish(started);
        }
    }

    // ! Twitch's own clock, from the GQL responses' `Date` header: the
    // device has one clock, so its drift is told by whichever account sees
    // it first, once per episode.
    fn report_clock_skew(&mut self) {
        if let Some(offset) = self.context.clock.skew_to_tell() {
            let minutes = u32::try_from(offset.abs().as_mins()).unwrap_or(u32::MAX);
            let event = self
                .emit(
                    EventKind::Error,
                    format!(
                        "This device's clock is about {minutes} minutes off: Drops progress, live status and claims can be wrong until it is fixed",
                    ),
                )
                .context(EventContext {
                    notice: Some(Notice::ClockSkew),
                    required: Some(minutes),
                    ..EventContext::default()
                });

            self.publish(event);
        }
    }

    async fn tick(&mut self) {
        self.passes = self.passes.wrapping_add(1);
        self.report_clock_skew();
        self.close_forgotten_bets(Timestamp::now());

        if self.status != AccountStatus::LoginRequired {
            self.problem = None;
        }

        if !self.effectively_mining() {
            self.forget_failures();
            self.streak_saves.wait_no_more();
            self.push_snapshot();

            return;
        }

        if self.status == AccountStatus::LoginRequired && !self.session_back().await {
            self.push_snapshot();

            return;
        }

        if let Err(error) = self.ensure_session().await {
            match error {
                Error::Unauthorized => self.require_login().await,
                other => {
                    self.session_retry.failed(
                        tokio::time::Instant::now(),
                        TICK,
                        Some(other.code()),
                    );
                    self.report_problem(other);
                }
            }

            self.push_snapshot();

            return;
        }

        let now = tokio::time::Instant::now();
        let lasted = self.session_retry.succeeded(now);

        self.tell_answered_again(AccountRead::Session, lasted);

        self.refresh_profile(now).await;

        if self
            .inventory_at
            .is_none_or(|at| now.duration_since(at) >= INVENTORY_INTERVAL)
            && self.inventory_retry.due(now)
        {
            // ! An account farming neither Drops nor badges never reads its inventory: nothing it
            // holds is claimed automatically with both sides off.
            if !self.settings.farms_campaigns() {
                self.campaigns_from_catalog().await;
                self.refused_inventory.not_asked();
                self.inventory_retry.forget();
                self.inventory_at = Some(now);
                self.forget_stale_state(now);
            } else {
                if let Err(error) = self.read_inventory(now, false).await {
                    self.inventory_failed(error).await;
                }

                self.serve_waiting().await;
            }
        }

        // ! Before the Drops' channels and the plan, which both use them.
        self.refresh_follows(now).await;

        if self.channels_retry.due(now)
            && (self.drops_channels_due(now)
                || !self.listed_due(&self.listed_logins(), now).is_empty())
        {
            match self.refresh_channels().await {
                Err(error) => {
                    self.channels_retry
                        .failed(now, CHANNELS_INTERVAL, retried(&error));
                    self.ask_sign_in_host(&error).await;
                    self.handle_error(error).await;
                }
                Ok(looked_up) => {
                    if looked_up {
                        self.channels_at = Some(now);
                    }

                    let lasted = self.channels_retry.succeeded(now);

                    self.tell_answered_again(AccountRead::Channels, lasted);
                }
            }

            self.serve_waiting().await;
        }

        self.refresh_creators(now, Timestamp::now()).await;

        for code in [
            self.inventory_retry.problem(),
            self.channels_retry.problem(),
            self.follows_retry.problem(),
        ]
        .into_iter()
        .flatten()
        {
            self.set_problem(code);
        }

        // ! A sign-in asked by a step ends the pass: the steps after it would
        // watch again and reopen the sockets `require_login` closed.
        if self.status == AccountStatus::LoginRequired {
            self.push_snapshot();

            return;
        }

        self.apply_plan(Timestamp::now()).await;
        self.pump_slots().await;
        self.serve_waiting().await;
        self.save_streaks().await;
        self.contribute_goals(now).await;
        self.redeem_support(now).await;
        self.serve_waiting().await;
        self.claim_available_drops().await;
        self.settle_by_campaign().await;

        if self.status == AccountStatus::LoginRequired {
            self.push_snapshot();

            return;
        }

        self.sync_pubsub();
        self.sync_chat();

        let status = if self.slots.is_empty() {
            AccountStatus::Idle
        } else {
            AccountStatus::Mining
        };

        if self.problem.is_none() {
            self.reported.clear();
            self.noticed.clear();
        }

        self.set_status(status, self.problem);
        self.push_snapshot();
    }

    async fn read_inventory(
        &mut self,
        now: tokio::time::Instant,
        asked: bool,
    ) -> Result<Option<Error>> {
        let refused_before = self.refused_inventory.refusing();
        let read = if asked {
            self.refresh_inventory_with(true).await
        } else {
            self.refresh_inventory().await
        };

        match &read {
            Ok(_) => {
                self.inventory_at = (!self.awaits_a_delivery()).then_some(now);
                let answered_at = Some(Timestamp::now());

                self.inventory_answered_at = answered_at;

                if self.inventory_read_at.is_none() || !self.shows_unanswered() {
                    self.inventory_read_at = answered_at;
                }

                self.keep_inventory(now);
                let lasted = self.inventory_retry.succeeded(now);

                if !refused_before {
                    self.tell_answered_again(AccountRead::Inventory, lasted);
                }

                self.forget_stale_state(now);
            }
            Err(error) => {
                self.inventory_retry
                    .failed(now, INVENTORY_INTERVAL, retried(error));

                // ! No passing hiccup: asked for no more often than when it answers.
                if refused_before && twitch::busy(error) {
                    self.inventory_at = Some(now);
                    self.tell_refusal();
                }

                self.ask_sign_in_host(error).await;
            }
        }

        read
    }

    async fn refresh_inventory_asked(&mut self) -> Result<()> {
        if self
            .next_inventory_refresh_at()
            .is_some_and(|next| Timestamp::now() < next)
        {
            return Err(Error::ActionRateLimited);
        }

        if self.status == AccountStatus::LoginRequired {
            return Err(Error::Unauthorized);
        }

        if let Err(error) = self.ensure_session().await {
            if error == Error::Unauthorized {
                self.require_login().await;
            }

            return Err(error);
        }

        let now = tokio::time::Instant::now();

        self.read_creators_by_hand();
        self.refresh_creators(now, Timestamp::now()).await;

        // ! Asked by hand, the badge collection is read too whatever « Farm badges »: the Badges
        // page and the owned badges of the campaign sheets come from it.
        match self.read_inventory(now, true).await {
            Ok(None) => Ok(()),
            Ok(Some(quests)) => Err(quests),
            Err(error) => {
                self.inventory_failed(error.clone()).await;

                Err(error)
            }
        }
    }

    // ! Refused by Twitch, its own warning said it (`tell_refusal`).
    async fn inventory_failed(&mut self, error: Error) {
        if self.refused_inventory.told() && twitch::busy(&error) {
            self.set_problem(error.code());
        } else {
            self.handle_error(error).await;
        }
    }

    fn next_inventory_refresh_at(&self) -> Option<Timestamp> {
        self.inventory_answered_at
            .and_then(|at| at.checked_add(INVENTORY_MANUAL_GAP).ok())
    }

    // ! Session-long bookkeeping keeps only what the account still knows: campaigns still read,
    // the channels that name them or are listed or watched, predictions heard of within a day.
    fn forget_stale_state(&mut self, now: tokio::time::Instant) {
        self.claims.forget_stale(&self.campaigns);
        self.campaign_channels
            .retain(|campaign_id, _| self.campaigns.contains_key(campaign_id));

        let named: HashSet<&str> = self
            .campaign_channels
            .values()
            .map(String::as_str)
            .chain(self.slots.iter().map(|slot| slot.channel.login.as_str()))
            .chain(
                self.settings
                    .channel_points
                    .streamers
                    .iter()
                    .map(|streamer| streamer.login.as_str()),
            )
            .collect();

        self.watched_logins
            .retain(|_, login| named.contains(login.as_str()));

        let pending: HashSet<String> = self
            .pending_bets
            .iter()
            .map(|(event, _)| event.id.clone())
            .collect();

        self.predictions_seen.retain(|id, seen| {
            pending.contains(id) || now.duration_since(*seen) < PREDICTION_FORGOTTEN_AFTER
        });

        let seen = &self.predictions_seen;

        self.bets_tried.retain(|id| seen.contains_key(id));
        self.no_bets_told.retain(|id, _| seen.contains_key(id));
        self.held_bets.retain(|id, _| seen.contains_key(id));
        self.predictions_placed
            .retain(|id, _| seen.contains_key(id));
    }

    async fn handle_error(&mut self, error: Error) {
        match error {
            Error::Unauthorized => self.session_refused().await,
            other => self.report_problem(other),
        }
    }

    // ! As for PubSub and chat: a Twitch hiccup that the next poll clears is
    // no news to the operator, only one that comes back is.
    fn report_problem(&mut self, error: Error) {
        let transient = twitch::transient(&error);

        self.report(error, transient);
    }

    fn report(&mut self, error: Error, transient: bool) {
        let code = error.code();

        match self.verdict(code, transient) {
            tracing::Level::WARN => tracing::warn!(account = %self.login, "{error}"),
            tracing::Level::INFO => tracing::info!(account = %self.login, "{error}"),
            _ => tracing::debug!(account = %self.login, "{error}"),
        }

        self.set_problem(code);
    }

    fn verdict(&mut self, code: ErrorCode, transient: bool) -> tracing::Level {
        match self.noticed.get(&code).copied() {
            Some(pass) if transient && pass == self.passes => tracing::Level::DEBUG,
            Some(_) => {
                self.noticed.remove(&code);

                tracing::Level::WARN
            }
            None if self.reported.contains(&code) => tracing::Level::DEBUG,
            None if transient => {
                self.noticed.insert(code, self.passes);

                tracing::Level::INFO
            }
            None => tracing::Level::WARN,
        }
    }

    fn set_problem(&mut self, code: ErrorCode) {
        self.reported.insert(code);

        if self.beacon_problem.is_none() {
            self.problem = Some(self.named(code));
        }
    }

    // ! An address blocked on the way says so, not that the whole platform is out of reach.
    fn named(&self, code: ErrorCode) -> ErrorCode {
        match code {
            ErrorCode::NetworkError if self.client.data_blocked() => ErrorCode::DataBlocked,
            code => code,
        }
    }

    fn forget_failures(&mut self) {
        for retry in [
            &mut self.session_retry,
            &mut self.inventory_retry,
            &mut self.channels_retry,
        ] {
            retry.forget();
        }
    }

    fn tell_answered_again(&self, read: AccountRead, lasted: Option<Duration>) {
        if let Some(lasted) = lasted {
            let minutes = lasted.as_secs() / 60;

            tracing::info!(account = %self.login, ?read, minutes, "answered again");
        }
    }
}

// ! A refused session is the sign-in's own business, decided by its probe.
fn retried(error: &Error) -> Option<ErrorCode> {
    (*error != Error::Unauthorized).then(|| error.code())
}

fn watched_logins(settings: &AccountSettings) -> BTreeSet<&str> {
    settings
        .channel_points
        .streamers
        .iter()
        .filter(|streamer| streamer.enabled)
        .map(|streamer| streamer.login.as_str())
        .collect()
}

fn shows(event: &PubSubEvent) -> bool {
    !matches!(
        event,
        PubSubEvent::ViewCount { .. } | PubSubEvent::Reconnected
    )
}

// ! A badge is mined in a Drops slot: its watch and its events say so, for
// the status, the activity card and the journal.
fn drops_miner(campaign: Option<&Campaign>, drop_id: Option<&str>) -> MinerKind {
    if campaign.is_some_and(|campaign| campaign.mined_for_badge(drop_id)) {
        MinerKind::Badges
    } else {
        MinerKind::Drops
    }
}

fn miner_of(purpose: &SlotPurpose, campaigns: &HashMap<String, Campaign>) -> MinerKind {
    match purpose {
        SlotPurpose::Drop {
            campaign_id,
            drop_id,
        } => drops_miner(campaigns.get(campaign_id), Some(drop_id)),
        SlotPurpose::Points {
            reason: PointsReason::DailyWatch,
        } => MinerKind::Badges,
        SlotPurpose::Points { .. } => MinerKind::Points,
    }
}

async fn next_mention(chat: &mut Option<Chat>) -> ChatMention {
    match chat {
        Some(chat) => chat.next_mention().await,
        None => std::future::pending().await,
    }
}

// ! Counted from when the last one was due, so a late pass does not stretch the minute.
fn after(
    due: tokio::time::Instant,
    interval: Duration,
    now: tokio::time::Instant,
) -> tokio::time::Instant {
    let next = due + interval;

    if next <= now {
        now + interval
    } else {
        next
    }
}
