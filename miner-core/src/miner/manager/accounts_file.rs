// ! Accounts moved with their sign-in, through a file (`miner_kit::accounts_file`).

use super::*;
use crate::api::{ExportAccountsRequest, ImportAccountsRequest};
use miner_kit::accounts_file::{self, Opening, SignIn, WriteError};
use serde::{Deserialize, Serialize};

// ! One kind of file, with the sign-ins or without.
pub(crate) const ACCOUNTS_FILE_KIND: &str = "twitch-miner/account-settings";

// ! Only what signs the account in: the device and the user agent stay this installation's own, as
// for a pasted token.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct MovedToken {
    #[serde(flatten)]
    tokens: auth::TokenSet,
    client_id: String,
}

pub(super) struct MovedAccount {
    sign_in: SignIn<MovedToken>,
    settings: AccountSettings,
}

struct LiveSignIn {
    validation: auth::Validation,
    tokens: auth::TokenSet,
    // ! What it is called, and its picture.
    named: (String, Option<String>),
}

impl Manager {
    // ! The app password again, before what an unlocked window alone must not do. Without one, who
    // sits at this computer may do anything already.
    pub async fn confirm_passphrase(&self, given: Option<&str>) -> Result<()> {
        if self.store.vault_mode()? == VaultMode::Passphrase {
            self.open_with_passphrase(given.unwrap_or_default()).await?;
        }

        Ok(())
    }

    // ! The caller has confirmed the password of whoever asks (`confirm_passphrase`,
    // `gate::confirm_password`).
    pub async fn export_accounts(&self, request: ExportAccountsRequest) -> Result<String> {
        let password = request
            .password
            .map(Zeroizing::new)
            .filter(|password| !password.is_empty());

        if password.as_ref().is_some_and(|password| {
            password.trim().chars().count() < accounts_file::PASSWORD_MIN_CHARS
        }) {
            return Err(Error::InvalidRequest("file password too short".to_owned()));
        }

        let mut sign_ins = Vec::with_capacity(request.account_ids.len());

        {
            let _vault_user = self.vault_user(None).await;
            let vault = self.vault()?;

            for id in &request.account_ids {
                sign_ins.push(self.moved_sign_in(id, &vault)?);
            }
        }

        let count = sign_ins.len();
        let protected = password.is_some();
        let accounts = request.accounts;
        let _one_at_a_time = self.deriving.lock().await;
        let content = blocking(move || {
            accounts_file::write(
                ACCOUNTS_FILE_KIND,
                &accounts,
                &sign_ins,
                password.as_ref().map(|password| password.as_str()),
            )
            .map_err(|error| match error {
                WriteError::TooLarge => Error::InvalidRequest(error.to_string()),
                WriteError::Json(_) | WriteError::Seal(_) => Error::Storage(error.to_string()),
            })
        })
        .await?;

        tracing::info!(
            accounts = count,
            protected,
            "accounts exported with their sign-in"
        );

        Ok(content)
    }

    // ! A proxy that cannot be read is never left out in silence: the account would reach Twitch
    // from the other computer's own address.
    fn moved_sign_in(&self, id: &str, vault: &Vault) -> Result<SignIn<MovedToken>> {
        let unknown = || Error::UnknownAccount(id.to_owned());
        let (record, proxy_unreadable) = self.store.account_with_status(id)?.ok_or_else(unknown)?;

        if proxy_unreadable {
            return Err(Error::ProxyUnreadable);
        }

        let credential = self.store.load_credential(id, vault)?.ok_or_else(unknown)?;

        Ok(SignIn {
            id: record.id,
            login: record.login,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            nickname: record.nickname,
            avatar_seed: record.avatar_seed,
            proxy: record.settings.proxy,
            token: MovedToken {
                tokens: credential.tokens,
                client_id: credential.identity.client_id,
            },
        })
    }

    pub async fn open_accounts_file(
        &self,
        content: String,
        password: Option<String>,
    ) -> Result<Opening<AccountSettings>> {
        let contents = match self.read_accounts_file(content, password).await? {
            Ok(contents) => contents,
            Err(problem) => return Ok(Opening::Refused { problem }),
        };

        Ok(Opening::Opened {
            sign_ins: contents.sign_ins.iter().map(Into::into).collect(),
            accounts: contents.accounts,
            new_account: AccountSettings::default(),
        })
    }

    async fn read_accounts_file(
        &self,
        content: String,
        password: Option<String>,
    ) -> Result<std::result::Result<accounts_file::Contents<MovedToken>, accounts_file::Problem>>
    {
        let password = password.map(Zeroizing::new);
        let _one_at_a_time = self.deriving.lock().await;

        blocking(move || {
            Ok(accounts_file::read(
                ACCOUNTS_FILE_KIND,
                &content,
                password.as_ref().map(|password| password.as_str()),
            ))
        })
        .await
    }

    pub async fn import_accounts(
        self: &Arc<Self>,
        request: ImportAccountsRequest,
    ) -> Result<ImportTokensFlowView> {
        for chosen in &request.accounts {
            if let Some(settings) = &chosen.settings {
                settings.0.validate()?;
            }
        }

        let contents = self
            .read_accounts_file(request.content, request.password)
            .await?
            .map_err(|problem| Error::InvalidRequest(problem.to_string()))?;
        let mut found: HashMap<String, SignIn<MovedToken>> = contents
            .sign_ins
            .into_iter()
            .map(|sign_in| (sign_in.id.clone(), sign_in))
            .collect();
        let accounts = request
            .accounts
            .into_iter()
            .map(|chosen| {
                Ok(MovedAccount {
                    sign_in: found
                        .remove(&chosen.id)
                        .ok_or_else(|| Error::UnknownAccount(chosen.id.clone()))?,
                    settings: chosen
                        .settings
                        .map(|settings| settings.0)
                        .unwrap_or_default(),
                })
            })
            .collect::<Result<Vec<_>>>()?;

        self.cancel_import_tokens().await;
        self.start_import(ImportLines::Moved(accounts)).await
    }

    // ! Checked like a pasted token, through the proxy the account will use. An account already here
    // keeps its settings and its proxy, and its sign-in too when the file's has ended; a new one is
    // then added all the same, waiting for a sign-in.
    pub(super) async fn import_moved(
        self: &Arc<Self>,
        MovedAccount { sign_in, settings }: MovedAccount,
        cancel: &CancellationToken,
    ) -> std::result::Result<ImportTokenOutcome, ImportLineError> {
        let here = self.store.account_with_status(&sign_in.id)?;
        let proxy = match &here {
            Some((_, true)) => return Err(Error::ProxyUnreadable.into()),
            Some((record, false)) => record.settings.proxy.clone(),
            None => crate::twitch::trim_and_validate_proxy(&sign_in.proxy)?,
        };
        let http = Arc::new(proxied_http(
            &self.device_id,
            self.effective_proxy(&proxy).await?.as_deref(),
            &self.requests,
        )?);
        // ! Held from before a sign-in is renewed until it is saved: Twitch may retire the file's pair as
        // it gives the new one, and nothing may then keep it from being written.
        let vault_user = self
            .vault_user(Some(cancel))
            .await
            .ok_or(ImportLineError::Cancelled)?;
        let live = self.live_sign_in(&http, &sign_in, cancel).await?;
        let ended = live.is_none();

        if ended && here.is_some() {
            return Err(Error::InvalidToken.into());
        }

        let LiveSignIn {
            validation,
            tokens,
            named,
        } = match live {
            Some(live) => live,
            None => as_written(&sign_in)?,
        };
        let outcome = LoginOutcome {
            source: AccountSource::ImportedToken,
            new_account: AccountSettings {
                enabled: false,
                proxy: proxy.clone(),
                ..AccountSettings::default()
            },
            identity: AccountIdentity::for_client(&validation.client_id),
            existing_patch: None,
        };
        let (signed_in, record) = self
            .save_login(&vault_user, validation, named, tokens, outcome)
            .await?;

        drop(vault_user);

        if !ended {
            self.tell_signed_in(&signed_in, record);
        }

        if signed_in.refreshed {
            return Ok(signed_in.into());
        }

        let account_id = signed_in.account_id.clone();

        self.set_account_nickname(&account_id, sign_in.nickname.as_deref())?;
        self.set_account_avatar(&account_id, sign_in.avatar_seed.as_deref())?;
        // ! Paused until the user starts it: the computer it comes from may still farm with it. On
        // when its sign-in ended, or it would read as paused and never ask for one.
        self.set_account_settings(
            &account_id,
            AccountSettings {
                enabled: ended,
                proxy,
                ..settings
            },
        )
        .await?;

        Ok(if ended {
            ImportTokenOutcome::SignInAgain { account_id }
        } else {
            signed_in.into()
        })
    }

    // ! `None`: Twitch says this sign-in has ended. One it renews is taken as the file names it: the
    // account's own first check then compares it with Twitch's.
    async fn live_sign_in(
        &self,
        http: &Arc<TwitchHttp>,
        sign_in: &SignIn<MovedToken>,
        cancel: &CancellationToken,
    ) -> std::result::Result<Option<LiveSignIn>, ImportLineError> {
        let MovedToken { tokens, client_id } = &sign_in.token;

        within_token_line_max(&tokens.access_token)?;

        let access_token = auth::parse_pasted_token(&tokens.access_token)?;
        let identity = AccountIdentity::for_client(client_id);
        let checked = async {
            let validation = auth::validate(http, None, &identity, &access_token).await?;
            let mut live = match validation {
                Some(validation) if validation.user_id != sign_in.id => {
                    return Err(Error::InvalidToken)
                }
                Some(validation) => LiveSignIn {
                    validation,
                    tokens: auth::TokenSet {
                        access_token,
                        refresh_token: tokens.refresh_token.clone(),
                    },
                    named: Default::default(),
                },
                None => return as_written(sign_in).map(|written| (written, false)),
            };

            live.named = self.describe_token(http, &live.validation, &identity).await;

            Ok((live, true))
        };
        let (live, valid) = tokio::select! {
            () = cancel.cancelled() => return Err(ImportLineError::Cancelled),
            checked = checked => checked?,
        };

        if valid {
            return Ok(Some(live));
        }

        let Some(refresh_token) = &tokens.refresh_token else {
            return Ok(None);
        };

        match auth::refresh(http, None, &identity, refresh_token).await {
            Ok(mut tokens) => {
                tokens
                    .refresh_token
                    .get_or_insert_with(|| refresh_token.clone());

                Ok(Some(LiveSignIn { tokens, ..live }))
            }
            Err(Error::Unauthorized) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

// ! What only the file says: refused when it could name no Twitch account.
fn as_written(sign_in: &SignIn<MovedToken>) -> Result<LiveSignIn> {
    let login = crate::logins::normalize_login(&sign_in.login)
        .filter(|_| sign_in.id.bytes().all(|byte| byte.is_ascii_digit()))
        .ok_or(Error::InvalidToken)?;

    Ok(LiveSignIn {
        // ! The rest of what the file says of it is unchecked: the account's own first read gives it.
        named: (login.clone(), None),
        validation: auth::Validation {
            user_id: sign_in.id.clone(),
            login,
            client_id: sign_in.token.client_id.clone(),
            scopes: Vec::new(),
        },
        tokens: sign_in.token.tokens.clone(),
    })
}
