use std::convert::Infallible;

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{Stream, StreamExt};
use miner_core::api::RevokedLocalApiTokenResponse;
use miner_kit::server::feed::Published;
use tokio::sync::broadcast::error::RecvError;

use super::*;

// ! A server's own switch: the desktop window opens and closes its port
// itself, through its own commands.
pub(super) async fn switch_local_api(
    State(state): State<Shared>,
    Body(request): Body<LocalApiSwitchRequest>,
) -> Result<StatusCode, Failure> {
    if !state.manager.install_kind().is_server() {
        return Err(ErrorCode::NotSupported.into());
    }

    state.manager.set_local_api_enabled(request.enabled).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn list_local_api_tokens(
    State(state): State<Shared>,
) -> Result<Json<LocalApiTokensResponse>, Failure> {
    Ok(Json(LocalApiTokensResponse {
        tokens: state.manager.local_api_tokens()?,
    }))
}

pub(super) async fn create_local_api_token(
    State(state): State<Shared>,
    Body(request): Body<CreateLocalApiTokenRequest>,
) -> Result<(StatusCode, Json<CreateLocalApiTokenResponse>), Failure> {
    Ok((
        StatusCode::CREATED,
        Json(state.manager.create_local_api_token(request)?),
    ))
}

pub(super) async fn revoke_local_api_token(
    State(state): State<Shared>,
    Body(request): Body<LocalApiTokenIdRequest>,
) -> Result<StatusCode, Failure> {
    state.manager.revoke_local_api_token(&request.id)?;

    Ok(StatusCode::NO_CONTENT)
}

// ! The one token route a token may call, on itself only: the app's own
// sign-in has no token to revoke.
pub(super) async fn revoke_own_local_api_token(
    State(state): State<Shared>,
    Extension(lease): Extension<SessionLease>,
) -> Result<Json<RevokedLocalApiTokenResponse>, Failure> {
    let Some(id) = lease.token_id() else {
        return Err(ErrorCode::InvalidRequest.into());
    };

    Ok(Json(RevokedLocalApiTokenResponse {
        revoked: state.manager.revoke_local_api_token(id)?,
    }))
}

pub(super) async fn list_webhooks(
    State(state): State<Shared>,
) -> Result<Json<WebhooksResponse>, Failure> {
    Ok(Json(WebhooksResponse {
        webhooks: state.manager.local_api_webhooks()?,
    }))
}

pub(super) async fn create_webhook(
    State(state): State<Shared>,
    Body(request): Body<CreateWebhookRequest>,
) -> Result<(StatusCode, Json<CreateWebhookResponse>), Failure> {
    Ok((
        StatusCode::CREATED,
        Json(state.manager.create_webhook(request).await?),
    ))
}

pub(super) async fn update_webhook(
    State(state): State<Shared>,
    Body(request): Body<UpdateWebhookRequest>,
) -> Result<StatusCode, Failure> {
    state.manager.update_webhook(request)?;

    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn delete_webhook(
    State(state): State<Shared>,
    Body(request): Body<WebhookIdRequest>,
) -> Result<StatusCode, Failure> {
    state.manager.delete_webhook(&request.id)?;

    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn regenerate_webhook_secret(
    State(state): State<Shared>,
    Body(request): Body<WebhookIdRequest>,
) -> Result<Json<RegenerateWebhookSecretResponse>, Failure> {
    Ok(Json(
        state.manager.regenerate_webhook_secret(&request.id).await?,
    ))
}

pub(super) async fn test_webhook(
    State(state): State<Shared>,
    Body(request): Body<WebhookIdRequest>,
) -> Result<Json<WebhookDelivery>, Failure> {
    state
        .webhooks
        .test(&request.id)
        .await
        .map(Json)
        .ok_or_else(|| Failure::from(ErrorCode::NotFound))
}

pub(super) async fn webhook_deliveries(
    State(state): State<Shared>,
    Params(query): Params<WebhookIdRequest>,
) -> Json<WebhookDeliveriesResponse> {
    Json(WebhookDeliveriesResponse {
        deliveries: state.webhooks.log.deliveries(&query.id),
    })
}

const SNAPSHOT_EVENT: &str = "snapshot";

// ! What of the snapshot a reader's permissions show, the same over HTTP and
// SSE. Secrets need `settings:write`; a pending sign-in's device code
// (`Snapshot::hide_login_flow`) `accounts:write`, since a read-only token may
// hold `settings:write` without ever being allowed to add an account; the
// journal entries it carries `logs:read`.
#[derive(Clone, Copy)]
pub(super) struct Shown {
    secrets: bool,
    login: bool,
    journal: bool,
}

impl Shown {
    pub(super) fn to(granted: &miner_kit::local_api::Permissions) -> Self {
        Self {
            secrets: granted.allows(Permission::SettingsWrite),
            login: granted.allows(Permission::AccountsWrite),
            journal: granted.allows(Permission::LogsRead),
        }
    }

    fn everything(self) -> bool {
        self.secrets && self.login && self.journal
    }

    fn index(self) -> usize {
        usize::from(self.secrets) | usize::from(self.login) << 1 | usize::from(self.journal) << 2
    }

    pub(super) fn hide(self, snapshot: &mut miner_core::api::Snapshot) {
        if !self.secrets {
            snapshot.hide_secrets();
        }

        if !self.login {
            snapshot.hide_login_flow();
        }

        if !self.journal {
            snapshot.hide_journal();
        }
    }
}

// ! The published snapshot as readers without some permissions get it: built
// once per published snapshot for every client of the same permissions, never
// once per client.
#[derive(Default)]
pub struct HiddenSnapshots(std::sync::Mutex<Option<HiddenVariants>>);

struct HiddenVariants {
    source: u64,
    texts: [Option<Option<String>>; 8],
}

impl HiddenSnapshots {
    fn event(&self, published: &Published, shown: Shown) -> Option<Event> {
        let event = Event::default().event(SNAPSHOT_EVENT);

        if shown.everything() {
            return Some(event.data(published.plain_message()));
        }

        let mut cache = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = cache
            .as_ref()
            .is_some_and(|variants| variants.source == published.number());

        if !current {
            *cache = None;
        }

        let variants = cache.get_or_insert_with(|| HiddenVariants {
            source: published.number(),
            texts: Default::default(),
        });
        let hidden = variants.texts[shown.index()]
            .get_or_insert_with(|| hidden_text(&published.plain_message(), shown))
            .as_deref()?;

        Some(event.data(hidden))
    }
}

fn hidden_text(text: &str, shown: Shown) -> Option<String> {
    let mut message: ServerMessage = serde_json::from_str(text).ok()?;

    if let ServerMessage::Snapshot { snapshot, .. } = &mut message {
        shown.hide(snapshot);
    }

    serde_json::to_string(&message).ok()
}

// ! A plain SSE stream, for scripts and `curl` (the dashboard itself keeps
// the richer websocket channel, `push.rs`'s `events`): the same two
// sources, without the ping/pong a browser tab does not need. While the
// app password locks the vault, only the reduced snapshot goes out, never
// a journal event.
pub(super) async fn local_api_events(
    State(state): State<Shared>,
    Extension(Grant(granted)): Extension<Grant>,
    Extension(lease): Extension<SessionLease>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Failure> {
    // ! The scripts' own stream: switched off, no caller finds it.
    if !state.manager.global_settings().await.local_api.enabled {
        return Err(ErrorCode::NotFound.into());
    }

    state.snapshots.publish().await;

    let shown = Shown::to(&granted);
    let mut snapshots = state.snapshots.subscribe();
    let events = state.manager.subscribe();
    let first = snapshots.borrow_and_update().clone();
    let initial = futures_util::stream::iter(
        first
            .and_then(|published| state.hidden_snapshots.event(&published, shown))
            .map(Ok),
    );
    let rest = futures_util::stream::unfold(
        (snapshots, events, lease, state),
        move |(mut snapshots, mut events, lease, state)| async move {
            loop {
                tokio::select! {
                    biased;

                    () = lease.ended() => {
                        return None;
                    }
                    changed = snapshots.changed() => {
                        if changed.is_err() {
                            return None;
                        }

                        let Some(published) = snapshots.borrow_and_update().clone() else { continue };
                        let Some(event) = state.hidden_snapshots.event(&published, shown) else { continue };

                        return Some((Ok(event), (snapshots, events, lease, state)));
                    }
                    event = events.recv() => match event {
                        Ok(event) => {
                            if !state.manager.vault_status().await.unlocked {
                                continue;
                            }

                            let Ok(json) = serde_json::to_string(&event) else { continue };

                            return Some((Ok(Event::default().event(event.kind.as_str()).data(json)), (snapshots, events, lease, state)));
                        }
                        Err(RecvError::Lagged(_)) => continue,
                        Err(RecvError::Closed) => return None,
                    },
                }
            }
        },
    );

    Ok(Sse::new(initial.chain(rest)).keep_alive(KeepAlive::default()))
}
