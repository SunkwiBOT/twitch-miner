#[cfg(feature = "notify-rust")]
pub mod desktop;
mod discord;
pub mod images;
mod queue;
mod telegram;
mod webhook;

use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use reqwest::header::RETRY_AFTER;
use reqwest::{Response, StatusCode};

use crate::api::{NotificationTarget, NotificationTest, NotificationTestRequest};
use crate::config::{
    DiscordSettings, NotificationEvents, NotificationSettings, TelegramSettings, WebhookSettings,
};
use crate::error::{Error, Result};
use crate::events::{EventContext, EventKind, MinerEvent};
use crate::i18n;
use crate::requests::RequestLog;
use crate::util::{read_locked, write_locked};
use queue::Queues;

const TEST_PICTURE: (&str, &[u8]) = (
    "logo.png",
    include_bytes!("../../assets/notify-test/logo.png"),
);

const TEST_SCHEME: &str = "test://";

const CATEGORY_URL: &str = "https://www.twitch.tv/directory/category/";
const SEARCH_URL: &str = "https://www.twitch.tv/search?term=";

const TIMEOUT: Duration = Duration::from_secs(15);
// ! Under the interface's own request timeout (30 s).
const TEST_WAIT: Duration = Duration::from_secs(20);

pub(crate) struct Endpoints {
    pub discord: &'static [&'static str],
    pub telegram: &'static str,
}

const OFFICIAL: Endpoints = Endpoints {
    discord: &[
        "https://discord.com/api/webhooks/",
        "https://discordapp.com/api/webhooks/",
    ],
    telegram: "https://api.telegram.org",
};

#[derive(Debug, Clone)]
pub(crate) struct Notice {
    pub event: MinerEvent,
    pub language: &'static str,
    // ! Shown first in the body, bold where the channel can: the test's event, under its fixed title.
    pub lead: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Answer {
    pub status: StatusCode,
    pub retry_after: Option<Duration>,
    pub pause: Option<Duration>,
}

impl Answer {
    pub fn of(status: StatusCode) -> Self {
        Self {
            status,
            ..Self::default()
        }
    }
}

// ! A wait too long for a `Duration` stays "too long", never a panic.
pub(crate) fn seconds(text: &str) -> Option<Duration> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .map(|seconds| Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX))
}

pub(crate) fn retry_after_header(response: &Response) -> Option<Duration> {
    response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(seconds)
}

pub fn wanted(events: &NotificationEvents, kind: EventKind) -> bool {
    match kind {
        EventKind::DropClaimed | EventKind::CampaignFinished => events.drop_claimed,
        EventKind::DropProgress => events.drop_progress,
        EventKind::CampaignSetAside | EventKind::CampaignRetried => events.campaign_set_aside,
        EventKind::BonusClaimed => events.bonus_claimed,
        EventKind::PredictionPlaced => events.prediction_placed,
        EventKind::PredictionResult => events.prediction_result,
        EventKind::StreamOnline => events.stream_online,
        EventKind::StreamOffline => events.stream_offline,
        EventKind::RaidJoined => events.raid,
        EventKind::MomentClaimed => events.moment,
        EventKind::ChatMention => events.chat_mention,
        EventKind::SessionExpired => events.session_expired,
        // ! A drop that waits for the game account link needs the user, like an error.
        EventKind::Error | EventKind::DropUnlinked => events.errors,
        EventKind::UpdateAvailable | EventKind::VersionUpdated => events.update_available,
        EventKind::Info
        | EventKind::WatchStarted
        | EventKind::WatchStopped
        | EventKind::PointsEarned
        | EventKind::PointsSpent
        | EventKind::StreakRecovered
        | EventKind::GoalContributed
        | EventKind::LoginCompleted
        | EventKind::RewardRedeemed
        | EventKind::Paused
        | EventKind::Resumed => false,
    }
}

pub fn desktop_wanted(settings: &NotificationSettings, kind: EventKind) -> bool {
    match kind {
        EventKind::UpdateAvailable => settings.system_update,
        _ => settings.system && wanted(&settings.events, kind),
    }
}

pub(crate) struct Shared {
    client: reqwest::Client,
    settings: RwLock<NotificationSettings>,
    language: RwLock<String>,
    requests: RequestLog,
    endpoints: &'static Endpoints,
    queues: OnceLock<Queues>,
}

impl Shared {
    fn settings(&self) -> NotificationSettings {
        read_locked(&self.settings).clone()
    }

    pub(crate) fn enabled(&self, target: NotificationTarget) -> bool {
        let settings = read_locked(&self.settings);

        match target {
            NotificationTarget::Discord => {
                settings.discord.enabled && !settings.discord.webhook_url.trim().is_empty()
            }
            NotificationTarget::Telegram => {
                settings.telegram.enabled && !settings.telegram.bot_token.trim().is_empty()
            }
            NotificationTarget::Webhook => {
                settings.webhook.enabled && !settings.webhook.url.trim().is_empty()
            }
        }
    }

    pub(crate) async fn send(
        &self,
        target: NotificationTarget,
        notices: &[Notice],
    ) -> Result<Answer> {
        let settings = self.settings();

        match target {
            NotificationTarget::Discord => discord::send(self, &settings.discord, notices).await,
            NotificationTarget::Telegram => {
                telegram::send(self, &settings.telegram, &notices[0]).await
            }
            NotificationTarget::Webhook => {
                webhook::send(self, &settings.webhook, &notices[0]).await
            }
        }
    }
}

#[derive(Clone)]
pub struct Notifier {
    shared: Arc<Shared>,
}

impl Notifier {
    pub fn new(
        settings: NotificationSettings,
        language: &str,
        requests: RequestLog,
        install_kind: crate::api::InstallKind,
    ) -> Result<Self> {
        Self::with_endpoints(
            settings,
            language,
            requests,
            &OFFICIAL,
            &crate::user_agent(install_kind),
        )
    }

    pub(crate) fn with_endpoints(
        settings: NotificationSettings,
        language: &str,
        requests: RequestLog,
        endpoints: &'static Endpoints,
        agent: &str,
    ) -> Result<Self> {
        // ! A redirect would carry the message and its Authorization elsewhere: it is reported, not followed.
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(agent)
            .build()
            .map_err(|e| Error::Network(e.to_string()))?;

        Ok(Self {
            shared: Arc::new(Shared {
                client,
                settings: RwLock::new(settings),
                language: RwLock::new(language.to_owned()),
                requests,
                endpoints,
                queues: OnceLock::new(),
            }),
        })
    }

    pub fn update(&self, settings: NotificationSettings, language: &str) {
        *write_locked(&self.shared.settings) = settings;
        *write_locked(&self.shared.language) = language.to_owned();
    }

    fn language(&self) -> &'static str {
        i18n::resolve(&read_locked(&self.shared.language))
    }

    fn queues(&self) -> &Queues {
        self.shared
            .queues
            .get_or_init(|| Queues::start(&self.shared))
    }

    pub fn notify(&self, event: MinerEvent) {
        let wanted = wanted(&read_locked(&self.shared.settings).events, event.kind);

        if !wanted {
            return;
        }

        let language = self.language();
        let notice = Notice {
            event: redacted(localized(event, language)),
            language,
            lead: None,
        };
        let queues = self.queues();

        for target in queue::TARGETS {
            if self.shared.enabled(target) {
                queues.push(target, notice.clone());
            }
        }
    }

    // ! Cheap, no network: run before the rate-limit gate so a malformed
    // webhook URL, bot token or address does not cost a test slot.
    pub fn validate_adhoc(&self, request: &NotificationTestRequest) -> Result<()> {
        match request {
            NotificationTestRequest::Discord { webhook_url } => {
                discord::validate_webhook_url(&self.shared, webhook_url.trim())
            }
            NotificationTestRequest::Telegram { bot_token, .. } => {
                telegram::validate_bot_token(bot_token.trim())
            }
            NotificationTestRequest::Webhook { url, authorization } => {
                webhook::target(url).map(drop)?;
                webhook::authorization(authorization).map(drop)
            }
        }
    }

    // ! Bypasses the queue and the saved settings: a direct, single
    // round-trip with the values typed in the form, never persisted or
    // logged, so the button works before the section is even saved.
    pub async fn test_adhoc(&self, request: NotificationTestRequest) -> NotificationTest {
        let notice = sample_in(self.language());
        let target = request.target();
        let outcome = tokio::time::timeout(TEST_WAIT, self.send_adhoc(&request, &notice)).await;

        let problem = match outcome {
            Ok(Ok(())) => None,
            Ok(Err(error)) => {
                tracing::warn!(?target, "notification test failed: {error}");
                Some(error.code())
            }
            Err(_) => {
                let error =
                    Error::Notification(format!("{} did not answer in time", queue::name(target)));

                tracing::warn!(?target, "notification test failed: {error}");
                Some(error.code())
            }
        };

        NotificationTest { target, problem }
    }

    async fn send_adhoc(&self, request: &NotificationTestRequest, notice: &Notice) -> Result<()> {
        let target = request.target();
        let answer = match request {
            NotificationTestRequest::Discord { webhook_url } => {
                discord::send(
                    &self.shared,
                    &DiscordSettings {
                        enabled: true,
                        webhook_url: webhook_url.clone(),
                    },
                    std::slice::from_ref(notice),
                )
                .await?
            }
            NotificationTestRequest::Telegram { bot_token, chat_id } => {
                telegram::send(
                    &self.shared,
                    &TelegramSettings {
                        enabled: true,
                        bot_token: bot_token.clone(),
                        chat_id: chat_id.clone(),
                    },
                    notice,
                )
                .await?
            }
            NotificationTestRequest::Webhook { url, authorization } => {
                webhook::send(
                    &self.shared,
                    &WebhookSettings {
                        enabled: true,
                        url: url.clone(),
                        authorization: authorization.clone(),
                    },
                    notice,
                )
                .await?
            }
        };

        if answer.status.is_success() {
            Ok(())
        } else {
            Err(Error::Notification(format!(
                "{} answered {}",
                queue::name(target),
                answer.status.as_u16()
            )))
        }
    }

    pub fn shutdown(&self) {
        let Some(queues) = self.shared.queues.get() else {
            return;
        };

        let dropped = queues.shutdown();

        if dropped > 0 {
            tracing::warn!(
                "{dropped} {} dropped at shutdown",
                if dropped == 1 {
                    "notification"
                } else {
                    "notifications"
                }
            );
        }
    }
}

pub(crate) fn sample_in(language: &'static str) -> Notice {
    let name = |key: &str| i18n::text(language, key, &[]);
    let logo = format!("{TEST_SCHEME}{}", TEST_PICTURE.0);
    let event = MinerEvent::new(
        "",
        "miner",
        EventKind::DropClaimed,
        i18n::text(language, "notify_test_title", &[]),
    )
    .detail(i18n::text(language, "notify_test_detail", &[]))
    .context(EventContext {
        account_name: Some(name("notify_test_account")),
        account_avatar: Some(logo.clone()),
        channel_name: Some(name("notify_test_streamer")),
        avatar: Some(logo.clone()),
        campaign_name: Some(name("notify_test_campaign")),
        game: Some(name("notify_test_game")),
        art: Some(logo.clone()),
        drop_name: Some(name("notify_test_drop")),
        reward: Some(logo),
        ..EventContext::default()
    });

    Notice {
        lead: Some(i18n::event_text(language, &event)),
        event,
        language,
    }
}

pub fn localized(mut event: MinerEvent, language: &str) -> MinerEvent {
    event.title = i18n::event_text(language, &event);

    event
}

pub fn picture(context: &EventContext) -> Option<&str> {
    shown(context.reward.as_deref())
        .or_else(|| shown(context.avatar.as_deref()))
        .or_else(|| shown(context.art.as_deref()))
}

pub(crate) fn cdn(url: Option<&str>) -> Option<&str> {
    url.filter(|url| images::is_twitch_cdn(url))
}

pub(crate) fn shown(url: Option<&str>) -> Option<&str> {
    url.filter(|url| images::is_twitch_cdn(url) || test_picture(url).is_some())
}

pub(crate) fn test_picture(url: &str) -> Option<(&'static str, &'static [u8])> {
    (url.strip_prefix(TEST_SCHEME)? == TEST_PICTURE.0).then_some(TEST_PICTURE)
}

pub(crate) fn sent_by() -> String {
    format!("{} • v{}", crate::APP_NAME, crate::VERSION)
}

pub(crate) fn category_url(context: &EventContext) -> Option<String> {
    if context
        .art
        .as_deref()
        .is_some_and(|art| test_picture(art).is_some())
    {
        return None;
    }

    if let Some(slug) = context.game_slug.as_deref().filter(|slug| !slug.is_empty()) {
        return Some(format!("{CATEGORY_URL}{slug}"));
    }

    let game = context.game.as_deref().filter(|game| !game.is_empty())?;
    let slug = crate::util::game_slug(game);

    Some(if slug.is_empty() {
        let term: String = url::form_urlencoded::byte_serialize(game.as_bytes()).collect();

        format!("{SEARCH_URL}{term}")
    } else {
        format!("{CATEGORY_URL}{slug}")
    })
}

pub(crate) fn channel_url(context: &EventContext) -> Option<String> {
    let login = crate::util::normalize_login(context.channel.as_deref()?)?;

    Some(format!("https://www.twitch.tv/{login}"))
}

pub(crate) fn channel_name(context: &EventContext) -> Option<&str> {
    context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|name| !name.is_empty())
}

pub(crate) fn redacted(mut event: MinerEvent) -> MinerEvent {
    event.title = crate::logs::redact(&event.title).into_owned();
    event.detail = event
        .detail
        .as_deref()
        .map(|detail| crate::logs::redact(detail).into_owned());

    event
}

// ! Discord and Telegram count lengths in UTF-16 units.
pub(crate) fn clip(text: &str, max: usize) -> String {
    if text.encode_utf16().count() <= max {
        return text.to_owned();
    }

    let mut clipped = String::new();
    let mut used = 0;

    for ch in text.chars() {
        if used + ch.len_utf16() + 1 > max {
            break;
        }

        used += ch.len_utf16();
        clipped.push(ch);
    }

    clipped.push('…');

    clipped
}

pub(crate) fn color_for(kind: EventKind) -> u32 {
    match kind {
        EventKind::DropClaimed | EventKind::CampaignFinished => 0x9146ff,
        EventKind::BonusClaimed | EventKind::PointsEarned => 0x00f593,
        EventKind::PredictionPlaced | EventKind::ChatMention => 0x2b9bff,
        EventKind::PredictionResult | EventKind::DropUnlinked => 0xffb86b,
        EventKind::Error | EventKind::SessionExpired => 0xeb0400,
        EventKind::StreamOnline => 0x00f593,
        EventKind::StreamOffline => 0x53535f,
        _ => 0xadadb8,
    }
}

pub(crate) fn label_for(language: &str, kind: EventKind) -> String {
    i18n::kind_label(language, kind)
}

pub(crate) fn account_name(event: &MinerEvent) -> Option<&str> {
    event
        .context
        .account_name
        .as_deref()
        .or(Some(event.account_login.as_str()))
        .filter(|name| !name.is_empty())
}
