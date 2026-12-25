use super::*;

impl Manager {
    // ! Answers the code to show right away; the wait for the user's approval
    // runs on its own, its outcome read from the snapshot's `site_account`.
    pub async fn start_account_sign_in(&self) -> Result<AccountSignIn> {
        self.site_account
            .start_sign_in()
            .await
            .map_err(crate::account::failure)
    }

    pub async fn lookup_channel(&self, login: &str) -> Result<Channel> {
        let login = crate::logins::normalize_login(login)
            .ok_or_else(|| Error::UnknownChannel(login.to_owned()))?;

        crate::twitch::channels::lookup_public(&*self.http()?, &AccountIdentity::default(), &login)
            .await?
            .ok_or(Error::UnknownChannel(login))
    }

    pub async fn channel_banners(
        &self,
        logins: &[String],
    ) -> Result<crate::api::ChannelBannersResponse> {
        let mut seen: HashSet<String> = HashSet::new();
        let wanted: Vec<String> = logins
            .iter()
            .filter_map(|login| crate::logins::normalize_login(login))
            .filter(|login| seen.insert(login.clone()))
            .collect();

        within_lookup_max(wanted.len())?;

        let missing = self.banners.missing(&wanted);

        if !missing.is_empty() {
            self.banners
                .keep(crate::twitch::channels::banners(&*self.http()?, &missing).await?);
        }

        Ok(crate::api::ChannelBannersResponse {
            banners: self.banners.found(wanted),
        })
    }

    pub async fn search(&self, query: &str) -> Result<crate::api::SearchResponse> {
        let query = query.trim();

        if query.chars().count() < SEARCH_MIN_CHARS {
            return Ok(crate::api::SearchResponse::default());
        }

        let fragment: String = query.chars().take(SEARCH_MAX_CHARS).collect();
        let http = self.http()?;
        let exact =
            crate::logins::normalize_login(query).filter(|login| login.len() >= LOGIN_MIN_CHARS);
        let (suggested, read) = tokio::join!(
            crate::twitch::search::suggestions(&http, &fragment),
            async {
                match &exact {
                    // ! Only an extra: a failed read leaves the suggestions as they are.
                    Some(login) => crate::twitch::channels::lookup_public(
                        &http,
                        &AccountIdentity::default(),
                        login,
                    )
                    .await
                    .ok()
                    .flatten(),
                    None => None,
                }
            },
        );
        let (categories, channels) = suggested?;

        self.box_arts.remember(
            categories
                .iter()
                .map(|category| (category.id.as_str(), category.box_art_url.as_deref())),
        );

        Ok(crate::api::SearchResponse {
            categories,
            channels: crate::twitch::search::exact_first(channels, read),
        })
    }

    pub async fn lookup_channels(&self, entries: &[String]) -> Result<ChannelsLookupResponse> {
        let mut wanted: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut missing: Vec<String> = Vec::new();

        for entry in entries {
            match crate::logins::normalize_login(entry) {
                Some(login) => {
                    if seen.insert(login.clone()) {
                        wanted.push(login);
                    }
                }
                None => {
                    let entry = entry.trim();

                    if !entry.is_empty() && seen.insert(entry.to_owned()) {
                        missing.push(entry.to_owned());
                    }
                }
            }
        }

        within_lookup_max(wanted.len())?;

        let mut read = crate::twitch::channels::lookup_public_many(&*self.http()?, &wanted).await?;
        self.box_arts.fill(&mut read.channels);
        let known: HashSet<&str> = read
            .channels
            .iter()
            .map(|c| c.login.as_str())
            .chain(read.unchecked.iter().map(String::as_str))
            .collect();

        missing.extend(
            wanted
                .iter()
                .filter(|login| !known.contains(login.as_str()))
                .cloned(),
        );

        Ok(ChannelsLookupResponse {
            channels: read.channels,
            missing,
            unchecked: read.unchecked,
        })
    }

    pub async fn channel_badges(
        &self,
        account_id: &str,
        login: &str,
    ) -> Result<crate::api::ChannelBadgesResponse> {
        let login = crate::logins::normalize_login(login)
            .ok_or_else(|| Error::UnknownChannel(login.to_owned()))?;
        let access = self.account_access(account_id).await?;
        let viewer = access.snapshot.borrow().login.clone();

        access.client.one_channel_badges(&login, &viewer).await
    }

    pub async fn followed_channels(&self, account_id: &str) -> Result<Vec<Channel>> {
        let access = self.account_access(account_id).await?;

        access.client.followed_channels(FOLLOWS_MAX).await
    }

    pub async fn test_notification_target(
        &self,
        request: NotificationTestRequest,
    ) -> Result<NotificationTest> {
        self.notifier.validate_adhoc(&request)?;
        check_notification_test_rate_limit(&self.notification_test_at, request.target())?;

        Ok(self.notifier.test_adhoc(request).await)
    }

    // ! No network and nothing saved: the page asks again as the user types,
    // in the language the notifications would go out in (`AUTO`: the
    // miner's own system language, as when they are sent). Each account's
    // own latest event of a kind is told again where the Journal keeps one.
    pub fn preview_notifications(
        &self,
        request: &NotificationPreviewRequest,
    ) -> Vec<NotificationPreviewEntry> {
        self.notifier.preview(
            request,
            crate::i18n::resolve(&request.language),
            &self.recent_events(request),
        )
    }

    fn recent_events(&self, request: &NotificationPreviewRequest) -> crate::notifications::Recent {
        let kinds = crate::notifications::preview_kinds();
        let mut recent = crate::notifications::Recent::new();

        for id in request
            .samples()
            .filter_map(|sample| sample.account_id.as_ref())
        {
            if recent.contains_key(id) {
                continue;
            }

            let ids = std::slice::from_ref(id);
            let latest = kinds
                .iter()
                .filter_map(|kind| {
                    let filter = HistoryFilter {
                        account_ids: Some(ids),
                        kinds: Some(std::slice::from_ref(kind)),
                        ..HistoryFilter::default()
                    };

                    self.store
                        .history(&filter, None, 1)
                        .inspect_err(|error| tracing::warn!("preview: Journal unread: {error}"))
                        .ok()?
                        .0
                        .pop()
                        .map(|event| (*kind, event))
                })
                .collect();

            recent.insert(id.clone(), latest);
        }

        recent
    }

    pub fn cancel_burst(&self, burst_id: &str) {
        self.spam.cancel_burst(burst_id);
    }

    pub fn add_spam_channel(&self, account_id: &str, login: &str) -> Result<()> {
        self.spam.add_channel(account_id, login)
    }

    pub fn forget_spam_channel(&self, account_id: &str, login: &str) -> Result<()> {
        self.spam.forget_channel(account_id, login)
    }

    pub async fn spam_channel(&self, account_id: &str, login: &str) -> Result<SpamChannelView> {
        self.spam
            .channel(account_id, login, self.account_access(account_id))
            .await
    }

    pub async fn spam_balance(&self, account_id: &str, login: &str) -> Result<SpamBalance> {
        self.spam
            .balance(account_id, login, self.account_access(account_id))
            .await
    }

    pub async fn redeem(&self, request: RedeemRequest) -> Result<String> {
        let account_id = request.account_id.clone();
        let delay = Duration::from_millis(self.settings.read().await.spam_points.delay_ms.into());

        self.spam
            .redeem(request, delay, self.account_access(&account_id))
            .await
    }

    // ! A paused account does not renew its token: it checks its session first, as the only spender of the refresh token.
    pub(super) async fn account_access(&self, account_id: &str) -> Result<SpamAccess> {
        let access = self
            .accounts
            .lock()
            .await
            .get(account_id)
            .map(|handle| SpamAccess {
                client: handle.client.clone(),
                commands: handle.commands.clone(),
                snapshot: handle.snapshot.clone(),
            });

        let access = match access {
            Some(access) => access,
            None if !self.vault_status().await.unlocked => return Err(Error::VaultLocked),
            None => {
                return Err(self
                    .start_failures()
                    .get(account_id)
                    .cloned()
                    .unwrap_or_else(|| Error::UnknownAccount(account_id.to_owned())))
            }
        };
        let (reply, answer) = oneshot::channel();
        let gone = || Error::UnknownAccount(account_id.to_owned());

        access
            .commands
            .send(AccountCommand::Session(reply))
            .await
            .map_err(|_| gone())?;
        answer.await.map_err(|_| gone())??;

        Ok(access)
    }

    pub async fn test_proxy(
        &self,
        url: &str,
        target: ProxyTestTarget,
    ) -> Result<ProxyTestResponse> {
        check_test_rate_limit(&self.proxy_test_at)?;

        let latency = match target {
            ProxyTestTarget::Twitch => {
                crate::twitch::test_proxy(url, self.requests.clone()).await?
            }
            ProxyTestTarget::Account => {
                crate::drops_api::test_proxy(
                    url,
                    &self.site_account.config().base_url,
                    self.requests.clone(),
                )
                .await?
            }
        };

        Ok(ProxyTestResponse {
            latency_ms: u64::try_from(latency.as_millis()).unwrap_or(u64::MAX),
        })
    }
}
