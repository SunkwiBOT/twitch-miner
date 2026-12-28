pub mod account;
pub mod api;
pub mod badges;
pub mod catalog;
pub mod config;
pub mod daily_watch;
pub mod domain;
pub(crate) mod drops_api;
pub mod error;
pub mod events;
pub mod i18n;
pub mod links;
pub mod logins;
pub mod logs;
pub mod miner;
pub mod notifications;
pub mod requests;
pub mod reward_campaigns;
pub mod scheduler;
pub mod slugs;
pub mod spam;
pub mod steam;
pub mod steam_links;
pub mod store;
pub mod summary;
pub mod twitch;
pub mod updates;

pub use error::{Error, Result};
pub use miner::manager::{AuthenticatedToken, Manager};

pub const APP_NAME: &str = "Twitch Miner";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPOSITORY_URL: &str = env!("CARGO_PKG_REPOSITORY");

// ! The version `main` always declares: `.github/bump-version.py` writes the
// real one into the release tag only.
pub const UNRELEASED_VERSION: &str = "0.1.0";

const DEV_FOLDER_SUFFIX: &str = "-dev";

// ! The one rule for the default data folder: only a release build (release
// mode and the version of a release tag) opens the real one. A debug build or
// a build of `main` opens its own, so it never rewrites the installed app's
// data in a format that app cannot read. `DATA_DIR` still overrides both.
pub fn release_build() -> bool {
    !cfg!(debug_assertions) && VERSION != UNRELEASED_VERSION
}

pub fn data_folder_name(name: &str, release: bool) -> String {
    if release {
        name.to_owned()
    } else {
        format!("{name}{DEV_FOLDER_SUFFIX}")
    }
}

// ! What the app tells the services it calls besides Twitch (to Twitch it
// stays the TV client): its version, the kind of install and the system.
pub fn user_agent(install_kind: api::InstallKind) -> String {
    miner_kit::install::user_agent("TwitchMiner", VERSION, install_kind, REPOSITORY_URL)
}

pub fn app(install_kind: api::InstallKind) -> miner_kit::App {
    miner_kit::App {
        name: APP_NAME,
        version: VERSION,
        repository_url: REPOSITORY_URL,
        user_agent: user_agent(install_kind),
    }
}
