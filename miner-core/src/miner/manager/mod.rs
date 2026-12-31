mod accounts;
mod accounts_file;
mod channels;
mod feeds;
mod follow_sync;
mod history;
mod import;
mod listed_names;
mod local_api;
mod login;
mod pause;
mod pins;
mod settings;
mod snapshot;
mod steam;
mod summary;
mod vault;

pub(crate) use listed_names::store_key as listed_channels_key;

use std::collections::{HashMap, HashSet, VecDeque};
use std::net::IpAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use futures_util::future::join_all;
use jiff::Timestamp;
use tokio::sync::{broadcast, oneshot, watch, Mutex, Notify, RwLock};
use tokio_util::sync::CancellationToken;

use super::account::{self, AccountCommand, AccountContext, AccountHandle};
use super::banners::Banners;
use super::record_event;
use super::spam_points::{spam_channels, SpamAccess, SpamPoints};
pub(crate) use accounts_file::ACCOUNTS_FILE_KIND;

use crate::account::SiteAccount;
use crate::api::{
    AccountSignIn, AccountSnapshot, AccountStats, AccountStatus, AccountView, AvailableUpdate,
    BadgeCatalogView, BadgesResponse, BetsExport, BetsExportQuery, BinaryAsset, CatalogResponse,
    CatalogView, CategoryCount, ChannelsLookupResponse, Command, CommandAnswer, CoreLimits,
    CreateLocalApiTokenRequest, CreateLocalApiTokenResponse, CreateWebhookRequest,
    CreateWebhookResponse, DropsByCategory, HistoryCurveQuery, HistoryCurveResponse,
    HistoryExportQuery, HistoryExportResponse, HistoryPredictionsQuery, HistoryQuery,
    HistoryResponse, HistoryStatsQuery, HistoryStatsResponse, ImportTokenOutcome,
    ImportTokensFlowStatus, ImportTokensFlowView, InstallKind, Installation,
    JournalPredictionsPage, LiveUpdatesState, LocalApiPermission, LocalApiPreset,
    LocalApiTokenExpiry, LocalApiTokenView, LoginFlowStatus, LoginFlowView, LogsQuery,
    LogsResponse, NotificationPreview, NotificationPreviewEntry, NotificationPreviewRequest,
    NotificationTarget, NotificationTest, NotificationTestRequest, PointsByDay,
    PredictionExportQuery, PredictionExportResponse, ProxyTestResponse, ProxyTestTarget,
    RedeemRequest, RefreshCount, RegenerateWebhookSecretResponse, RequestsQuery, RequestsResponse,
    SettingsCaller, Snapshot, StrategyHistory, StrategyHistoryQuery, StreamerMinutes,
    StreamerPoints, StreamerPredictions, SupportRedeemRequest, SupportRedeemResponse,
    SupportRewardView, TokenCheck, UpdateWebhookRequest, WebhookView, BINARY_ASSET_PREFIX,
    CHANNELS_LOOKUP_MAX, FOLLOWS_MAX, HISTORY_EXPORT_MAX, HISTORY_LIMIT_DEFAULT, HISTORY_LIMIT_MAX,
    HISTORY_STATS_DAY_CHANNELS_MAX, HISTORY_STATS_MAX_SPAN_DAYS, HISTORY_STATS_TOP_MAX,
    LOGS_LIMIT_DEFAULT, LOGS_LIMIT_MAX, REQUESTS_LIMIT_DEFAULT, REQUESTS_LIMIT_MAX,
    TOKENS_IMPORT_MAX, TOKEN_LINE_MAX_CHARS,
};
use crate::badges::BadgeCatalog;
use crate::catalog::Catalog;
use crate::config::{AccountSettings, AccountSettingsPatch, GlobalSettings, NoticeKey};
use crate::domain::{BoxArts, Campaign, Channel};
use crate::error::{Error, ErrorCode, Result};
use crate::events::{EventContext, EventKind, MinerEvent, MinerKind, Notice, PauseReason};
use crate::miner::channel_reads::ChannelReads;
use crate::miner::creator_events::CreatorEvents;
use crate::notifications::Notifier;
use crate::requests::{RequestCursor, RequestFilter, RequestLog};
use crate::reward_campaigns::RewardCatalog;
use crate::spam::{BurstProgress, SpamBalance, SpamChannelView};
use crate::store::{
    AccountRecord, AccountSource, Credential, HistoryCurveFilter, HistoryExportFilter,
    HistoryFilter, HistoryStatsFilter, Store, VaultStatus,
};
use crate::twitch::auth::{self, DeviceCode, Poll};
use crate::twitch::identity::AccountIdentity;
use crate::twitch::TwitchHttp;
use miner_kit::feed::{Feed, FeedAnswer};
use miner_kit::local_api::dispatcher::{WebhookChange, WebhookParts, WebhookSource};
use miner_kit::local_api::store::{LocalApiStore, Tokens, WebhookRecord};
use miner_kit::local_api::webhooks::{WebhookSecret, WebhookTarget};
use miner_kit::local_api::{
    Denied, IpAllowlist, LocalToken, NewToken, Permission, Permissions, Preset,
};
use miner_kit::logs::LogFilter;
use miner_kit::predictions::journal::JournalPredictionCursor;
use miner_kit::predictions::PredictionExportFilter;
use miner_kit::server::supervisor::{DiscoveryTokens, MintedToken};
use miner_kit::settings_key::SettingsKey;
use miner_kit::sync::{locked, read_locked, write_locked};
use miner_kit::updates::UpdateAnnouncement;
use miner_kit::vault::{random_salt, SharedVault, Vault, VaultMode};
use miner_kit::view_state::ViewStates;
use miner_kit::whats_new::WhatsNew;
use zeroize::Zeroizing;

const RECENT_EVENTS: usize = 100;
// ! With one summary per account they all leave together: a dispatcher still busy with the first must
// find the others.
const SUMMARIES_HELD: usize = 256;
// ! Long enough that a user mashing the button never queues a burst of
// outbound requests, short enough to feel instant on the first try.
const TEST_ACTION_GAP: Duration = Duration::from_secs(5);
const PAUSE_TICK: Duration = Duration::from_secs(30);
const SLEEP_TICK: Duration = Duration::from_secs(30);

fn recent_kinds() -> Vec<EventKind> {
    EventKind::ALL
        .into_iter()
        .filter(|kind| kind.in_recent())
        .collect()
}

fn read_recent(store: &Store) -> Result<Vec<MinerEvent>> {
    let kinds = recent_kinds();
    let filter = HistoryFilter {
        kinds: Some(&kinds),
        ..HistoryFilter::default()
    };

    Ok(store.history(&filter, None, RECENT_EVENTS)?.0)
}

// ! A fresh read of this one account right before the save, so a pause or a settings
// save landing in between (see `Manager::account_settings`) is never clobbered by a
// stale copy of the other fields.
fn complete_one_account_game_entries(
    store: &Store,
    account_id: &str,
    campaigns: &[Campaign],
) -> Option<AccountRecord> {
    let mut record = match store.account(account_id) {
        Ok(Some(record)) => record,
        Ok(None) => return None,
        Err(error) => {
            tracing::warn!(%error, account = %account_id, "category entries not completed");

            return None;
        }
    };

    let settings = &mut record.settings;
    let changed =
        crate::catalog::complete_game_entries(&mut settings.farm.priority_categories, campaigns)
            | crate::catalog::complete_exclusions(&mut settings.exclusions, campaigns);

    if !changed {
        return None;
    }

    match store.save_account_settings(&record.id, &record.settings) {
        Ok(()) => Some(record),
        Err(error) => {
            tracing::warn!(%error, account = %record.id, "completed category entries not saved");

            None
        }
    }
}

// ! Only used before the manager (and the lock every other account-settings write
// takes, `account_settings`) exists: nothing can race a write yet, so none is needed here.
fn complete_account_game_entries(store: &Store, campaigns: &[Campaign]) -> Vec<AccountRecord> {
    let accounts = match store.accounts() {
        Ok(accounts) => accounts,
        Err(error) => {
            tracing::warn!(%error, "category entries not completed");

            return Vec::new();
        }
    };

    accounts
        .iter()
        .filter_map(|record| complete_one_account_game_entries(store, &record.id, campaigns))
        .collect()
}

// ! Twitch's search suggests nothing under this many letters.
pub(crate) const SEARCH_MIN_CHARS: usize = 2;
const SEARCH_MAX_CHARS: usize = 60;
// ! Twitch logins are 4 to 25 characters long: shorter text is only a
// fragment, not worth reading apart.
const LOGIN_MIN_CHARS: usize = 4;

// ! A wide curve span (90 days of 5-minute gains) can hold tens of
// thousands of pure balance rows: thinned below, annotations kept in full.
const CURVE_MAX_BALANCE_POINTS: usize = 2_000;

// ! Keeps every annotated event (a raid, a bet, a streak...) whole, and
// decimates the plain balance rows (`PointsEarned`/`PointsSpent`) evenly so
// the line stays representative without shipping every 5-minute tick; the
// first and last balance row of the span are always kept so the curve's
// start and end are exact.
fn thin_curve_events(events: Vec<MinerEvent>) -> Vec<MinerEvent> {
    let is_balance_only =
        |kind: EventKind| matches!(kind, EventKind::PointsEarned | EventKind::PointsSpent);
    let balance_count = events.iter().filter(|e| is_balance_only(e.kind)).count();

    if balance_count <= CURVE_MAX_BALANCE_POINTS {
        return events;
    }

    let stride = balance_count.div_ceil(CURVE_MAX_BALANCE_POINTS);
    let last_balance_index = events.iter().rposition(|e| is_balance_only(e.kind));
    let mut seen = 0usize;

    events
        .into_iter()
        .enumerate()
        .filter(|(index, event)| {
            if !is_balance_only(event.kind) {
                return true;
            }

            let keep = seen.is_multiple_of(stride) || Some(*index) == last_balance_index;
            seen += 1;

            keep
        })
        .map(|(_, event)| event)
        .collect()
}

const HISTORY_PRUNE_EVERY: Duration = Duration::from_secs(3600);
const REQUESTS_MAX_AGE: jiff::SignedDuration = jiff::SignedDuration::from_hours((365) * 24);
const REQUESTS_TICK: Duration = Duration::from_secs(60);
const TASK_STOP_TIMEOUT: Duration = Duration::from_secs(5);
pub(crate) const PASSPHRASE_MIN_CHARS: usize = 8;
const PASSPHRASE_TRIES: u32 = 5;
const PASSPHRASE_PAUSE: Duration = Duration::from_secs(30);
// ! A dispatcher lagging behind this many changes forgets them all at once
// (`WebhookChange::All`): nothing is ever delivered with a stale target.
const WEBHOOK_CHANGES_CAPACITY: usize = 64;
// ! Lets a `Sessions` elsewhere than the HTTP route (the desktop's remote
// access, any future caller) end a token's open streams the moment
// `revoke_local_api_token` runs, without that caller needing a reference to
// it.
const TOKEN_REVOCATIONS_CAPACITY: usize = 64;
const UPDATE_ANNOUNCED_KEY: &str = "update_announced";
const UPDATE_FAILED_KEY: &str = "update_failed";
const KEEP_AWAKE_REFUSED_KEY: &str = "keep_awake_refused";
const FIRST_STARTED_KEY: &str = "first_started_at";
pub const LAST_RUN_VERSION_KEY: &str = "last_run_version";
const STAR_PROMPT_DONE_KEY: &str = "star_prompt_done";
const STAR_PROMPT_AFTER_HOURS: i64 = 48;

struct LoginFlow {
    view: LoginFlowView,
    cancel: CancellationToken,
    // ! Set once the flow's task is over: `cancel_login` waits for it, so a
    // sign-in already saving its account never writes with a key a rekey or
    // a lock is about to replace.
    done: watch::Receiver<bool>,
}

struct ImportFlow {
    view: ImportTokensFlowView,
    cancel: CancellationToken,
    // ! A `watch`, not a one-shot: every concurrent `cancel_import_tokens`
    // call clones its own receiver off this one and observes the job's
    // own completion, not just whichever caller happened to see the flow
    // first (a `watch` replays its current value to a receiver created
    // after the job already sent it).
    done: watch::Receiver<bool>,
}

// ! Bundled so `finish_login` stays under clippy's argument limit:
// `new_account` only matters for a brand-new account, `existing_patch`
// only when applying a patch over an existing one; `source` always
// applies, see `finish_login`.
struct LoginOutcome<'a> {
    source: AccountSource,
    new_account: AccountSettings,
    // ! The identity of the token this login just produced: for an
    // existing account, `finish_login` only keeps its stored user agent
    // if the persona didn't change, see its own comment there.
    identity: AccountIdentity,
    existing_patch: Option<&'a AccountSettingsPatch>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SignedIn {
    pub(crate) account_id: String,
    pub(crate) refreshed: bool,
}

// ! What one import brings: tokens pasted together, or accounts of an accounts file.
enum ImportLines {
    Pasted {
        tokens: Vec<String>,
        http: Arc<TwitchHttp>,
        settings: AccountSettingsPatch,
        apply_existing_settings: bool,
    },
    Moved(Vec<accounts_file::MovedAccount>),
}

impl ImportLines {
    fn len(&self) -> usize {
        match self {
            Self::Pasted { tokens, .. } => tokens.len(),
            Self::Moved(accounts) => accounts.len(),
        }
    }
}

impl From<SignedIn> for ImportTokenOutcome {
    fn from(signed_in: SignedIn) -> Self {
        Self::Imported {
            account_id: signed_in.account_id,
            refreshed: signed_in.refreshed,
        }
    }
}

// ! A cancellation is no failed line: it goes back to pending instead (see `run_import`).
enum ImportLineError {
    Cancelled,
    Failed(Error),
}

impl From<Error> for ImportLineError {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

#[derive(Default)]
pub(crate) struct WrongPassphrases {
    count: u32,
    paused_until: Option<tokio::time::Instant>,
}

impl WrongPassphrases {
    pub(crate) fn paused(&self, now: tokio::time::Instant) -> bool {
        self.paused_until.is_some_and(|until| now < until)
    }

    pub(crate) fn record(&mut self, right: bool, now: tokio::time::Instant) {
        if right {
            *self = Self::default();

            return;
        }

        self.count += 1;

        if self.count >= PASSPHRASE_TRIES {
            self.count = 0;
            self.paused_until = Some(now + PASSPHRASE_PAUSE);
        }
    }
}

// ! What `authenticate_local_api_token` hands back on success: the grant for
// the route being checked, and the token's own identity for the per-token
// session `miner-server` keeps (so revoking that one token, not any other,
// ends its open streams).
pub struct AuthenticatedToken {
    pub id: String,
    pub permissions: Permissions,
    pub expires_at: Option<Timestamp>,
}

pub struct Manager {
    pub store: Store,
    // ! Held for the manager's life: one process per data folder.
    _data_lock: miner_kit::fs::DataDirLock,
    // ! A watch open before it is one the last run never ended.
    run_start: miner_kit::watches::RunStart,
    sleeps: Arc<miner_kit::clock::Sleeps>,
    vault: SharedVault,
    site_account: Arc<SiteAccount>,
    // ! Swapped when the default proxy changes: read through `http()` at each use.
    // ! `None` while the default proxy is set but unreadable: nothing that
    // would use it goes out at all, rather than straight from this address.
    http: std::sync::RwLock<Option<Arc<TwitchHttp>>>,
    device_id: String,
    install_id: String,
    catalog: Feed<Catalog, Store>,
    box_arts: BoxArts,
    channel_reads: ChannelReads,
    creator_events: CreatorEvents,
    badges: Feed<BadgeCatalog, Store>,
    rewards: Feed<RewardCatalog, Store>,
    installation: Installation,
    settings: RwLock<GlobalSettings>,
    accounts: Mutex<HashMap<String, AccountHandle>>,
    // ! Shared by every writer of an account's settings (a login, a pause, a settings
    // save, the catalogue's category completion): each re-reads the account fresh under
    // this lock, writes back and hands the copy to the running account before letting
    // go, so none of them can clobber another's change with a stale copy, in the store
    // or in the running account.
    account_settings: Mutex<()>,
    follow_syncs: follow_sync::FollowSyncs,
    // ! One global settings save at a time: two would each read the current
    // proxies, and the slower one could swap in clients the store no longer
    // names.
    global_settings: Mutex<()>,
    carried_stats: std::sync::Mutex<HashMap<String, AccountStats>>,
    events: broadcast::Sender<MinerEvent>,
    webhook_changes: broadcast::Sender<WebhookChange>,
    token_revocations: broadcast::Sender<String>,
    notifier: Notifier,
    login: Mutex<Option<LoginFlow>>,
    import: Mutex<Option<ImportFlow>>,
    pub changed: Arc<Notify>,
    pub logs: miner_kit::logs::LogBuffer,
    pub requests: RequestLog,
    cancel: CancellationToken,
    banners: Banners,
    recent: std::sync::Mutex<VecDeque<MinerEvent>>,
    start_failures: std::sync::Mutex<HashMap<String, Error>>,
    // ! The version told since the app started; its lock also keeps two checks from telling it twice.
    update_told: std::sync::Mutex<Option<String>>,
    update_available: std::sync::Mutex<Option<AvailableUpdate>>,
    update_checked_at: std::sync::Mutex<Option<jiff::Timestamp>>,
    // ! When the "star the repository" window may show; None once it was closed.
    star_prompt_at: std::sync::Mutex<Option<jiff::Timestamp>>,
    whats_new: WhatsNew,
    view_states: ViewStates,
    // ! A key derivation takes 64 MiB and a good part of a second: one at a time.
    deriving: Mutex<()>,
    // ! Taken whole by a lock, an unlock and a key switch; shared by whatever
    // seals with the vault or starts an account outside of those (`vault_user`).
    vault_change: RwLock<()>,
    wrong_passphrases: std::sync::Mutex<WrongPassphrases>,
    restarts: std::sync::Mutex<HashMap<String, Arc<Mutex<()>>>>,
    // ! Last broadcast state: compared each tick so an account only gets a
    // journal line on an actual transition, not every tick it stays the same.
    // ! Every running account follows it: an edge reaches each one without a command queued.
    quiet_window: watch::Sender<bool>,
    quiet_hours: watch::Sender<crate::config::QuietWindowSettings>,
    drop_ready: watch::Sender<crate::config::DropReadyNotice>,
    proxy_test_at: std::sync::Mutex<Option<tokio::time::Instant>>,
    // ! One gate per target: testing Discord does not block Telegram.
    notification_test_at: std::sync::Mutex<HashMap<NotificationTarget, tokio::time::Instant>>,
    // ! See `single_flight`.
    check_token_busy: std::sync::Mutex<bool>,
    spam: Arc<SpamPoints>,
    // ! The day's summary once sent, for the desktop app and the open dashboards.
    summaries: broadcast::Sender<Arc<crate::notifications::DaySummary>>,
    summary_images:
        tokio::sync::OnceCell<miner_kit::notifications::ImageCache<crate::requests::RequestKind>>,
    // ! The local API's own tokens, hashed with a key separate from the
    // vault: never sealed, so they stay usable while the vault is locked.
    local_api_tokens: Tokens,
    steam: steam::SteamState,
}

impl Manager {
    pub fn open(
        data_dir: &Path,
        logs: miner_kit::logs::LogBuffer,
        installation: Installation,
        api_url: url::Url,
    ) -> Result<Arc<Self>> {
        miner_kit::logs::log_panics();

        miner_kit::fs::private_dir(data_dir).map_err(|error| Error::Storage(error.to_string()))?;

        let data_lock = miner_kit::fs::lock_data_dir(data_dir)
            .map_err(|error| Error::Storage(error.to_string()))?;
        let store = Store::open(data_dir)?;
        let (settings, opened) = store.load_global_settings()?;
        let local_api_tokens =
            Tokens::open(&store.dir).map_err(|error| Error::Storage(error.to_string()))?;

        let device_id = match store.get_setting("device_id")? {
            Some(id) => id,
            None => {
                let id = miner_kit::ids::random_device_id();
                store.set_setting("device_id", &id)?;
                id
            }
        };
        // ! An id already stored, an earlier release's included, is kept so an
        // upgrade in place stays the same installation.
        let install_id = match store.get_setting("install_id")? {
            Some(id) => id,
            None => {
                let id = miner_kit::ids::random_uuid_v7();
                store.set_setting("install_id", &id)?;
                id
            }
        };
        let last_run = store.get_setting(LAST_RUN_VERSION_KEY)?;
        let whats_new = WhatsNew::open(&store, crate::VERSION, last_run.as_deref())
            .map_err(|error| Error::Storage(error.to_string()))?;

        pins::note_before(&store, last_run.is_some())?;

        let vault: SharedVault = Arc::new(std::sync::RwLock::new(store.open_default_vault()?));

        let catalog = Catalog::kept(&store);
        complete_account_game_entries(&store, &catalog.campaigns);
        let box_arts = BoxArts::default();
        box_arts.remember_categories(catalog.campaigns.iter().flat_map(Campaign::played));
        let badges = BadgeCatalog::kept(&store);
        box_arts.remember_categories(badges.categories());
        let rewards = RewardCatalog::kept(&store);
        let run_start = store.run_start()?;
        let recent = read_recent(&store)?;
        let follow_syncs = follow_sync::FollowSyncs::open(&store)?;
        let (events, _) = broadcast::channel(512);
        let changed = Arc::new(Notify::new());
        let cancel = CancellationToken::new();
        let spam = SpamPoints::new(
            store.clone(),
            events.clone(),
            changed.clone(),
            cancel.clone(),
        );
        let requests = crate::requests::log(Some(store.clone()));
        let http = (!opened.unreadable.contains(&"default_proxy"))
            .then(|| shared_http(&device_id, &settings.default_proxy, &requests))
            .transpose()?;
        let mut account_config = crate::account::config(api_url, installation.kind, &install_id);

        account_config.route = start_account_route(
            &settings.account_proxy,
            opened.unreadable.contains(&"account_proxy"),
        );

        let site_account = crate::account::link(
            account_config,
            installation.kind,
            &store,
            vault.clone(),
            changed.clone(),
        )?;
        let catalog_client = crate::catalog::catalog_client(requests.clone(), &site_account)?;
        let badges_client = crate::badges::badges_client(requests.clone(), &site_account)?;
        let rewards_client =
            crate::reward_campaigns::rewards_client(requests.clone(), &site_account)?;
        let feed_store = Arc::new(store.clone());

        Ok(Arc::new(Self {
            notifier: Notifier::new(&settings, requests.clone(), installation.kind)?,
            store,
            _data_lock: data_lock,
            run_start,
            sleeps: Arc::default(),
            vault,
            site_account,
            http: std::sync::RwLock::new(http.map(Arc::new)),
            device_id,
            install_id,
            catalog: Feed::new(catalog, catalog_client, feed_store.clone(), changed.clone()),
            box_arts,
            channel_reads: ChannelReads::default(),
            creator_events: CreatorEvents::default(),
            badges: Feed::new(badges, badges_client, feed_store.clone(), changed.clone()),
            rewards: Feed::new(rewards, rewards_client, feed_store, changed.clone()),
            installation,
            drop_ready: watch::Sender::new(settings.notifications.drop_ready),
            quiet_hours: watch::Sender::new(settings.quiet_window.clone()),
            settings: RwLock::new(settings),
            accounts: Mutex::new(HashMap::new()),
            account_settings: Mutex::new(()),
            follow_syncs,
            global_settings: Mutex::new(()),
            carried_stats: std::sync::Mutex::new(HashMap::new()),
            events,
            webhook_changes: broadcast::channel(WEBHOOK_CHANGES_CAPACITY).0,
            summaries: broadcast::channel(SUMMARIES_HELD).0,
            summary_images: tokio::sync::OnceCell::new(),
            token_revocations: broadcast::channel(TOKEN_REVOCATIONS_CAPACITY).0,
            login: Mutex::new(None),
            import: Mutex::new(None),
            changed,
            logs,
            requests,
            cancel,
            banners: Banners::default(),
            recent: std::sync::Mutex::new(recent.into()),
            start_failures: std::sync::Mutex::new(HashMap::new()),
            update_told: std::sync::Mutex::new(None),
            update_available: std::sync::Mutex::new(None),
            update_checked_at: std::sync::Mutex::new(None),
            star_prompt_at: std::sync::Mutex::new(None),
            whats_new,
            view_states: ViewStates::new(),
            deriving: Mutex::new(()),
            vault_change: RwLock::new(()),
            wrong_passphrases: std::sync::Mutex::new(WrongPassphrases::default()),
            restarts: std::sync::Mutex::new(HashMap::new()),
            quiet_window: watch::Sender::new(false),
            proxy_test_at: std::sync::Mutex::new(None),
            notification_test_at: std::sync::Mutex::new(HashMap::new()),
            check_token_busy: std::sync::Mutex::new(false),
            spam: Arc::new(spam),
            local_api_tokens,
            steam: steam::SteamState::new(),
        }))
    }

    pub fn install_kind(&self) -> InstallKind {
        self.installation.kind
    }

    // ! The server's dashboard has a public address: the notification webhook no longer reaches
    // the local network unless the user allows it.
    pub fn set_public_dashboard(&self, public: bool) {
        self.notifier.set_public_dashboard(public);
    }

    pub async fn start(self: &Arc<Self>) {
        if let Err(e) = self.plan_star_prompt() {
            tracing::debug!(error = %e, "star prompt date not read");
        }

        let event_receiver = self.events.subscribe();

        if let Err(e) = self.note_version(crate::VERSION) {
            tracing::debug!(error = %e, "version change not read");
        }

        let this = self.clone();
        tokio::spawn(async move { this.catalog_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.badges_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.rewards_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.steam_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.follow_sync_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.listed_names_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.event_loop(event_receiver).await });

        // ! Seeded before the pause loop or any account spawns: otherwise its
        // first tick can see a false->true transition mid-window at restart
        // and journal "Paused" for whichever accounts already spawned by
        // then, depending on timing.
        self.quiet_window
            .send_replace(self.quiet_window_now().await);

        let this = self.clone();
        tokio::spawn(async move { this.pause_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.sleep_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.summary_loop().await });

        if read_locked(&self.vault).is_some() {
            self.activate_site_account().await;
            self.spawn_all_accounts().await;
        }
    }

    async fn activate_site_account(self: &Arc<Self>) {
        let fetched_at = self.catalog.state.read().await.fetched_at;
        let accounts = Arc::new(LiveAccounts(Arc::downgrade(self)));

        self.site_account
            .activate(&self.cancel, fetched_at, accounts);
        // ! Its session reads the Steam account linked on the site.
        self.steam.changed.notify_one();
    }

    // ! Read from the stored settings and the tasks' last snapshots: the live
    // status never waits on an account's own loop. An unreadable store is an
    // error, never an installation without accounts.
    async fn live_accounts(
        &self,
        detail: miner_kit::account::status::Detail,
    ) -> std::result::Result<
        Vec<miner_kit::account::status::AccountStatus>,
        miner_kit::account::status::SourceError,
    > {
        let records = self.store.accounts()?;
        let unlocked = self.vault_status().await.unlocked;
        let now = Timestamp::now();
        let (shown, quiet_until) = {
            let settings = self.settings.read().await;

            (
                self.shown_status(&settings, unlocked, now),
                settings.quiet_window.ends_after(now),
            )
        };
        let handles = self.accounts.lock().await;

        Ok(records
            .iter()
            .map(|record| {
                let handle = handles.get(&record.id);
                let snapshot = handle.map(|handle| handle.snapshot.borrow());
                let sheet = handle.map(|handle| handle.sheet.borrow());
                let (status, problem, slots) = match &snapshot {
                    Some(account) => (
                        shown.task_status(account.status, &record.settings),
                        account.problem,
                        &account.slots[..],
                    ),
                    None => {
                        let (status, problem) = shown.taskless(&record.id);

                        (status, problem, &[][..])
                    }
                };
                let sheet = (detail == miner_kit::account::status::Detail::Sheets
                    && record.settings.sync_account)
                    .then(|| sheet.as_deref().cloned().unwrap_or_default());

                crate::account::live_account(crate::account::LiveRead {
                    id: &record.id,
                    login: &record.login,
                    settings: &record.settings,
                    status,
                    problem,
                    quiet_until,
                    now,
                    slots,
                    sheet,
                })
            })
            .collect())
    }

    pub async fn shutdown(&self) {
        self.cancel.cancel();
        self.spam.interrupt().await;

        let handles: Vec<AccountHandle> =
            self.accounts.lock().await.drain().map(|(_, h)| h).collect();

        join_all(handles.into_iter().map(stop_task)).await;
        self.site_account.deactivate().await;
        self.notifier.shutdown();
        self.requests.flush();
        self.store.checkpoint();
    }

    // ! Stable across restarts, never shown to the user: the per-install
    // cookie name and the catalogue client both derive from it.
    pub fn install_id(&self) -> &str {
        &self.install_id
    }

    pub fn subscribe(&self) -> broadcast::Receiver<MinerEvent> {
        self.events.subscribe()
    }

    pub fn subscribe_bursts(&self) -> broadcast::Receiver<BurstProgress> {
        self.spam.subscribe()
    }

    pub fn subscribe_webhook_changes(&self) -> broadcast::Receiver<WebhookChange> {
        self.webhook_changes.subscribe()
    }

    // ! Every `Sessions` that wants a revoked token's open streams ended at
    // once, whichever server minted or holds them.
    pub fn subscribe_token_revocations(&self) -> broadcast::Receiver<String> {
        self.token_revocations.subscribe()
    }
}

impl WebhookSource for Manager {
    type Event = MinerEvent;

    fn event_kind(event: &MinerEvent) -> &str {
        event.kind.as_str()
    }

    fn subscribe_events(&self) -> broadcast::Receiver<MinerEvent> {
        self.subscribe()
    }

    fn subscribe_webhook_changes(&self) -> broadcast::Receiver<WebhookChange> {
        self.webhook_changes.subscribe()
    }

    fn webhook_targets_for(&self, kind: &str) -> Vec<WebhookParts> {
        Manager::webhook_targets_for(self, kind)
    }

    fn webhook_target_by_id(&self, id: &str) -> Option<WebhookParts> {
        Manager::webhook_target_by_id(self, id)
    }
}

// ! Home Assistant discovery mints a read-only, never-expiring token and
// keeps its sealed secret beside the Supervisor's message.
impl DiscoveryTokens for Manager {
    type Error = Error;

    fn settings_key(&self) -> &SettingsKey {
        self.store.settings_key()
    }

    fn token_matches(&self, id: &str, secret: &str) -> Result<bool> {
        Ok(self.local_api_tokens.holds(&self.store, id, secret)?)
    }

    fn mint_read_only(&self, name: &str) -> Result<MintedToken> {
        let created = self.create_local_api_token(CreateLocalApiTokenRequest {
            name: name.to_owned(),
            preset: Some(LocalApiPreset::ReadOnly),
            permissions: Vec::new(),
            allowlist: Vec::new(),
            expiry: LocalApiTokenExpiry::Never,
        })?;

        Ok(MintedToken {
            id: created.token.id,
            secret: created.secret,
        })
    }

    fn revoke_if_present(&self, id: &str) -> Result<()> {
        if self.local_api_tokens.revoke(&self.store, id)?.is_some() {
            let _ = self.token_revocations.send(id.to_owned());
        }

        Ok(())
    }
}

fn known_event_names(events: &[String]) -> Result<()> {
    match events
        .iter()
        .find(|name| EventKind::from_name(name).is_none())
    {
        Some(unknown) => Err(Error::InvalidRequest(format!("unknown event {unknown:?}"))),
        None => Ok(()),
    }
}

fn local_api_token_view(token: LocalToken) -> LocalApiTokenView {
    LocalApiTokenView {
        preset: Preset::matching(token.permissions).map(LocalApiPreset::from_preset),
        permissions: token
            .permissions
            .iter()
            .map(LocalApiPermission::from_permission)
            .collect(),
        allowlist: token
            .allowlist
            .entries()
            .iter()
            .map(ToString::to_string)
            .collect(),
        id: token.id,
        name: token.name,
        created_at: token.created_at,
        expires_at: token.expires_at,
        last_used_at: token.last_used_at,
    }
}

fn webhook_view(record: WebhookRecord) -> WebhookView {
    WebhookView {
        id: record.id,
        url: record.url,
        events: record.events,
        enabled: record.enabled,
        allow_private: record.allow_private,
        created_at: record.created_at,
    }
}

// ! A gate shared by every test-before-saving action: a button mashed fast
// waits instead of sending another round-trip with the typed secret.
fn check_test_rate_limit(gate: &std::sync::Mutex<Option<tokio::time::Instant>>) -> Result<()> {
    let mut last = locked(gate);
    let now = tokio::time::Instant::now();

    if last.is_some_and(|at| now.duration_since(at) < TEST_ACTION_GAP) {
        return Err(Error::ActionRateLimited);
    }

    *last = Some(now);

    Ok(())
}

// ! One check in flight at a time: a second one (another tab, a race) is
// refused instead of paced behind a fixed delay: the caller already walks
// a whole list one line at a time on its own.
fn single_flight(gate: &std::sync::Mutex<bool>) -> Result<SingleFlightGuard<'_>> {
    let mut busy = locked(gate);

    if *busy {
        return Err(Error::ActionRateLimited);
    }

    *busy = true;

    Ok(SingleFlightGuard(gate))
}

struct SingleFlightGuard<'a>(&'a std::sync::Mutex<bool>);

impl Drop for SingleFlightGuard<'_> {
    fn drop(&mut self) {
        *locked(self.0) = false;
    }
}

// ! One slot per `NotificationTarget`: testing Discord does not block
// Telegram or the webhook.
fn check_notification_test_rate_limit(
    gate: &std::sync::Mutex<HashMap<NotificationTarget, tokio::time::Instant>>,
    target: NotificationTarget,
) -> Result<()> {
    let mut gate = locked(gate);
    let now = tokio::time::Instant::now();

    if gate
        .get(&target)
        .is_some_and(|at| now.duration_since(*at) < TEST_ACTION_GAP)
    {
        return Err(Error::ActionRateLimited);
    }

    gate.insert(target, now);

    Ok(())
}

fn validate_pause_until(until: Option<jiff::Timestamp>, now: jiff::Timestamp) -> Result<()> {
    if until.is_some_and(|until| until <= now) {
        return Err(Error::InvalidRequest(
            "the pause deadline must be in the future".into(),
        ));
    }

    Ok(())
}

// ! Built from a stored `DROP_CLAIMED` event for the CSV export: the row a
// spreadsheet shows, not wire-shaped for the API on its own (see
// `HistoryExportResponse`, which already holds the finished CSV text).
struct ClaimedDropRow {
    at: Timestamp,
    account_login: String,
    // ! Empty when the stored event predates the field, or Twitch's category is unknown.
    category: String,
    campaign: String,
    drop: String,
    minutes: Option<u32>,
    mining_type: &'static str,
}

fn claimed_drops_csv(rows: &[ClaimedDropRow]) -> String {
    let mut csv = String::from(miner_kit::text::CSV_BOM);
    csv.push_str("Date,Account,Category,Campaign,Drop,Minutes,Mining type\r\n");

    for row in rows {
        let at = row.at.to_string();
        let minutes = row.minutes.map(|minutes| minutes.to_string());

        miner_kit::text::push_csv_row(
            &mut csv,
            [
                at.as_str(),
                row.account_login.as_str(),
                row.category.as_str(),
                row.campaign.as_str(),
                row.drop.as_str(),
                minutes.as_deref().unwrap_or_default(),
                row.mining_type,
            ],
        );
    }

    csv
}

// ! A proxy the client refuses leaves these requests direct, rather than
// failing every sign-in and lookup.
fn shared_http(device_id: &str, proxy: &str, requests: &RequestLog) -> Result<TwitchHttp> {
    TwitchHttp::new(device_id.to_owned(), Some(proxy), requests.clone()).or_else(|error| {
        tracing::warn!(%error, "default proxy rejected, continuing without it");
        TwitchHttp::new(device_id.to_owned(), None, requests.clone())
    })
}

// ! The product site gets the account proxy, or nothing: unreadable (a key from
// another backup) or refused, every request to ttv-alerts.com stays blocked
// rather than going out direct from this address.
fn start_account_route(proxy: &str, unreadable: bool) -> miner_kit::account::Route {
    use miner_kit::account::Route;

    if unreadable {
        tracing::warn!("the account proxy cannot be read: nothing goes to ttv-alerts.com until it is set again");

        return Route::Blocked;
    }

    let proxy = proxy.trim();

    if proxy.is_empty() {
        return Route::Direct;
    }

    match crate::twitch::parse_proxy(proxy) {
        Ok(proxy) => Route::proxy(proxy),
        Err(error) => {
            tracing::warn!(%error, "account proxy rejected: nothing goes to ttv-alerts.com until it is fixed");

            Route::Blocked
        }
    }
}

// ! A refused proxy is reported as invalid, not swallowed into a different
// error: the setting that caused it is what the user must fix.
fn proxied_http(device_id: &str, proxy: Option<&str>, requests: &RequestLog) -> Result<TwitchHttp> {
    TwitchHttp::new(device_id.to_owned(), proxy, requests.clone()).map_err(|error| {
        match (error, proxy) {
            (Error::InvalidProxy(why), _) => Error::InvalidProxy(why),
            (other, Some(_)) => Error::InvalidProxy(other.to_string()),
            (other, None) => other,
        }
    })
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| Error::Storage(error.to_string()))?
}

fn request_filter(query: &RequestsQuery) -> RequestFilter<'_> {
    RequestFilter {
        account_ids: query.account_ids.as_deref(),
        kinds: query.kinds.as_deref(),
        errors_only: query.errors_only.unwrap_or(false),
    }
}

fn within_lookup_max(count: usize) -> Result<()> {
    if count > CHANNELS_LOOKUP_MAX {
        return Err(Error::InvalidRequest(format!(
            "{count} channels, at most {CHANNELS_LOOKUP_MAX}"
        )));
    }

    Ok(())
}

fn within_token_line_max(line: &str) -> Result<()> {
    if line.chars().nth(TOKEN_LINE_MAX_CHARS).is_some() {
        return Err(Error::InvalidToken);
    }

    Ok(())
}

// ! Two tasks of one account must never run together: both would send the
// beacon, and the old one could save a stale session.
async fn stop_task(handle: AccountHandle) {
    handle.cancel.cancel();

    let mut task = handle.task;

    if tokio::time::timeout(TASK_STOP_TIMEOUT, &mut task)
        .await
        .is_err()
    {
        tracing::info!(account = %handle.id, "account task still busy after the stop timeout, aborted");

        task.abort();

        let _ = task.await;
    }
}

struct LiveAccounts(std::sync::Weak<Manager>);

impl miner_kit::account::status::StatusSource for LiveAccounts {
    fn accounts(
        &self,
        detail: miner_kit::account::status::Detail,
    ) -> miner_kit::account::status::StatusFuture<'_> {
        Box::pin(async move {
            match self.0.upgrade() {
                Some(manager) => manager.live_accounts(detail).await,
                None => Err("the miner has stopped".into()),
            }
        })
    }
}

fn history_page_from(store: &Store, query: &HistoryQuery) -> Result<HistoryResponse> {
    let limit = query
        .limit
        .unwrap_or(HISTORY_LIMIT_DEFAULT)
        .clamp(1, HISTORY_LIMIT_MAX) as usize;
    let filter = HistoryFilter {
        account_ids: query.account_ids.as_deref(),
        category: query.category,
        kinds: query.kinds.as_deref(),
    };
    let (events, next_before_id) = store.history(&filter, query.before_id, limit)?;

    Ok(HistoryResponse {
        events,
        next_before_id,
    })
}

fn history_predictions_from(
    store: &Store,
    query: &HistoryPredictionsQuery,
) -> Result<JournalPredictionsPage> {
    let limit = query
        .limit
        .unwrap_or(HISTORY_LIMIT_DEFAULT)
        .clamp(1, HISTORY_LIMIT_MAX) as usize;
    let before = match (query.before_at, query.before_row) {
        (Some(before_at), Some(before_row)) => Some(JournalPredictionCursor {
            before_at,
            before_row,
        }),
        (None, None) => None,
        _ => {
            return Err(Error::InvalidRequest(
                "before_at and before_row come together".to_owned(),
            ))
        }
    };

    store.journal_predictions(query.account_ids.as_deref(), before, limit)
}

fn history_export_from(store: &Store, query: &HistoryExportQuery) -> Result<HistoryExportResponse> {
    let filter = HistoryExportFilter {
        account_ids: query.account_ids.as_deref(),
    };
    let events = store.claimed_drops(&filter, HISTORY_EXPORT_MAX)?;
    let rows: Vec<ClaimedDropRow> = events
        .iter()
        .map(|event| ClaimedDropRow {
            at: event.at,
            account_login: event.account_login.clone(),
            category: event.context.category.clone().unwrap_or_default(),
            campaign: event.context.campaign_name.clone().unwrap_or_default(),
            drop: event.context.drop_name.clone().unwrap_or_default(),
            minutes: event.context.required,
            mining_type: event
                .context
                .miner
                .map(|miner| miner.export_name(event.context.badgeless_quest == Some(true)))
                .unwrap_or_default(),
        })
        .collect();
    let csv = claimed_drops_csv(&rows);
    let (category_counts, total) = store.claimed_drops_counts(&filter)?;
    let mut counts: Vec<CategoryCount> = category_counts
        .into_iter()
        .map(|(category, count)| CategoryCount { category, count })
        .collect();

    counts.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.category.cmp(&b.category))
    });

    Ok(HistoryExportResponse {
        csv,
        counts,
        truncated: total > rows.len() as u64,
    })
}

fn predictions_export_from(
    store: &Store,
    query: &PredictionExportQuery,
) -> Result<PredictionExportResponse> {
    let filter = PredictionExportFilter {
        account_ids: query.account_ids.as_deref(),
        channels: query.channels.as_deref(),
        since: query.since,
        until: query.until,
    };
    let mut records = store.predictions(&filter, HISTORY_EXPORT_MAX + 1)?;
    let truncated = records.len() > HISTORY_EXPORT_MAX;

    records.truncate(HISTORY_EXPORT_MAX);

    Ok(PredictionExportResponse {
        content: miner_kit::predictions::render(&records, query.format)?,
        predictions: records.len() as u32,
        truncated,
    })
}
