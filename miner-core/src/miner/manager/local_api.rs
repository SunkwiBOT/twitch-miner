use super::*;

impl Manager {
    // ! The local API's own tokens, independent from the dashboard's
    // password session (which always counts as `admin`).
    pub fn local_api_tokens(&self) -> Result<Vec<LocalApiTokenView>> {
        Ok(self
            .local_api_tokens
            .list(&self.store)?
            .into_iter()
            .map(local_api_token_view)
            .collect())
    }

    pub fn create_local_api_token(
        &self,
        request: CreateLocalApiTokenRequest,
    ) -> Result<CreateLocalApiTokenResponse> {
        let permissions: Permissions = match request.preset {
            Some(preset) => preset.to_preset().permissions(),
            None => request
                .permissions
                .into_iter()
                .map(LocalApiPermission::to_permission)
                .collect(),
        };

        if permissions.is_empty() {
            return Err(Error::InvalidRequest(
                "a token needs a preset or at least one permission".to_owned(),
            ));
        }

        let name = request.name.trim();

        if name.is_empty() {
            return Err(Error::InvalidRequest("a token needs a name".to_owned()));
        }

        let allowlist = IpAllowlist::parse(request.allowlist.iter().map(String::as_str))
            .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        let minted = self.local_api_tokens.mint(
            &self.store,
            NewToken {
                name: name.to_owned(),
                permissions,
                allowlist,
                expiry: request.expiry.to_expiry(),
            },
            Timestamp::now(),
        )?;

        Ok(CreateLocalApiTokenResponse {
            secret: minted.secret.expose().to_owned(),
            token: local_api_token_view(minted.token),
        })
    }

    pub fn revoke_every_local_api_token(&self) -> Result<usize> {
        let tokens = self.local_api_tokens.list(&self.store)?;

        for token in &tokens {
            self.revoke_local_api_token(&token.id)?;
        }

        Ok(tokens.len())
    }

    pub fn revoke_local_api_token(&self, id: &str) -> Result<LocalApiTokenView> {
        let revoked = self
            .local_api_tokens
            .revoke(&self.store, id)?
            .ok_or_else(|| Error::InvalidRequest("unknown token".to_owned()))?;
        let _ = self.token_revocations.send(id.to_owned());

        Ok(local_api_token_view(revoked))
    }

    // ! Collapsed to the dashboard's own "signed out" code for every reason
    // short of a missing permission: a precise reason would let a caller
    // probe a token it does not hold. The token's whole grant, id and
    // expiry come back, for the routes (`/api/command`) whose permission
    // depends on the body and for the per-token session (a token's
    // open SSE or WebSocket stream must end with that same token, not
    // outlive it until the connection happens to drop).
    pub fn authenticate_local_api_token(
        &self,
        presented: &str,
        ip: IpAddr,
        required: impl Into<Option<Permission>>,
    ) -> Result<AuthenticatedToken> {
        let token = self
            .local_api_tokens
            .authenticate(&self.store, presented, ip, required, Timestamp::now())?
            .map_err(|denied| match denied {
                Denied::MissingPermission(permission) => {
                    Error::MissingPermission(permission.to_string())
                }
                Denied::UnknownToken | Denied::Expired | Denied::AddressNotAllowed => {
                    Error::TokenRejected
                }
            })?;

        Ok(AuthenticatedToken {
            id: token.id,
            permissions: token.permissions,
            expires_at: token.expires_at,
        })
    }

    pub fn local_api_webhooks(&self) -> Result<Vec<WebhookView>> {
        Ok(self
            .store
            .local_api_webhooks()?
            .into_iter()
            .map(webhook_view)
            .collect())
    }

    pub async fn create_webhook(
        &self,
        request: CreateWebhookRequest,
    ) -> Result<CreateWebhookResponse> {
        WebhookTarget::new(&request.url, request.allow_private)
            .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        known_event_names(&request.events)?;

        // ! Sealed with the key in use until the row is written.
        let _vault_user = self.vault_user(None).await;
        let vault = self.vault()?;
        let secret = WebhookSecret::generate();
        let record = WebhookRecord {
            id: miner_kit::ids::random_hex(8),
            url: request.url,
            events: request.events,
            enabled: true,
            allow_private: request.allow_private,
            created_at: Timestamp::now(),
        };

        self.store
            .insert_local_api_webhook(&record, secret.to_secret().expose(), &vault)?;

        Ok(CreateWebhookResponse {
            secret: secret.to_secret().expose().to_owned(),
            webhook: webhook_view(record),
        })
    }

    pub fn update_webhook(&self, request: UpdateWebhookRequest) -> Result<()> {
        let webhooks = self.store.local_api_webhooks()?;
        let existing = webhooks
            .iter()
            .find(|webhook| webhook.id == request.id)
            .ok_or_else(|| Error::InvalidRequest("unknown webhook".to_owned()))?;

        if let Some(url) = &request.url {
            WebhookTarget::new(url, existing.allow_private)
                .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        }

        if let Some(events) = &request.events {
            known_event_names(events)?;
        }

        let changed = self.store.update_local_api_webhook(
            &request.id,
            request.url.as_deref(),
            request.events.as_deref(),
            request.enabled,
        )?;

        if changed {
            let _ = self.webhook_changes.send(WebhookChange::One(request.id));

            Ok(())
        } else {
            Err(Error::InvalidRequest(
                "nothing to update: give at least one field".to_owned(),
            ))
        }
    }

    pub fn delete_webhook(&self, id: &str) -> Result<()> {
        if self.store.delete_local_api_webhook(id)? {
            let _ = self
                .webhook_changes
                .send(WebhookChange::Removed(id.to_owned()));

            Ok(())
        } else {
            Err(Error::InvalidRequest("unknown webhook".to_owned()))
        }
    }

    pub async fn regenerate_webhook_secret(
        &self,
        id: &str,
    ) -> Result<RegenerateWebhookSecretResponse> {
        let _vault_user = self.vault_user(None).await;
        let vault = self.vault()?;
        let secret = WebhookSecret::generate();

        if self
            .store
            .regenerate_webhook_secret(id, secret.to_secret().expose(), &vault)?
        {
            let _ = self.webhook_changes.send(WebhookChange::One(id.to_owned()));

            Ok(RegenerateWebhookSecretResponse {
                secret: secret.to_secret().expose().to_owned(),
            })
        } else {
            Err(Error::InvalidRequest("unknown webhook".to_owned()))
        }
    }

    // ! Every enabled webhook subscribed to `event` (an empty filter
    // subscribes to everything), its target validated again and its secret
    // unsealed. A locked vault delivers nothing rather than failing the batch.
    pub fn webhook_targets_for(&self, event: &str) -> Vec<WebhookParts> {
        let Ok(webhooks) = self.store.local_api_webhooks() else {
            return Vec::new();
        };
        let Ok(vault) = self.vault() else {
            return Vec::new();
        };

        webhooks
            .into_iter()
            .filter(|webhook| {
                webhook.enabled
                    && (webhook.events.is_empty() || webhook.events.iter().any(|e| e == event))
            })
            .filter_map(|webhook| self.webhook_delivery_parts(webhook, &vault))
            .collect()
    }

    // ! The "send a test event" button: the one webhook regardless of its
    // event filter, but still only when enabled and usable.
    pub fn webhook_target_by_id(&self, id: &str) -> Option<WebhookParts> {
        let webhook = self
            .store
            .local_api_webhooks()
            .ok()?
            .into_iter()
            .find(|webhook| webhook.id == id && webhook.enabled)?;
        let vault = self.vault().ok()?;

        self.webhook_delivery_parts(webhook, &vault)
    }

    pub(super) fn webhook_delivery_parts(
        &self,
        webhook: WebhookRecord,
        vault: &Vault,
    ) -> Option<WebhookParts> {
        let target = WebhookTarget::new(&webhook.url, webhook.allow_private).ok()?;
        let secret_text = self.store.webhook_secret(&webhook.id, vault).ok()??;
        let secret = WebhookSecret::parse(&secret_text).ok()?;

        Some(WebhookParts {
            id: webhook.id,
            target,
            secret,
        })
    }
}
