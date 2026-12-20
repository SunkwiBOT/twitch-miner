use super::*;
use crate::twitch::channels::Profile;

impl<T: TwitchApi> AccountMiner<T> {
    // ! Twitch tells nobody when a user renames themselves or changes their picture: the account
    // reads its own profile at start, at each « Refresh the account now », once a day, a failed
    // read included, and as soon as the session check sees a new login.
    pub(super) async fn refresh_profile(&mut self, now: tokio::time::Instant) {
        if self
            .profile_at
            .is_some_and(|at| now.duration_since(at) < PROFILE_INTERVAL)
        {
            return;
        }

        self.profile_at = Some(now);

        match self.client.profile().await {
            Ok(profile) => self.apply_profile(profile).await,
            Err(Error::Unauthorized) => self.session_refused().await,
            Err(error) if twitch::transient(&error) => {
                tracing::debug!(account = %self.login, %error, "the account's profile was not read")
            }
            Err(error) => {
                tracing::warn!(account = %self.login, %error, "the account's profile was not read")
            }
        }
    }

    async fn apply_profile(&mut self, profile: Profile) {
        if profile.login == self.login
            && profile.display_name == self.display_name
            && profile.avatar_url == self.avatar_url
        {
            return;
        }

        if !self.save_profile(
            &profile.login,
            &profile.display_name,
            profile.avatar_url.as_deref(),
        ) {
            return;
        }

        tracing::info!(account = %self.login, login = %profile.login, "the account's Twitch profile changed");

        self.use_login(profile.login).await;
        self.display_name = profile.display_name;
        self.avatar_url = profile.avatar_url;
    }

    // ! The session check names the token's login: a rename is followed at once, even while the
    // profile itself cannot be read, and the names and picture are read again in the same pass.
    pub(super) async fn follow_login(&mut self, login: &str) {
        if login == self.login {
            return;
        }

        self.profile_at = None;

        let display_name = self.display_name.clone();
        let avatar_url = self.avatar_url.clone();

        if !self.save_profile(login, &display_name, avatar_url.as_deref()) {
            return;
        }

        tracing::info!(account = %self.login, login, "the account was renamed on Twitch");

        self.use_login(login.to_owned()).await;
    }

    fn save_profile(&self, login: &str, display_name: &str, avatar_url: Option<&str>) -> bool {
        match self
            .context
            .store
            .save_account_profile(&self.id, login, display_name, avatar_url)
        {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(account = %self.login, %error, "the account's new Twitch profile was not saved");

                false
            }
        }
    }

    // ! Chat and PubSub signed in under the old login: they open again under the new one.
    async fn use_login(&mut self, login: String) {
        if login == self.login {
            return;
        }

        self.client.set_login(&login);
        self.close_sockets().await;
        self.context.logs.rename_account(&self.login, &login);
        self.login = login;
    }
}
