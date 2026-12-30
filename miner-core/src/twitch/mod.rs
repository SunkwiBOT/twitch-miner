pub mod identity;

pub mod auth;
pub mod channel_badges;
pub mod channels;
pub mod chat;
pub mod creator_badges;
pub mod drops;
mod hermes;
pub mod operations;
pub mod playback;
pub mod points;
pub mod pubsub;
pub mod quests;
pub mod recordings;
pub mod rewards;
pub mod search;
mod socket;
pub mod spade;
mod transport;

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;

use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, AUTHORIZATION, ORIGIN, REFERER,
};
use reqwest::{Method, StatusCode};
use serde_json::Value;
use tokio::sync::{RwLock, Semaphore};
use zeroize::Zeroizing;

use crate::config::ProxyScheme;
use crate::error::{Error, NetworkErrorKind, Result, INTEGRITY_CHECK_FAILED};
use crate::requests::{address_target, Pending, RequestKind, RequestLog, RequestOutcome};
use identity::AccountIdentity;
use miner_kit::http::Reach;
use miner_kit::pace::spread_retry;
use operations::Operation;

pub const GQL_URL: &str = "https://gql.twitch.tv/gql";
pub const OAUTH_URL: &str = "https://id.twitch.tv/oauth2";
pub const USHER_URL: &str = "https://usher.ttvnw.net/api/channel/hls/";
pub const WEB_URL: &str = "https://www.twitch.tv/";
pub const PUBSUB_URL: &str = "wss://pubsub-edge.twitch.tv/v1";
pub const HERMES_URL: &str = "wss://hermes.twitch.tv/v1";
pub const CHAT_URL: &str = "wss://irc-ws.chat.twitch.tv:443";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_CONCURRENT: usize = 6;
// ! Below MAX_CONCURRENT, so the slots and claims still get a request in
// while balances, directories or redemptions are on their way.
pub const POINTS_READS_AT_ONCE: usize = 4;
pub const DIRECTORY_READS_AT_ONCE: usize = 4;
const GQL_ATTEMPTS: u32 = 3;
const GQL_BACKOFF: Duration = Duration::from_millis(400);
pub(crate) const PROXY_TEST_TIMEOUT: Duration = Duration::from_secs(15);

pub struct TwitchHttp {
    pub client: reqwest::Client,
    socket_client: reqwest::Client,
    pub device_id: String,
    pub proxied: bool,
    pub requests: RequestLog,
    concurrent: Semaphore,
    // ! Shared with every other account sending through this same egress
    // (direct, or this same proxy): a 429 on any of them pauses them all.
    limiter: Arc<miner_kit::http::EgressLimiter>,
    pub(crate) reach: Reach,
}

impl TwitchHttp {
    pub fn new(device_id: String, proxy: Option<&str>, requests: RequestLog) -> Result<Self> {
        let proxy_address = proxy.map(str::trim).filter(|p| !p.is_empty());
        let proxy = proxy_address.map(parse_proxy).transpose()?;
        let build = |http1_only: bool| {
            let mut headers = HeaderMap::new();

            headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
            headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US"));

            let mut builder = reqwest::Client::builder()
                .default_headers(headers)
                .user_agent(identity::DEFAULT_USER_AGENT)
                .timeout(REQUEST_TIMEOUT)
                .gzip(true);

            if let Some(proxy) = proxy.clone() {
                builder = builder.proxy(proxy);
            }

            // ! The websocket library fails if the server picks HTTP/2 for the upgrade.
            if http1_only {
                builder = builder.http1_only();
            }

            builder.build().map_err(|error| {
                tracing::warn!(%error, "the HTTP client could not be built");

                Error::Transport(NetworkErrorKind::Other)
            })
        };

        Ok(Self {
            client: build(false)?,
            socket_client: build(true)?,
            device_id,
            proxied: proxy.is_some(),
            requests,
            concurrent: Semaphore::new(MAX_CONCURRENT),
            limiter: miner_kit::http::limiter_for(proxy_address),
            reach: Reach::default(),
        })
    }

    pub async fn permit(&self) -> tokio::sync::SemaphorePermit<'_> {
        self.concurrent
            .acquire()
            .await
            .expect("semaphore is never closed")
    }

    pub fn request(
        &self,
        method: Method,
        url: &str,
        identity: &AccountIdentity,
    ) -> reqwest::RequestBuilder {
        let mut builder = self
            .client
            .request(method, url)
            .header("Client-Id", &identity.client_id)
            .header(reqwest::header::USER_AGENT, &identity.user_agent)
            .header("X-Device-Id", &self.device_id);

        if let Some(origin) = identity.persona().origin() {
            builder = builder
                .header(ORIGIN, origin)
                .header(REFERER, format!("{origin}/"));
        }

        builder
    }

    pub async fn post_gql(
        &self,
        account_id: Option<&str>,
        identity: &AccountIdentity,
        operation: &str,
        token: Option<&str>,
        body: &Value,
    ) -> Result<GqlAnswer> {
        self.post_gql_leaving(account_id, identity, operation, token, body, || true)
            .await
    }

    // ! Twitch refuses a hash it retired, or every one of them for hours while it is down: the hash
    // goes first each time, and the refused request never ran.
    pub async fn post_operation(
        &self,
        account_id: Option<&str>,
        identity: &AccountIdentity,
        operation: Operation,
        token: Option<&str>,
        body: &Value,
        leaving: impl FnOnce() -> bool,
    ) -> Result<GqlAnswer> {
        let name = operation.name();
        let answer = self
            .post_gql_leaving(account_id, identity, name, token, body, leaving)
            .await?;

        match answer.as_text(operation, body) {
            Some(text) => {
                tracing::debug!(
                    operation = name,
                    "Twitch refused the query's hash: sent as text"
                );

                self.post_gql(account_id, identity, name, token, &text)
                    .await
            }
            None => Ok(answer),
        }
    }

    // ! `leaving` runs once the request has its slot and the egress is clear:
    // from there it may reach Twitch, before that it never left. `false`
    // keeps it from leaving at all.
    pub async fn post_gql_leaving(
        &self,
        account_id: Option<&str>,
        identity: &AccountIdentity,
        operation: &str,
        token: Option<&str>,
        body: &Value,
        leaving: impl FnOnce() -> bool,
    ) -> Result<GqlAnswer> {
        let _permit = self.permit().await;

        // ! Every account on this egress shares one pause: one of them
        // already hitting a 429 holds this request back too, instead of it
        // going out blind into the same limit. A long pause answers like a
        // 429 at once, so the account's loop keeps its beacons and video
        // going (they do not go through GQL) and asks again next pass.
        let Ok(admitted) = self.limiter.admit().await else {
            return Err(Error::Status(StatusCode::TOO_MANY_REQUESTS));
        };

        if !leaving() {
            return Err(Error::InvalidRequest("held back before it left".to_owned()));
        }

        let pending = self
            .requests
            .start(RequestKind::Gql, operation)
            .method(&Method::POST)
            .account(account_id);
        let mut request = self.request(Method::POST, GQL_URL, identity).json(body);

        if let Some(token) = token {
            request = request.header(AUTHORIZATION, format!("OAuth {token}"));
        }

        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                let error = Error::from(error);

                self.reach.data(false);
                pending.failed(&error);

                return Err(error);
            }
        };
        let status = response.status();

        // ! Twitch's own clock, measured on every answer whatever its status:
        // comparisons against a time Twitch itself stamped use this, not a
        // silently drifting local one.
        if let Some(date) = response
            .headers()
            .get(reqwest::header::DATE)
            .and_then(|value| value.to_str().ok())
        {
            miner_kit::clock::shared().observe_date_header(date);
        }

        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.trim().parse().ok())
                .map(Duration::from_secs);

            self.limiter.pause(retry_after);
        }

        if !status.is_success() {
            self.reach.data(true);
            pending.answered(status);

            return Err(Error::Status(status));
        }

        self.limiter.on_success(admitted);

        match response.json::<Value>().await {
            Ok(answer) => {
                self.reach.data(true);

                let answer = GqlAnswer::new(answer);

                answer.record(pending, status);

                Ok(answer)
            }
            Err(error) => {
                // ! An answer cut on its way is no answer: some networks let only its start through.
                self.reach.data(false);

                let error = Error::from(error);

                pending.failed(&error);

                Err(error)
            }
        }
    }
}

#[derive(Clone)]
pub struct TwitchClient {
    pub http: Arc<TwitchHttp>,
    pub user_id: String,
    pub login: String,
    pub identity: AccountIdentity,
    token: Arc<RwLock<Zeroizing<String>>>,
}

#[derive(Debug, PartialEq, Eq)]
enum StatusOutcome {
    Retry(Error),
    Fail(Error),
}

impl TwitchClient {
    pub fn new(
        http: Arc<TwitchHttp>,
        user_id: String,
        login: String,
        identity: AccountIdentity,
        access_token: String,
    ) -> Self {
        Self {
            http,
            user_id,
            login,
            identity,
            token: Arc::new(RwLock::new(Zeroizing::new(access_token))),
        }
    }

    pub async fn token(&self) -> Zeroizing<String> {
        self.token.read().await.clone()
    }

    pub async fn set_token(&self, token: String) {
        *self.token.write().await = Zeroizing::new(token);
    }

    pub async fn gql(&self, operation: Operation, variables: Value) -> Result<Value> {
        self.gql_resent(operation, variables)
            .await
            .map(|(answer, _)| answer)
    }

    pub async fn gql_resent(
        &self,
        operation: Operation,
        variables: Value,
    ) -> Result<(Value, bool)> {
        self.send_gql(operation, &operation.request(variables))
            .await
    }

    // ! A mutation that spends points goes once: sent again after a lost
    // answer, Twitch could take it twice.
    pub async fn gql_once(
        &self,
        operation: Operation,
        variables: Value,
        leaving: impl FnOnce() -> bool,
    ) -> Result<Value> {
        let token = self.token.read().await.clone();
        let sent = self
            .http
            .post_operation(
                Some(&self.user_id),
                &self.identity,
                operation,
                Some(&token),
                &operation.request(variables),
                leaving,
            )
            .await;

        match sent {
            Ok(answer) => answer.checked(operation),
            Err(Error::Status(status)) => match status_outcome(status) {
                StatusOutcome::Retry(error) | StatusOutcome::Fail(error) => Err(error),
            },
            Err(error) => Err(error),
        }
    }

    pub async fn gql_batch(
        &self,
        operation: Operation,
        variables: impl IntoIterator<Item = Value>,
    ) -> Result<Value> {
        let batch: Vec<Value> = variables
            .into_iter()
            .map(|variables| operation.request(variables))
            .collect();

        self.send_gql(operation, &Value::Array(batch))
            .await
            .map(|(answer, _)| answer)
    }

    async fn send_gql(&self, operation: Operation, body: &Value) -> Result<(Value, bool)> {
        let token = self.token.read().await.clone();

        // ! One permit per attempt, given back before the pause: an account
        // backing off must not sit on the slots the others share.
        gql_retried(operation, &self.http.limiter, || {
            self.http.post_operation(
                Some(&self.user_id),
                &self.identity,
                operation,
                Some(&token),
                body,
                || true,
            )
        })
        .await
    }
}

async fn gql_retried<F: Future<Output = Result<GqlAnswer>>>(
    operation: Operation,
    limiter: &miner_kit::http::EgressLimiter,
    mut send: impl FnMut() -> F,
) -> Result<(Value, bool)> {
    let mut attempt = 1;
    let mut forbidden = false;

    loop {
        let retried = match send().await {
            Ok(answer) => match answer.checked(operation) {
                // ! Refused for hours at times: `inventory` says when it is worth asking again.
                Err(error) if busy(&error) && operation != Operation::Inventory => error,
                answer => return answer.map(|answer| (answer, attempt > 1)),
            },
            // ! A 403 twice in a row is no passing hiccup: likely a rate limit in disguise,
            // so every account on this egress waits with this one.
            Err(Error::Status(StatusCode::FORBIDDEN)) if forbidden => {
                limiter.pause(None);

                return Err(Error::Status(StatusCode::FORBIDDEN));
            }
            Err(Error::Status(status)) => match status_outcome(status) {
                StatusOutcome::Retry(error) => {
                    forbidden = status == StatusCode::FORBIDDEN;

                    error
                }
                StatusOutcome::Fail(error) => return Err(error),
            },
            Err(error) => error,
        };

        if attempt == GQL_ATTEMPTS {
            return Err(retried);
        }

        tokio::time::sleep(spread_retry(GQL_BACKOFF * attempt)).await;
        attempt += 1;
    }
}

// ! Only 401 says the token is dead. Twitch, a proxy or Cloudflare also answer
// 403 for an integrity check, a proxy address or a disguised rate limit: that
// passes, so it is retried like a busy server.
fn status_outcome(status: StatusCode) -> StatusOutcome {
    if status == StatusCode::UNAUTHORIZED {
        return StatusOutcome::Fail(Error::Unauthorized);
    }

    if retried_status(status) {
        return StatusOutcome::Retry(Error::Status(status));
    }

    StatusOutcome::Fail(Error::Status(status))
}

const OUTDATED_QUERY: &str = "persisted query outdated";
const SERVICE_ERRORS: [&str; 2] = ["service error", "service timeout"];

// ! GraphQL errors arrive with status 200. Persisted-query misses mean a
// hash is outdated; integrity failures mean the operation needs the web client.
fn gql_refusal(body: &Value) -> Option<&'static str> {
    let refusals: Vec<Option<&'static str>> = match body {
        Value::Array(items) => items.iter().map(item_refusal).collect(),
        _ => vec![item_refusal(body)],
    };

    refusals
        .iter()
        .flatten()
        .find(|refusal| !SERVICE_ERRORS.contains(refusal))
        .or_else(|| {
            refusals
                .iter()
                .all(Option::is_some)
                .then(|| refusals.first().and_then(Option::as_ref))
                .flatten()
        })
        .copied()
}

// ! Beside one of these, a service error only names the entries Twitch could not read, a closed
// channel say: the list itself is whole.
const LISTS: [&str; 2] = ["/data/user/follows/edges", "/data/game/streams/edges"];

fn list_given(item: &Value) -> bool {
    LISTS
        .iter()
        .filter_map(|list| item.pointer(list)?.as_array())
        .any(|entries| !entries.is_empty())
}

fn item_refusal(item: &Value) -> Option<&'static str> {
    values(&item["errors"]).find_map(|error| {
        let message = error["message"].as_str().unwrap_or("");

        if message.contains("PersistedQueryNotFound") {
            return Some(OUTDATED_QUERY);
        }

        if message.contains("integrity") {
            return Some(INTEGRITY_CHECK_FAILED);
        }

        SERVICE_ERRORS
            .iter()
            .find(|service| message.contains(*service))
            .filter(|_| !list_given(item))
            .copied()
    })
}

pub(crate) fn gql_error(operation: Operation, response: &Value) -> Option<Error> {
    values(&response["errors"]).next().map(|error| Error::Gql {
        operation: operation.name(),
        code: text(&error["message"]).unwrap_or_default(),
    })
}

fn first_error(body: &Value) -> Option<String> {
    let first = |item: &Value| {
        values(&item["errors"])
            .next()
            .map(|error| error["message"].as_str().unwrap_or_default().to_owned())
    };

    match body {
        Value::Array(items) => items.iter().find_map(first),
        _ => first(body),
    }
}

pub struct GqlAnswer {
    pub body: Value,
    refusal: Option<&'static str>,
}

impl GqlAnswer {
    pub(crate) fn new(body: Value) -> Self {
        let refusal = gql_refusal(&body);

        Self { body, refusal }
    }

    fn as_text(&self, operation: Operation, body: &Value) -> Option<Value> {
        if self.refusal != Some(OUTDATED_QUERY) {
            return None;
        }

        operation.as_text(body)
    }

    // ! Twitch may add an error next to the data when it could not read one
    // field: only one failing the call counts.
    fn record(&self, pending: Pending, status: StatusCode) {
        let outcome = if self.refusal.is_some() {
            RequestOutcome::Graphql
        } else {
            RequestOutcome::Ok
        };

        pending.finish(outcome, Some(status.as_u16()), first_error(&self.body));
    }

    pub(crate) fn checked(self, operation: Operation) -> Result<Value> {
        match self.refusal {
            Some(code) if SERVICE_ERRORS.contains(&code) && operation.kept_beside(&self.body) => {
                Ok(self.body)
            }
            Some(code) => Err(Error::Gql {
                operation: operation.name(),
                code: code.to_owned(),
            }),
            None => Ok(self.body),
        }
    }
}

fn retried_status(status: StatusCode) -> bool {
    status == StatusCode::FORBIDDEN
        || status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

// ! Twitch answered that a part of it is failing: not a refusal.
pub(crate) fn busy(error: &Error) -> bool {
    matches!(error, Error::Gql { code, .. } if SERVICE_ERRORS.contains(&code.as_str()))
}

pub fn transient(error: &Error) -> bool {
    match error {
        Error::Status(status) => retried_status(*status),
        Error::Transport(kind) => *kind == NetworkErrorKind::Timeout,
        other => busy(other),
    }
}

// ! No message quotes the URL, nor its scheme: without one, `user:password@host` reads as scheme `user`.
pub fn parse_proxy(url: &str) -> Result<reqwest::Proxy> {
    let parsed =
        url::Url::parse(url).map_err(|_| Error::InvalidProxy("the proxy is not a URL".into()))?;

    if !ProxyScheme::ALL
        .iter()
        .any(|scheme| scheme.as_str() == parsed.scheme())
    {
        return Err(Error::InvalidProxy(
            "the proxy scheme is not supported".into(),
        ));
    }

    if parsed.host_str().is_none() {
        return Err(Error::InvalidProxy("proxy URL has no host".into()));
    }

    reqwest::Proxy::all(parsed.as_str())
        .map_err(|_| Error::InvalidProxy("the HTTP client refused the proxy".into()))
}

// ! Shared by every settings path that stores a proxy (account settings,
// global settings, a token import's batch proxy): trims it and validates
// it once, as the one place that decides what a stored proxy string looks like.
pub fn trim_and_validate_proxy(proxy: &str) -> Result<String> {
    let proxy = proxy.trim().to_owned();

    if !proxy.is_empty() {
        parse_proxy(&proxy)?;
    }

    Ok(proxy)
}

pub async fn test_proxy(proxy: &str, requests: RequestLog) -> Result<Duration> {
    let http = TwitchHttp::new(miner_kit::ids::random_device_id(), Some(proxy), requests)?;
    let address = format!("{OAUTH_URL}/validate");
    let started = std::time::Instant::now();
    let response = http
        .requests
        .start(RequestKind::ProxyTest, address_target(&address))
        .expecting(&[StatusCode::UNAUTHORIZED])
        .send(http.client.get(&address).timeout(PROXY_TEST_TIMEOUT))
        .await?;
    let status = response.status();

    // ! 401 is the expected answer without a token: the proxy reached Twitch.
    if status != StatusCode::UNAUTHORIZED && !status.is_success() {
        return Err(Error::Status(status));
    }

    Ok(started.elapsed())
}

pub fn values(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

pub(crate) fn note_left_out(list: &'static str, total: usize, kept: usize) {
    if kept < total {
        tracing::debug!(list, left_out = total - kept, "items of an answer left out");
    }
}

pub fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|v| !v.is_empty()).map(str::to_owned)
}

pub fn parse_time(value: &Value) -> Option<Timestamp> {
    text(value)?.parse().ok()
}

pub fn saturated(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

pub fn count(value: &Value) -> u32 {
    value.as_u64().map_or(0, saturated)
}
