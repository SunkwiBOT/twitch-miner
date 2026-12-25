use std::fmt;

use jiff::{SignedDuration, Timestamp};
use reqwest::{Method, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zeroize::{Zeroize, ZeroizeOnDrop};

use super::identity::{AccountIdentity, TV_CLIENT_ID};
use super::{TwitchHttp, OAUTH_URL};
use crate::api::TwitchPage;
use crate::error::{Error, Result};
use crate::requests::{address_target, RequestKind};

// ! Only what the miner uses: the account (`user_read`) and the chat login (`chat:read`). Drops,
// points, follows and subscriptions go through first-party GQL, which does not check these scopes.
const SCOPES: &str = "chat:read user_read";

const MASKED: &str = "[redacted]";

#[derive(Clone, Serialize, Deserialize)]
pub struct DeviceCode {
    #[serde(skip_serializing)]
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval_seconds: u64,
    pub issued_at: Timestamp,
    pub expires_at: Timestamp,
}

// ! The secret half stays out of `{:?}`: the log redaction only catches it
// when it looks like a key.
impl fmt::Debug for DeviceCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DeviceCode")
            .field("device_code", &MASKED)
            .field("user_code", &self.user_code)
            .field("verification_uri", &self.verification_uri)
            .field("interval_seconds", &self.interval_seconds)
            .field("issued_at", &self.issued_at)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct TokenSet {
    pub access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
}

impl fmt::Debug for TokenSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TokenSet")
            .field("access_token", &MASKED)
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| MASKED),
            )
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Validation {
    pub user_id: String,
    pub login: String,
    pub client_id: String,
    pub scopes: Vec<String>,
}

pub enum Poll {
    Pending,
    Token(TokenSet),
}

async fn oauth(
    http: &TwitchHttp,
    account_id: Option<&str>,
    path: &str,
    form: &[(&str, &str)],
    expected: &'static [StatusCode],
    identity: &AccountIdentity,
) -> Result<(StatusCode, Value)> {
    let address = format!("{OAUTH_URL}/{path}");
    let sent = http
        .requests
        .start(RequestKind::Auth, address_target(&address))
        .account(account_id)
        .expecting(expected)
        .send(http.request(Method::POST, &address, identity).form(form))
        .await;

    http.reach.elsewhere(OAUTH_URL, sent.is_ok());

    let response = sent?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);

    Ok((status, body))
}

pub async fn start_device_flow(http: &TwitchHttp) -> Result<DeviceCode> {
    let (status, body) = oauth(
        http,
        None,
        "device",
        &[("client_id", TV_CLIENT_ID), ("scopes", SCOPES)],
        &[],
        &AccountIdentity::default(),
    )
    .await?;

    if status != StatusCode::OK {
        let message = body["message"].as_str().unwrap_or("device code refused");

        return Err(Error::InvalidResponse(format!("{status}: {message}")));
    }

    let device_code = body["device_code"]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Error::InvalidResponse("device_code missing".into()))?;
    let user_code = body["user_code"]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Error::InvalidResponse("user_code missing".into()))?;
    let expires_in = body["expires_in"].as_i64().unwrap_or(1800).clamp(60, 3600);
    let issued_at = Timestamp::now();

    Ok(DeviceCode {
        device_code: device_code.to_owned(),
        user_code: user_code.to_owned(),
        verification_uri: activation_link(
            body["verification_uri"]
                .as_str()
                .unwrap_or(TwitchPage::Activate.url()),
            user_code,
        ),
        interval_seconds: body["interval"].as_u64().unwrap_or(5).clamp(1, 60),
        issued_at,
        expires_at: issued_at + SignedDuration::from_secs(expires_in),
    })
}

pub fn activation_link(uri: &str, user_code: &str) -> String {
    if uri.contains("device-code=") {
        return uri.to_owned();
    }

    let separator = if uri.contains('?') { '&' } else { '?' };

    format!("{uri}{separator}device-code={user_code}")
}

// ! The code waits up to an hour: a dropped connection or a busy Twitch is only a missed poll.
pub fn missed_poll(error: &Error) -> bool {
    matches!(error, Error::Network(_) | Error::Transport(_)) || super::transient(error)
}

pub async fn poll_device_flow(http: &TwitchHttp, code: &DeviceCode) -> Result<Poll> {
    if Timestamp::now() >= code.expires_at {
        return Err(Error::DeviceCodeExpired);
    }

    // ! Twitch answers 400 while the code waits for the user: not a failure.
    let (status, body) = oauth(
        http,
        None,
        "token",
        &[
            ("client_id", TV_CLIENT_ID),
            ("device_code", &code.device_code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ],
        &[StatusCode::BAD_REQUEST],
        &AccountIdentity::default(),
    )
    .await?;

    if status == StatusCode::OK {
        return Ok(Poll::Token(parse_tokens(&body)?));
    }

    if status != StatusCode::BAD_REQUEST {
        return Err(Error::Status(status));
    }

    still_waiting(&body)
}

// ! Any other answer means the code is gone for good, consumed by a token whose answer was lost included: a new code is the only way on.
fn still_waiting(body: &Value) -> Result<Poll> {
    match body["message"].as_str() {
        Some("authorization_pending" | "slow_down") => Ok(Poll::Pending),
        _ => Err(Error::DeviceCodeExpired),
    }
}

fn parse_tokens(body: &Value) -> Result<TokenSet> {
    let access_token = body["access_token"]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Error::InvalidResponse("access_token missing".into()))?;

    Ok(TokenSet {
        access_token: access_token.to_owned(),
        refresh_token: body["refresh_token"]
            .as_str()
            .filter(|v| !v.is_empty())
            .map(str::to_owned),
    })
}

enum ValidationOutcome {
    Invalid,
    Valid(Validation),
}

async fn validate_raw(
    http: &TwitchHttp,
    account_id: Option<&str>,
    identity: &AccountIdentity,
    access_token: &str,
) -> Result<ValidationOutcome> {
    let address = format!("{OAUTH_URL}/validate");
    let sent = http
        .requests
        .start(RequestKind::Auth, address_target(&address))
        .account(account_id)
        .send(
            http.request(Method::GET, &address, identity)
                .header("Authorization", format!("OAuth {access_token}")),
        )
        .await;

    http.reach.elsewhere(OAUTH_URL, sent.is_ok());

    let response = sent?;
    let status = response.status();

    if status == StatusCode::UNAUTHORIZED {
        return Ok(ValidationOutcome::Invalid);
    }

    if status != StatusCode::OK {
        return Err(Error::Status(status));
    }

    let body: Value = response.json().await?;
    let scopes = body["scopes"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();

    Ok(ValidationOutcome::Valid(Validation {
        user_id: body["user_id"]
            .as_str()
            .ok_or_else(|| Error::InvalidResponse("user_id missing".into()))?
            .to_owned(),
        login: body["login"].as_str().unwrap_or_default().to_owned(),
        client_id: body["client_id"].as_str().unwrap_or_default().to_owned(),
        scopes,
    }))
}

pub async fn validate(
    http: &TwitchHttp,
    account_id: Option<&str>,
    identity: &AccountIdentity,
    access_token: &str,
) -> Result<Option<Validation>> {
    match validate_raw(http, account_id, identity, access_token).await? {
        ValidationOutcome::Invalid => Ok(None),
        ValidationOutcome::Valid(validation) => Ok(Some(validation)),
    }
}

// ! A pasted token tells the import flow apart from a dead session: the user
// gets to know whether to retype it or sign in with the device code instead.
// Any client's valid token is accepted: the caller reads `client_id` and
// `scopes` to warn that Twitch may refuse some actions. No account exists
// yet, so the default (TV) identity is what asks Twitch for it.
pub async fn validate_pasted_token(http: &TwitchHttp, access_token: &str) -> Result<Validation> {
    match validate_raw(http, None, &AccountIdentity::default(), access_token).await? {
        ValidationOutcome::Invalid => Err(Error::InvalidToken),
        ValidationOutcome::Valid(validation) => Ok(validation),
    }
}

pub fn has_required_scopes(scopes: &[String]) -> bool {
    SCOPES
        .split_whitespace()
        .all(|required| scopes.iter().any(|scope| scope == required))
}

// ! Accepts what people actually paste: IRC-style `oauth:`, the `OAuth `
// scheme from an Authorization header, or the bare token.
pub fn parse_pasted_token(input: &str) -> Result<String> {
    // ! Only the start is trimmed before the prefix check: trimming both ends
    // first would erase a lone trailing `OAuth ` separator with nothing after it.
    let trimmed = input.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    let token = if let Some(rest) = lower.strip_prefix("oauth:") {
        &trimmed[trimmed.len() - rest.len()..]
    } else if let Some(rest) = lower.strip_prefix("oauth ") {
        &trimmed[trimmed.len() - rest.len()..]
    } else {
        trimmed
    }
    .trim();

    if token.is_empty() {
        return Err(Error::InvalidRequest("paste a token".into()));
    }

    Ok(token.to_owned())
}

pub async fn refresh(
    http: &TwitchHttp,
    account_id: Option<&str>,
    identity: &AccountIdentity,
    refresh_token: &str,
) -> Result<TokenSet> {
    let (status, body) = oauth(
        http,
        account_id,
        "token",
        &[
            ("client_id", &identity.client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ],
        &[],
        identity,
    )
    .await?;

    if status == StatusCode::OK {
        return parse_tokens(&body);
    }

    if status == StatusCode::BAD_REQUEST || status == StatusCode::UNAUTHORIZED {
        return Err(Error::Unauthorized);
    }

    Err(Error::Status(status))
}

// ! `400` is a token Twitch no longer knows: nothing is left to revoke.
pub async fn revoke(
    http: &TwitchHttp,
    account_id: Option<&str>,
    identity: &AccountIdentity,
    access_token: &str,
) -> Result<()> {
    let (status, _) = oauth(
        http,
        account_id,
        "revoke",
        &[("client_id", &identity.client_id), ("token", access_token)],
        &[StatusCode::BAD_REQUEST],
        identity,
    )
    .await?;

    if status.is_success() || status == StatusCode::BAD_REQUEST {
        Ok(())
    } else {
        Err(Error::Status(status))
    }
}
