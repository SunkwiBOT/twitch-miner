// ! Who may call each route and command of the local API
// (`docs/LOCAL-API.md`), and its webhook dispatcher: a dashboard session
// (cookie, bearer password or trusted proxy header) always counts as
// `admin`, checked in `routes::auth`; a bearer `mkt_…` token is checked
// against exactly the permission its route (and, for `/api/command`, its
// command) needs, and never reaches the tokens or the webhooks.

use std::sync::Arc;

use miner_core::api::{ApiRoute, Command};
use miner_core::Manager;
use miner_kit::local_api::dispatcher::WebhookDispatcher;
use miner_kit::local_api::webhooks::{RetryPolicy, WebhookError};
use miner_kit::local_api::Permission;
use miner_kit::server::gate::Callers;

const USER_AGENT: &str = concat!("TwitchMiner-Webhooks/", env!("CARGO_PKG_VERSION"));

pub type Webhooks = WebhookDispatcher<Manager>;

pub fn webhook_dispatcher(manager: Arc<Manager>) -> Result<Arc<Webhooks>, WebhookError> {
    WebhookDispatcher::new(
        manager,
        USER_AGENT,
        RetryPolicy::default(),
        format!("This is a test delivery from {}.", miner_core::APP_NAME),
    )
}

// ! The server's start order: the webhook dispatcher listens before the
// vault opens and the miner starts, so the first events they send
// (`VERSION_UPDATED` among them) reach the webhooks.
pub async fn start_miner(
    manager: &Arc<Manager>,
    vault_passphrase: Option<&str>,
) -> Result<Arc<Webhooks>, WebhookError> {
    let webhooks = webhook_dispatcher(manager.clone())?;

    webhooks.start();

    if let Some(passphrase) = vault_passphrase {
        if let Err(error) = manager.unlock(passphrase).await {
            tracing::warn!(%error, "vault passphrase from the environment was refused");
        }
    }

    manager.start().await;

    Ok(webhooks)
}

pub fn route_callers(route: ApiRoute) -> Callers {
    match route {
        ApiRoute::Health
        | ApiRoute::Auth
        | ApiRoute::ChoosePassword
        | ApiRoute::Activity
        | ApiRoute::App
        | ApiRoute::Events => Callers::Holding(Permission::Admin),
        // ! The app's own: a stolen token, `admin` included, could otherwise
        // mint itself a successor, revoke the owner's, or send every event
        // to an address of its own.
        ApiRoute::ChangePassword
        | ApiRoute::LocalApiSwitch
        // ! The accounts' own sign-ins and proxies, in or out.
        | ApiRoute::AccountsFileExport
        | ApiRoute::AccountsFileOpen
        | ApiRoute::AccountsFileImport
        | ApiRoute::LocalApiTokens
        | ApiRoute::LocalApiTokenRevoke
        | ApiRoute::LocalApiWebhooks
        | ApiRoute::LocalApiWebhookUpdate
        | ApiRoute::LocalApiWebhookDelete
        | ApiRoute::LocalApiWebhookRegenerateSecret
        | ApiRoute::LocalApiWebhookTest
        | ApiRoute::LocalApiWebhookDeliveries
        // ! A whole log file, to the dashboard alone: the local API reads the logs as pages.
        | ApiRoute::LogFiles
        | ApiRoute::LogFile
        // ! It answers what every account did in the last hours, whatever the token was given.
        | ApiRoute::NotificationsSummaryPreview => Callers::App,
        ApiRoute::LocalApiTokenRevokeSelf => Callers::Anyone,
        ApiRoute::Snapshot
        | ApiRoute::Badges
        | ApiRoute::ChannelBadges
        | ApiRoute::LocalApiEvents => Callers::Holding(Permission::AccountsRead),
        // ! Every command needs at least this; `command_permission` then asks
        // for the command's own permission on top, once the body is read.
        ApiRoute::Command
        | ApiRoute::LoginFlow
        | ApiRoute::CheckPastedToken
        | ApiRoute::ImportTokens
        | ApiRoute::BadgesRefresh => Callers::Holding(Permission::AccountsWrite),
        ApiRoute::Catalog
        | ApiRoute::Channel
        | ApiRoute::ChannelsLookup
        | ApiRoute::Search
        | ApiRoute::ChannelBanners
        | ApiRoute::Follows
        | ApiRoute::SteamLibrary => Callers::Holding(Permission::DropsRead),
        ApiRoute::UpdatesCheck | ApiRoute::NotificationsPreview | ApiRoute::ViewState => {
            Callers::Holding(Permission::SettingsRead)
        }
        ApiRoute::AccountSignIn | ApiRoute::ViewStateUpdate => {
            Callers::Holding(Permission::SettingsWrite)
        }
        // ! They reach any address the caller gives, from the miner's own
        // network position: an admin's call, like saving one.
        ApiRoute::NotificationsTest | ApiRoute::NotificationsSummaryTest | ApiRoute::ProxyTest => Callers::Holding(Permission::Admin),
        ApiRoute::History
        | ApiRoute::HistoryExport
        | ApiRoute::HistoryPredictions
        | ApiRoute::Bets
        | ApiRoute::Logs
        | ApiRoute::Requests => Callers::Holding(Permission::LogsRead),
        ApiRoute::HistoryStats
        | ApiRoute::HistoryCurve
        | ApiRoute::PredictionsExport
        | ApiRoute::BetsExport
        | ApiRoute::SpamChannel
        | ApiRoute::SpamBalance => Callers::Holding(Permission::PointsRead),
        ApiRoute::SpamRedeem => Callers::Holding(Permission::PointsWrite),
        ApiRoute::SupportReward => Callers::Holding(Permission::PointsRead),
        ApiRoute::SupportRedeem => Callers::Holding(Permission::PointsRedeem),
    }
}

pub fn command_permission(command: &Command) -> Permission {
    match command {
        Command::CancelLogin {}
        | Command::CancelImportTokens {}
        | Command::DismissImportTokens {}
        | Command::SetAccountSettings { .. }
        | Command::ReorderAccounts { .. }
        | Command::RefreshAccount { .. }
        | Command::RefreshInventory { .. }
        | Command::SyncFollows { .. }
        | Command::DismissStarPrompt {}
        | Command::DismissWhatsNew {}
        | Command::PauseAccount { .. }
        | Command::PauseAllAccounts { .. }
        | Command::SetAccountMiningEnabled { .. }
        | Command::ChangeChannel { .. }
        | Command::RestartVirtualStrategy { .. }
        | Command::DismissNotice { .. }
        | Command::SetAccountNickname { .. }
        | Command::SetAccountAvatar { .. } => Permission::AccountsWrite,
        Command::RemoveAccount { .. } => Permission::AccountsDelete,
        Command::ClaimDrop { .. } => Permission::DropsWrite,
        Command::AddSpamChannel { .. }
        | Command::ForgetSpamChannel { .. }
        | Command::CancelBurst { .. }
        // ! It lets the account spend points by itself again.
        | Command::ResumeBetting { .. } => Permission::PointsWrite,
        Command::SetGlobalSettings { .. }
        | Command::CancelAccountSignIn {}
        | Command::SignOutAccount {}
        | Command::SetMinerName { .. }
        | Command::SetSteamKey { .. }
        | Command::UnlinkSteamLink { .. } => Permission::SettingsWrite,
        Command::ReadSteamLinks {} | Command::RefreshSteamLink { .. } => Permission::AccountsWrite,
        // ! The vault guards every account's credentials: never less than admin.
        Command::SetPassphrase { .. } | Command::Unlock { .. } | Command::Lock {} => {
            Permission::Admin
        }
    }
}
