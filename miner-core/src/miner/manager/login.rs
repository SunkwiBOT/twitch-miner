// ! Signing an account in, through the platform or a pasted token.

use super::*;

impl Manager {
    pub async fn login_status(&self) -> Option<LoginFlowView> {
        self.login.lock().await.as_ref().map(|f| f.view.clone())
    }

    pub async fn cancel_login(&self) {
        let flow = self.login.lock().await.take();

        if let Some(flow) = flow {
            flow.cancel.cancel();

            let mut done = flow.done;
            let _ = done.wait_for(|done| *done).await;
        }

        self.changed.notify_waiters();
    }

    pub async fn start_login(self: &Arc<Self>) -> Result<LoginFlowView> {
        self.vault()?;
        self.cancel_login().await;

        let code = auth::start_device_flow(&*self.http()?).await?;
        let view = LoginFlowView {
            flow_id: miner_kit::ids::random_hex(8),
            user_code: code.user_code.clone(),
            verification_uri: code.verification_uri.clone(),
            issued_at: code.issued_at,
            expires_at: code.expires_at,
            status: LoginFlowStatus::Pending,
            problem: None,
            account_id: None,
            refreshed: false,
        };
        let cancel = CancellationToken::new();
        let (done_tx, done_rx) = watch::channel(false);
        // ! Registered under the vault hold: a lock either finds this flow to
        // cancel, or comes first and the start is refused.
        let _vault_user = self.vault_user(None).await;

        self.vault()?;

        let raced = self.login.lock().await.replace(LoginFlow {
            view: view.clone(),
            cancel: cancel.clone(),
            done: done_rx,
        });

        if let Some(raced) = raced {
            raced.cancel.cancel();
        }

        let this = self.clone();
        let flow_id = view.flow_id.clone();

        tokio::spawn(async move {
            this.run_login(code, &flow_id, &cancel).await;

            let _ = done_tx.send(true);
        });

        self.changed.notify_waiters();

        Ok(view)
    }

    // ! Cancellable only while it waits for the user or for the vault: once
    // both are there, the account is saved and started in one go, never
    // dropped between the record, its credential and its task.
    pub(super) async fn run_login(
        self: &Arc<Self>,
        code: DeviceCode,
        flow_id: &str,
        cancel: &CancellationToken,
    ) {
        let polled = tokio::select! {
            () = cancel.cancelled() => return,
            polled = self.poll_login(code) => polled,
        };
        let outcome = match polled {
            Ok((http, validation, tokens)) => {
                self.finish_login(
                    &http,
                    validation,
                    tokens,
                    LoginOutcome {
                        source: AccountSource::DeviceCode,
                        new_account: AccountSettings {
                            enabled: false,
                            ..AccountSettings::default()
                        },
                        identity: AccountIdentity::new_tv(),
                        existing_patch: None,
                    },
                    cancel,
                )
                .await
            }
            Err(error) => Err(error),
        };
        let outcome = match outcome {
            Ok(Some(signed_in)) => Ok(signed_in),
            Ok(None) => return,
            Err(error) => Err(error),
        };

        {
            let mut login = self.login.lock().await;

            if let Some(flow) = login.as_mut().filter(|f| f.view.flow_id == flow_id) {
                match outcome {
                    Ok(signed_in) => {
                        flow.view.status = LoginFlowStatus::Completed;
                        flow.view.account_id = Some(signed_in.account_id);
                        flow.view.refreshed = signed_in.refreshed;
                    }
                    Err(Error::DeviceCodeExpired) => flow.view.status = LoginFlowStatus::Expired,
                    Err(error) => {
                        flow.view.status = LoginFlowStatus::Failed;
                        tracing::warn!("sign-in failed: {error}");
                        flow.view.problem = Some(error.code());
                    }
                }
            }
        }

        self.changed.notify_waiters();
    }

    pub(super) async fn poll_login(
        self: &Arc<Self>,
        code: DeviceCode,
    ) -> Result<(Arc<TwitchHttp>, auth::Validation, auth::TokenSet)> {
        let interval = Duration::from_secs(code.interval_seconds.max(2));

        loop {
            tokio::time::sleep(interval).await;

            let http = self.http()?;

            let poll = match auth::poll_device_flow(&http, &code).await {
                Err(error) if auth::missed_poll(&error) => {
                    tracing::debug!(%error, "sign-in poll failed; trying again");

                    continue;
                }
                poll => poll?,
            };

            match poll {
                Poll::Pending => continue,
                Poll::Token(tokens) => {
                    let validation = auth::validate(
                        &http,
                        None,
                        &AccountIdentity::default(),
                        &tokens.access_token,
                    )
                    .await?
                    .ok_or(Error::Unauthorized)?;

                    return Ok((http, validation, tokens));
                }
            }
        }
    }

    // ! Read-only: a line the user is still editing is checked without
    // touching any account or credential.
    pub async fn check_pasted_token(self: &Arc<Self>, token: &str) -> Result<TokenCheck> {
        let _single_flight = single_flight(&self.check_token_busy)?;

        within_token_line_max(token)?;

        let token = auth::parse_pasted_token(token)?;
        let http = self.http()?;
        let validation = auth::validate_pasted_token(&http, &token).await?;
        let identity = AccountIdentity::for_client(&validation.client_id);
        let (display_name, avatar_url) = self.describe_token(&http, &validation, &identity).await;
        let already_added = self.store.account(&validation.user_id)?.is_some();
        let persona = identity.persona();
        let scopes_ok = auth::has_required_scopes(&validation.scopes);

        Ok(TokenCheck {
            login: validation.login,
            display_name,
            avatar_url,
            already_added,
            persona,
            scopes_ok,
        })
    }

    // ! A public, unauthenticated lookup: the login is enough to show a name
    // and an avatar, without an authenticated request logged under an
    // account id that may not exist yet, and without needing a proxy
    // decision before one has been made (the check step, before settings).
    pub(super) async fn describe_token(
        &self,
        http: &Arc<TwitchHttp>,
        validation: &auth::Validation,
        identity: &AccountIdentity,
    ) -> (String, Option<String>) {
        match crate::twitch::channels::lookup_public(http, identity, &validation.login).await {
            Ok(Some(channel)) => (channel.display_name, channel.avatar_url),
            _ => (validation.login.clone(), None),
        }
    }

    // ! Shared by the device-code flow and a pasted token: both end in the
    // same account record, credential and "signed in" event. `source`
    // always applies (see the field's own comment); `new_account` only
    // matters when no account exists yet, `existing_patch` only when one
    // does and asks to apply a patch over it. `None` when `cancel` fires
    // while it waits for the vault (a lock or a key switch): nothing was
    // written then.
    pub(super) async fn finish_login(
        self: &Arc<Self>,
        http: &Arc<TwitchHttp>,
        validation: auth::Validation,
        tokens: auth::TokenSet,
        outcome: LoginOutcome<'_>,
        cancel: &CancellationToken,
    ) -> Result<Option<SignedIn>> {
        let named = self
            .describe_token(http, &validation, &outcome.identity)
            .await;
        let Some(vault_user) = self.vault_user(Some(cancel)).await else {
            return Ok(None);
        };
        let (signed_in, record) = self
            .save_login(&vault_user, validation, named, tokens, outcome)
            .await?;

        drop(vault_user);
        self.tell_signed_in(&signed_in, record);

        Ok(Some(signed_in))
    }

    pub(super) fn tell_signed_in(&self, signed_in: &SignedIn, record: AccountRecord) {
        let (kind, message) = if signed_in.refreshed {
            (EventKind::LoginRefreshed, "sign-in refreshed")
        } else {
            (EventKind::LoginCompleted, "signed in")
        };
        let event = MinerEvent::new(
            &record.id,
            &record.login,
            kind,
            format!("{} {message}", record.login),
        )
        .context(EventContext {
            account_name: Some(record.display_name),
            account_avatar: record.avatar_url,
            ..EventContext::default()
        });

        record_event(&self.store, &self.events, event);
    }

    // ! Under the caller's own hold of the vault, and never cancelled: `tokens` may be a pair Twitch
    // just gave in place of the only other one.
    pub(super) async fn save_login(
        self: &Arc<Self>,
        _vault_user: &tokio::sync::RwLockReadGuard<'_, ()>,
        validation: auth::Validation,
        (display_name, avatar_url): (String, Option<String>),
        tokens: auth::TokenSet,
        outcome: LoginOutcome<'_>,
    ) -> Result<(SignedIn, AccountRecord)> {
        // ! The current key, not one copied when the flow began.
        let vault = self.vault()?;
        let id = validation.user_id.clone();
        let restart = self.restart_lock(&id);
        let _one_at_a_time = restart.lock().await;

        // ! A re-login replaces the running task, stopped first: a
        // session it renews now would overwrite the new credential.
        let running = self.accounts.lock().await.remove(&id);

        if let Some(handle) = running {
            self.keep_stats(&handle);
            stop_task(handle).await;
        }

        let saved = {
            // ! Read after the old task stopped: a pause or a save made
            // meanwhile is kept.
            let _settings = self.account_settings.lock().await;

            self.signed_in_record(
                &validation,
                display_name,
                avatar_url,
                tokens,
                outcome,
                &vault,
            )
            .and_then(|(record, credential, refreshed)| {
                self.store.save_signed_in(&record, &credential, &vault)?;

                Ok((record, refreshed))
            })
        };
        // ! On a failed write nothing changed: the account that was running
        // runs again as it was.
        let started = self.spawn_account(&id, &vault).await;
        let (record, refreshed) = saved?;

        started?;

        Ok((
            SignedIn {
                account_id: id,
                refreshed,
            },
            record,
        ))
    }

    fn signed_in_record(
        &self,
        validation: &auth::Validation,
        display_name: String,
        avatar_url: Option<String>,
        tokens: auth::TokenSet,
        outcome: LoginOutcome<'_>,
        vault: &Vault,
    ) -> Result<(AccountRecord, Credential, bool)> {
        let existing = self.store.account(&validation.user_id)?;
        let position = self.store.accounts()?.len() as i64;
        // ! A token is bound to the client that issued it: the client id
        // always follows the fresh token this login just produced. The
        // user agent only changes if the persona changed too (a
        // same-persona re-login/re-import keeps the device it already
        // picked instead of looking like a new one every time); the device
        // id is kept the same way. Both live inside the *old* credential.
        let existing_credential = match &existing {
            Some(existing) => self.store.load_credential(&existing.id, vault)?,
            None => None,
        };
        let device_id = existing_credential
            .as_ref()
            .map(|credential| credential.device_id.clone())
            .filter(|device_id| *device_id != self.device_id)
            .unwrap_or_else(miner_kit::ids::random_device_id);
        let identity = match existing_credential.map(|credential| credential.identity) {
            Some(existing_identity)
                if existing_identity.persona() == outcome.identity.persona() =>
            {
                AccountIdentity {
                    client_id: outcome.identity.client_id.clone(),
                    user_agent: existing_identity.user_agent.clone(),
                }
            }
            _ => outcome.identity,
        };
        let record = AccountRecord {
            id: validation.user_id.clone(),
            login: validation.login.clone(),
            display_name,
            avatar_url,
            nickname: existing.as_ref().and_then(|e| e.nickname.clone()),
            avatar_seed: existing.as_ref().and_then(|e| e.avatar_seed.clone()),
            settings: match existing.as_ref() {
                Some(existing) => match outcome.existing_patch {
                    Some(patch) => patch.clone().apply(existing.settings.clone()),
                    None => existing.settings.clone(),
                },
                None => outcome.new_account,
            },
            position: existing.as_ref().map(|e| e.position).unwrap_or(position),
            created_at: existing
                .as_ref()
                .map(|e| e.created_at)
                .unwrap_or_else(Timestamp::now),
            // ! Always the method that just produced this credential: an
            // account re-authenticated through a different flow must not
            // keep the old source, or `remove_account` would decide whether
            // to auto-revoke based on how it was first added instead of
            // how its current session was actually obtained.
            source: outcome.source,
        };
        let credential = Credential {
            tokens,
            device_id,
            identity,
        };

        Ok((record, credential, existing.is_some()))
    }
}
