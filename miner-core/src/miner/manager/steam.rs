use super::*;

use std::collections::{BTreeMap, BTreeSet};

use miner_kit::account::{ConnectionState, Error as KitError, Session};

use crate::api::{SteamLibraryResponse, SteamLinkGames, SteamLinkView, SteamView};
use crate::config::{is_steam_id, SteamSettings};
use crate::miner::record_account_event;
use crate::steam::{
    each_app_once, map_like, site_library, OwnedGames, SteamAccount, SteamClient, SteamGame,
    SteamLibraries, SteamLibrary, SteamOwnedGame, SteamProblem, SteamSource, LIBRARY_REFRESH,
    LIBRARY_RETRY, STEAM_API_URL,
};
use crate::steam_links::{self, SteamLink};

// ! The last libraries read, in the settings table: a restart within
// `LIBRARY_REFRESH` keeps them instead of reading again.
const LIBRARY_KEY: &str = "steam_libraries";
// ! The ids of the accounts whose Steam accounts were chosen (`pick_lone_steam_link`).
const CHOSEN_KEY: &str = "steam_links_chosen";

#[derive(Default)]
struct Held {
    libraries: SteamLibraries,
    // ! Worked out once per change: each Steam account's Twitch games, and
    // what the accounts rank with.
    twitch: BTreeMap<String, Vec<SteamGame>>,
    owned: OwnedGames,
    // ! What kept the site's list from being read; its links stay as last read.
    site_problem: Option<SteamProblem>,
    // ! `None`: due now.
    site_next: Option<Timestamp>,
    key_next: Option<Timestamp>,
}

impl Held {
    fn settle(&mut self) {
        self.twitch = self
            .libraries
            .links()
            .into_iter()
            .map(|library| (library.account.steam_id.clone(), library.twitch_games()))
            .collect();
        self.owned = OwnedGames::of(&self.libraries);
    }

    // ! The Steam accounts the accounts' `steam_links` may still name: the
    // site's, and the own key's even while it cannot be read.
    fn known(&self, settings: &SteamSettings) -> BTreeSet<String> {
        let mut known: BTreeSet<String> = self
            .libraries
            .site
            .iter()
            .map(|library| library.account.steam_id.clone())
            .collect();

        if settings.own_key() {
            known.insert(settings.steam_id.clone());
        }

        known
    }

    fn names(&self) -> BTreeMap<String, String> {
        self.libraries
            .links()
            .into_iter()
            .map(|library| {
                (
                    library.account.steam_id.clone(),
                    library.account.shown_name().to_owned(),
                )
            })
            .collect()
    }

    fn site_games(&self) -> Vec<SteamOwnedGame> {
        self.libraries
            .site
            .iter()
            .flat_map(|library| library.games.iter().cloned())
            .collect()
    }
}

pub(super) struct SteamState {
    // ! The owned games each account ranks with its « Owned Steam games » row.
    pub(super) owned: watch::Sender<OwnedGames>,
    held: std::sync::Mutex<Held>,
    // ! Told when the Steam settings or the site's sign-in change.
    pub(super) changed: Notify,
    // ! One read at a time: the loop's, or one asked by hand that answers
    // once it is over.
    reading: Mutex<()>,
}

impl SteamState {
    pub(super) fn new() -> Self {
        Self {
            owned: watch::channel(OwnedGames::default()).0,
            held: std::sync::Mutex::new(Held::default()),
            changed: Notify::new(),
            reading: Mutex::new(()),
        }
    }
}

// ! The account signed in on the site, also while the site cannot be reached.
fn site_session(session: Option<&Session>) -> Option<&Session> {
    session.filter(|session| session.state().signed_in())
}

fn signed_out(session: Option<&Session>) -> bool {
    session.is_some_and(|session| !session.state().signed_in())
}

// ! Sooner after a failure that may pass.
fn next_read(problem: Option<SteamProblem>) -> std::time::Duration {
    match problem {
        Some(
            SteamProblem::SteamUnreachable
            | SteamProblem::MapUnreachable
            | SteamProblem::SiteUnreachable,
        ) => LIBRARY_RETRY,
        _ => LIBRARY_REFRESH,
    }
}

fn after(now: Timestamp, wait: std::time::Duration) -> Option<Timestamp> {
    now.checked_add(wait).ok()
}

fn steam_link(steam_id: &str) -> Result<()> {
    if is_steam_id(steam_id) {
        return Ok(());
    }

    Err(Error::InvalidRequest("not a SteamID64".into()))
}

async fn site_state_changed(state: &mut Option<watch::Receiver<ConnectionState>>) {
    if let Some(state) = state {
        if state.changed().await.is_ok() {
            return;
        }
    }

    std::future::pending().await
}

impl Manager {
    pub(super) async fn steam_loop(self: Arc<Self>) {
        self.load_steam_libraries();
        self.publish_owned_games();

        loop {
            let settings = self.settings.read().await.steam.clone();
            let session = self.site_account.session();
            let mut site_state = session.as_ref().map(Session::subscribe);
            let wait = {
                let _reading = self.steam.reading.lock().await;

                self.steam_step(&settings, session.as_ref()).await
            };

            self.pick_lone_steam_link(&settings).await;
            self.publish_owned_games();

            tokio::select! {
                _ = self.cancel.cancelled() => return,
                _ = async {
                    match wait {
                        Some(wait) => tokio::time::sleep(wait).await,
                        None => std::future::pending().await,
                    }
                } => {}
                _ = self.steam.changed.notified() => {}
                _ = site_state_changed(&mut site_state) => {}
            }
        }
    }

    fn load_steam_libraries(&self) {
        let stored = match self.store.get_setting(LIBRARY_KEY) {
            Ok(stored) => stored,
            Err(error) => {
                tracing::warn!(%error, "the last Steam libraries could not be read");

                None
            }
        };
        let Some(libraries) = stored.and_then(|text| {
            serde_json::from_str::<SteamLibraries>(&text)
                .inspect_err(
                    |error| tracing::warn!(%error, "the last Steam libraries are unreadable"),
                )
                .ok()
        }) else {
            return;
        };
        let mut held = locked(&self.steam.held);

        held.site_next = libraries
            .site_read_at
            .and_then(|read_at| after(read_at, LIBRARY_REFRESH));
        // ! A key read that failed is read again at the start.
        held.key_next = libraries
            .key
            .as_ref()
            .filter(|key| key.problem.is_none())
            .and_then(|key| key.read_at)
            .and_then(|read_at| after(read_at, LIBRARY_REFRESH));
        held.libraries = libraries;
        held.settle();
    }

    // ! How long until the next read is due; `None`: only a change starts one.
    async fn steam_step(
        &self,
        settings: &SteamSettings,
        session: Option<&Session>,
    ) -> Option<std::time::Duration> {
        let now = Timestamp::now();
        // ! Signed in since: the games left unmapped are mapped at once.
        let signed_in =
            session.is_some_and(|session| matches!(session.state(), ConnectionState::Connected));
        let waiting = |library: &SteamLibrary| {
            signed_in && library.problem == Some(SteamProblem::MapSignInNeeded)
        };

        if settings.own_key() {
            let due = {
                let held = locked(&self.steam.held);

                held.libraries
                    .key
                    .as_ref()
                    .is_none_or(|key| key.account.steam_id != settings.steam_id || waiting(key))
                    || held.key_next.is_none_or(|next| next <= now)
            };

            if due {
                self.read_with_key(settings, session).await;
            }
        } else {
            self.forget_key();
        }

        match site_session(session) {
            Some(session) => {
                let due = {
                    let held = locked(&self.steam.held);

                    held.site_next.is_none_or(|next| next <= now)
                        || held.libraries.site.iter().any(waiting)
                };

                if due {
                    self.read_from_site(settings, session).await;
                }
            }
            // ! A locked app has no session: its last libraries stay.
            None if signed_out(session) => self.forget_site(),
            None => {}
        }

        let held = locked(&self.steam.held);
        let key = held.libraries.key.is_some().then_some(held.key_next);
        let site = site_session(session).map(|_| held.site_next);
        let next = [key, site].into_iter().flatten().flatten().min()?;

        Some(Timestamp::now().duration_until(next).unsigned_abs())
    }

    fn forget_key(&self) {
        let mut held = locked(&self.steam.held);

        if held.libraries.key.is_none() {
            return;
        }

        held.libraries.key = None;
        held.key_next = None;
        held.settle();
        self.store_steam_libraries(&held.libraries);
        drop(held);

        self.changed.notify_waiters();
    }

    // ! Signed out of the site: what it told is gone, never taken from the
    // accounts' `steam_links` (signing in again brings it back).
    fn forget_site(&self) {
        let mut held = locked(&self.steam.held);

        if held.libraries.site.is_empty() && held.site_problem.is_none() {
            return;
        }

        held.libraries.site.clear();
        held.libraries.site_read_at = None;
        held.site_problem = None;
        held.site_next = None;
        held.settle();
        self.store_steam_libraries(&held.libraries);
        drop(held);

        self.changed.notify_waiters();
    }

    async fn read_with_key(&self, settings: &SteamSettings, session: Option<&Session>) {
        let before = locked(&self.steam.held)
            .libraries
            .key
            .clone()
            .filter(|key| key.account.steam_id == settings.steam_id);
        let read = match self.steam_client() {
            Ok(client) => match client.owned_games(settings).await {
                Ok(mut games) => {
                    let account = client.player(settings).await;
                    let before_games = before.as_ref().map(|key| key.games.as_slice());
                    let problem = map_games(
                        &client,
                        &mut games,
                        before_games.unwrap_or_default(),
                        session,
                    )
                    .await;

                    Ok(SteamLibrary {
                        source: SteamSource::Key,
                        account,
                        games,
                        read_at: Some(Timestamp::now()),
                        problem,
                    })
                }
                Err(problem) => Err(problem),
            },
            Err(error) => {
                tracing::warn!(%error, "the Steam library could not be read");

                Err(SteamProblem::SteamUnreachable)
            }
        };
        let library = read.unwrap_or_else(|problem| {
            let mut kept = before.clone().unwrap_or_else(|| SteamLibrary {
                source: SteamSource::Key,
                account: SteamAccount::new(&settings.steam_id),
                games: Vec::new(),
                read_at: None,
                problem: None,
            });

            // ! A refused key or a private library owns nothing; a network
            // failure keeps the last games read.
            if matches!(
                problem,
                SteamProblem::KeyRefused | SteamProblem::LibraryPrivate
            ) {
                kept.games.clear();
            }

            kept.problem = Some(problem);

            kept
        });

        tell_problem(&library, before.as_ref().and_then(|key| key.problem));

        let mut held = locked(&self.steam.held);

        held.key_next = after(Timestamp::now(), next_read(library.problem));
        held.libraries.key = Some(library);
        held.settle();
        self.store_steam_libraries(&held.libraries);
        drop(held);

        self.changed.notify_waiters();
    }

    async fn read_from_site(&self, settings: &SteamSettings, session: &Session) {
        match steam_links::read(session).await {
            Ok(answer) => self.take_site_links(settings, session, &answer.links).await,
            Err(KitError::SignedOut | KitError::Revoked) => self.forget_site(),
            Err(error) => {
                tracing::warn!(%error, "the site could not tell its Steam accounts");

                let mut held = locked(&self.steam.held);

                held.site_problem = Some(SteamProblem::SiteUnreachable);
                held.site_next = after(Timestamp::now(), LIBRARY_RETRY);
                drop(held);

                self.changed.notify_waiters();
            }
        }
    }

    // ! The site's whole list: a Steam account it no longer tells leaves
    // every account's `steam_links`.
    async fn take_site_links(
        &self,
        settings: &SteamSettings,
        session: &Session,
        links: &[SteamLink],
    ) {
        let now = Timestamp::now();
        let mut libraries: Vec<SteamLibrary> = links
            .iter()
            .filter_map(|link| site_library(link, now))
            .collect();

        let before = locked(&self.steam.held).site_games();
        let problem = self.map_site(&mut libraries, &before, session).await;
        let (known, names) = self.keep_site_links(settings, libraries, now, problem);

        self.drop_steam_links(&known, &names).await;
        self.changed.notify_waiters();
    }

    // ! What the accounts' `steam_links` may still name, and the names of
    // the Steam accounts read before.
    fn keep_site_links(
        &self,
        settings: &SteamSettings,
        libraries: Vec<SteamLibrary>,
        now: Timestamp,
        problem: Option<SteamProblem>,
    ) -> (BTreeSet<String>, BTreeMap<String, String>) {
        let mut held = locked(&self.steam.held);
        let names = held.names();

        for library in &libraries {
            let told = held
                .libraries
                .site
                .iter()
                .find(|known| known.account.steam_id == library.account.steam_id)
                .and_then(|known| known.problem);

            tell_problem(library, told);
        }

        held.libraries.site = libraries;
        held.libraries.site_read_at = Some(now);
        held.site_problem = None;
        held.site_next = after(now, next_read(problem));
        held.settle();
        self.store_steam_libraries(&held.libraries);

        (held.known(settings), names)
    }

    // ! Every Steam account's games mapped at once, each app asked once; a
    // map that failed keeps the Twitch games read before.
    async fn map_site(
        &self,
        libraries: &mut [SteamLibrary],
        before: &[SteamOwnedGame],
        session: &Session,
    ) -> Option<SteamProblem> {
        let mut all: Vec<SteamOwnedGame> = libraries
            .iter()
            .flat_map(|library| library.games.iter().cloned())
            .collect();

        each_app_once(&mut all);

        let problem = match self.steam_client() {
            Ok(client) => map_games(&client, &mut all, before, Some(session)).await,
            Err(error) => {
                tracing::warn!(%error, "the Steam games could not be mapped");
                map_like(before, &mut all);

                Some(SteamProblem::MapUnreachable)
            }
        };

        for library in libraries.iter_mut() {
            map_like(&all, &mut library.games);

            if library.problem.is_none() && !library.games.is_empty() {
                library.problem = problem;
            }
        }

        problem
    }

    // ! One Steam account read again on the site, the others as they are.
    async fn take_site_link(&self, session: &Session, link: &SteamLink) {
        let Some(library) = site_library(link, Timestamp::now()) else {
            return;
        };
        let before = locked(&self.steam.held).site_games();
        let mut libraries = [library];

        self.map_site(&mut libraries, &before, session).await;

        let [library] = libraries;
        let mut held = locked(&self.steam.held);
        let site = &mut held.libraries.site;

        tell_problem(
            &library,
            site.iter()
                .find(|known| known.account.steam_id == library.account.steam_id)
                .and_then(|known| known.problem),
        );

        match site
            .iter_mut()
            .find(|known| known.account.steam_id == library.account.steam_id)
        {
            Some(known) => *known = library,
            None => site.push(library),
        }

        held.settle();
        self.store_steam_libraries(&held.libraries);
    }

    // ! The Steam accounts no longer read leave every account's
    // `steam_links`, each one told once in that account's journal.
    async fn drop_steam_links(&self, known: &BTreeSet<String>, names: &BTreeMap<String, String>) {
        let _guard = self.account_settings.lock().await;
        let records = match self.store.accounts() {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(%error, "the accounts' Steam links could not be checked");

                return;
            }
        };

        let mut chosen = match self.steam_links_chosen() {
            Ok(chosen) => chosen,
            Err(error) => {
                tracing::warn!(%error, "the accounts' Steam links could not be checked");

                return;
            }
        };
        let before = chosen.len();

        for record in records {
            let (kept, gone): (Vec<String>, Vec<String>) = record
                .settings
                .steam_links
                .iter()
                .cloned()
                .partition(|id| known.contains(id));

            if gone.is_empty() {
                continue;
            }

            // ! Its Steam accounts were chosen: left with none, it never takes another by itself.
            chosen.insert(record.id.clone());

            let settings = AccountSettings {
                steam_links: kept,
                ..record.settings
            };

            if let Err(error) = self.store.save_account_settings(&record.id, &settings) {
                tracing::warn!(account = %record.login, %error, "a Steam account no longer linked could not be let go");

                continue;
            }

            self.send_settings(&record.id, settings).await;

            for steam_id in gone {
                let name = names.get(&steam_id).unwrap_or(&steam_id).clone();
                let mut event = MinerEvent::new(
                    &record.id,
                    &record.login,
                    EventKind::SteamLinkGone,
                    format!("The Steam account {name} is no longer linked: its games left the owned Steam games row"),
                );

                event.context.steam_account = Some(name);
                record_account_event(&self.store, &self.events, event);
            }
        }

        if chosen.len() != before {
            self.keep_steam_links_chosen(&chosen);
        }
    }

    // ! An account with no Steam account chosen yet takes the only one the app reads, so its
    // « Owned Steam games » row works at once; with two or more, the user chooses. One that holds
    // a Steam account, or was left with none by a save or a Steam account let go, has chosen.
    async fn pick_lone_steam_link(&self, settings: &SteamSettings) {
        let _guard = self.account_settings.lock().await;
        // ! Read under the lock: a Steam account unlinked meanwhile is never the one taken.
        let (known, names) = {
            let held = locked(&self.steam.held);

            (held.known(settings), held.names())
        };
        let mut known = known.into_iter();
        let lone = match (known.next(), known.next()) {
            (Some(steam_id), None) => Some(steam_id),
            _ => None,
        };
        let (records, mut chosen) = match self
            .store
            .accounts()
            .and_then(|records| self.steam_links_chosen().map(|chosen| (records, chosen)))
        {
            Ok(read) => read,
            Err(error) => {
                tracing::warn!(%error, "the accounts' Steam links could not be checked");

                return;
            }
        };
        let before = chosen.clone();

        for record in records {
            if !record.settings.steam_links.is_empty() {
                chosen.insert(record.id);

                continue;
            }

            // ! An account farming only its pinned campaigns somewhere is never given a row's worth
            // of campaigns it did not pick.
            let pinned_only = record.settings.farm.rows.iter().any(|row| row.pinned_only);
            let Some(steam_id) = lone
                .as_ref()
                .filter(|_| !pinned_only && !chosen.contains(&record.id))
            else {
                continue;
            };
            let settings = AccountSettings {
                steam_links: vec![steam_id.clone()],
                ..record.settings
            };

            if let Err(error) = self.store.save_account_settings(&record.id, &settings) {
                tracing::warn!(account = %record.login, %error, "the only Steam account could not be chosen");

                continue;
            }

            chosen.insert(record.id.clone());
            self.send_settings(&record.id, settings).await;

            // ! Told in its journal: an account left without one on purpose sees why it farms more.
            let name = names.get(steam_id).unwrap_or(steam_id).clone();
            let mut event = MinerEvent::new(
                &record.id,
                &record.login,
                EventKind::SteamLinkTaken,
                format!("The Steam account {name}, the only one linked, was chosen: its games joined the owned Steam games row"),
            );

            event.context.steam_account = Some(name);
            record_account_event(&self.store, &self.events, event);
        }

        if chosen != before {
            self.keep_steam_links_chosen(&chosen);
            self.changed.notify_waiters();
        }
    }

    pub(super) fn steam_links_chosen(&self) -> Result<BTreeSet<String>> {
        let stored = self.store.get_setting(CHOSEN_KEY)?;

        Ok(stored
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default())
    }

    pub(super) fn keep_steam_links_chosen(&self, chosen: &BTreeSet<String>) {
        let saved = serde_json::to_string(chosen)
            .map_err(|error| Error::Storage(error.to_string()))
            .and_then(|text| self.store.set_setting(CHOSEN_KEY, &text));

        if let Err(error) = saved {
            tracing::warn!(%error, "the accounts that chose their Steam accounts could not be kept");
        }
    }

    fn store_steam_libraries(&self, libraries: &SteamLibraries) {
        let saved = serde_json::to_string(libraries)
            .map_err(|error| Error::Storage(error.to_string()))
            .and_then(|text| self.store.set_setting(LIBRARY_KEY, &text));

        if let Err(error) = saved {
            tracing::warn!(%error, "the Steam libraries could not be kept for the next start");
        }
    }

    fn publish_owned_games(&self) {
        let next = locked(&self.steam.held).owned.clone();

        self.steam.owned.send_if_modified(|owned| {
            if *owned == next {
                return false;
            }

            *owned = next;

            true
        });
    }

    fn steam_client(&self) -> Result<SteamClient> {
        let config = self.site_account.config();
        // ! Through the account proxy like every request to the site, never
        // direct while that proxy is unusable.
        let http = self
            .site_account
            .route()
            .client(reqwest::Client::builder().user_agent(&config.user_agent))
            .ok_or(Error::ProxyUnreadable)?
            .build()
            .map_err(|error| Error::Network(error.to_string()))?;
        let steam = url::Url::parse(STEAM_API_URL).expect("Steam's address is valid");

        Ok(SteamClient::new(
            http,
            steam,
            config.base_url.clone(),
            crate::drops_api::feed_headers(&config.install_id),
            self.requests.clone(),
        ))
    }

    // ! Answers once the site's list is read, its outcome in the snapshot.
    pub async fn read_steam_links(&self) -> Result<()> {
        let session = self.site_account.session();
        let session = site_session(session.as_ref()).ok_or(Error::AccountSignedOut)?;

        self.read_steam_links_from(session).await;

        Ok(())
    }

    async fn read_steam_links_from(&self, session: &Session) {
        let settings = self.settings.read().await.steam.clone();
        let reading = self.steam.reading.lock().await;

        self.read_from_site(&settings, session).await;
        drop(reading);
        self.pick_lone_steam_link(&settings).await;
        self.publish_owned_games();
        self.changed.notify_waiters();
    }

    // ! The key's library read with the key again; a site link read again by
    // the site too, or as the site last read it when it read it too recently.
    // Answers once the read is over, its outcome in the snapshot.
    pub async fn refresh_steam_link(&self, steam_id: &str) -> Result<()> {
        steam_link(steam_id)?;

        let settings = self.settings.read().await.steam.clone();
        let session = self.site_account.session();
        let reading = self.steam.reading.lock().await;

        if settings.own_key() && settings.steam_id == steam_id {
            self.read_with_key(&settings, session.as_ref()).await;
        } else {
            let session = site_session(session.as_ref()).ok_or(Error::AccountSignedOut)?;

            self.refresh_site_link(&settings, session, steam_id).await?;
        }

        drop(reading);
        self.pick_lone_steam_link(&settings).await;
        self.publish_owned_games();
        self.changed.notify_waiters();

        Ok(())
    }

    async fn refresh_site_link(
        &self,
        settings: &SteamSettings,
        session: &Session,
        steam_id: &str,
    ) -> Result<()> {
        match steam_links::refresh(session, steam_id).await {
            Ok(link) => self.take_site_link(session, &link).await,
            // ! Read again too recently, or no longer linked: the site's
            // list is the freshest, and lets a gone one go.
            Err(KitError::RateLimited { .. } | KitError::Status { status: 404 }) => {
                self.read_from_site(settings, session).await
            }
            Err(error) => return Err(crate::account::failure(error)),
        }

        Ok(())
    }

    pub async fn unlink_steam_link(&self, steam_id: &str) -> Result<()> {
        steam_link(steam_id)?;

        let session = self.site_account.session().ok_or(Error::AccountSignedOut)?;
        let settings = self.settings.read().await.steam.clone();
        let reading = self.steam.reading.lock().await;

        self.unlink_site_link(&settings, &session, steam_id).await?;
        drop(reading);
        self.pick_lone_steam_link(&settings).await;
        self.publish_owned_games();
        self.changed.notify_waiters();

        Ok(())
    }

    async fn unlink_site_link(
        &self,
        settings: &SteamSettings,
        session: &Session,
        steam_id: &str,
    ) -> Result<()> {
        steam_links::unlink(session, steam_id)
            .await
            .map_err(crate::account::failure)?;

        let (known, names) = self.forget_site_link(settings, steam_id);

        self.drop_steam_links(&known, &names).await;

        Ok(())
    }

    fn forget_site_link(
        &self,
        settings: &SteamSettings,
        steam_id: &str,
    ) -> (BTreeSet<String>, BTreeMap<String, String>) {
        let mut held = locked(&self.steam.held);
        let names = held.names();

        held.libraries
            .site
            .retain(|library| library.account.steam_id != steam_id);
        held.settle();
        self.store_steam_libraries(&held.libraries);

        (held.known(settings), names)
    }

    async fn edit_steam_settings(
        self: &Arc<Self>,
        edit: impl FnOnce(&mut SteamSettings),
    ) -> Result<()> {
        self.edit_global_settings(|current| {
            let mut settings = current.clone();

            edit(&mut settings.steam);

            Ok(settings)
        })
        .await
    }

    pub async fn set_steam_key(self: &Arc<Self>, api_key: String, steam_id: String) -> Result<()> {
        self.edit_steam_settings(|steam| {
            steam.api_key = api_key.trim().to_owned();
            steam.steam_id = steam_id.trim().to_owned();
        })
        .await
    }

    // ! The key or its Steam account changed: read with it at once.
    pub(super) fn read_steam_key_now(&self) {
        locked(&self.steam.held).key_next = None;
        self.steam.changed.notify_one();
    }

    pub(super) fn steam_view(&self) -> SteamView {
        let held = locked(&self.steam.held);

        SteamView {
            links: held
                .libraries
                .links()
                .into_iter()
                .map(|library| SteamLinkView {
                    steam_id: library.account.steam_id.clone(),
                    source: library.source,
                    persona_name: library.account.persona_name.clone(),
                    avatar_url: library.account.avatar_url.clone(),
                    owned: u32::try_from(library.games.len()).unwrap_or(u32::MAX),
                    twitch_games: held
                        .twitch
                        .get(&library.account.steam_id)
                        .cloned()
                        .unwrap_or_default(),
                    read_at: library.read_at,
                    problem: library.problem,
                })
                .collect(),
            problem: held.site_problem,
            refresh_minutes: u32::try_from(LIBRARY_REFRESH.as_secs() / 60).unwrap_or(u32::MAX),
            connect_url: steam_links::connect_url(self.site_account.config()).to_string(),
        }
    }

    pub fn steam_library(&self) -> SteamLibraryResponse {
        SteamLibraryResponse {
            links: locked(&self.steam.held)
                .libraries
                .links()
                .into_iter()
                .map(|library| SteamLinkGames {
                    steam_id: library.account.steam_id.clone(),
                    games: library.games.clone(),
                })
                .collect(),
        }
    }
}

// ! Without the site's sign-in or when the product API fails, the games keep
// the Twitch games read before and the new ones wait.
async fn map_games(
    client: &SteamClient,
    games: &mut [SteamOwnedGame],
    before: &[SteamOwnedGame],
    session: Option<&Session>,
) -> Option<SteamProblem> {
    match client.map(games, session).await {
        Ok(()) => None,
        Err(problem) => {
            map_like(before, games);

            Some(problem)
        }
    }
}

// ! Once, not at every read: a problem stays so until it changes.
fn tell_problem(library: &SteamLibrary, before: Option<SteamProblem>) {
    match library.problem {
        Some(problem) if Some(problem) != before => tracing::warn!(
            ?problem,
            source = ?library.source,
            owned = library.games.len(),
            "a Steam library could not be read in full"
        ),
        None if before.is_some() => tracing::info!(
            owned = library.games.len(),
            source = ?library.source,
            "Steam library read"
        ),
        _ => {}
    }
}
