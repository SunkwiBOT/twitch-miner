use std::borrow::Cow;

use crate::api::{BeaconHost, ForwardedHeader};
use crate::config::FarmRowKind;
use crate::domain::StreakSave;
use crate::error::ErrorCode;
use crate::events::{EventContext, EventKind, LiveUpdate, MinerEvent, Notice, PauseReason};
use crate::scheduler::{PointsPause, PointsReason, QueueBlock};
use jiff::Timestamp;
use miner_kit::predictions::{BetResult, Skip};

pub(crate) enum Text {
    Plain(&'static str),
    Plural {
        input: &'static str,
        variants: &'static [(&'static str, &'static str)],
    },
}

include!(concat!(env!("OUT_DIR"), "/texts.rs"));

pub const AUTO: &str = "AUTO";
pub const FALLBACK: &str = "en";
const OTHER: &str = "*";

pub fn resolve(setting: &str) -> &'static str {
    if setting != AUTO {
        if let Some(tag) = known(setting) {
            return tag;
        }
    }

    sys_locale::get_locales()
        .find_map(|candidate| matched(&candidate))
        .unwrap_or(FALLBACK)
}

pub fn is_known(tag: &str) -> bool {
    known(tag).is_some()
}

fn known(tag: &str) -> Option<&'static str> {
    TEXTS
        .iter()
        .map(|(known, _)| *known)
        .find(|known| known.eq_ignore_ascii_case(tag))
}

// ! A browser's own `Accept-Language`, in its order of preference: the
// language of a page the server renders itself, before the dashboard loads.
pub fn from_accept_language(value: &str) -> &'static str {
    value
        .split(',')
        .filter_map(|part| part.split(';').next())
        .map(str::trim)
        .find_map(matched)
        .unwrap_or(FALLBACK)
}

// ! The server's admission refusals, the only ones a browser can meet while
// opening the dashboard itself: no page asset loads past the same refusal,
// so the server renders this text in a page of its own.
pub fn refusal_text(language: &str, code: ErrorCode) -> Option<String> {
    let key = match code {
        ErrorCode::HttpsRequired => "error_https_required",
        ErrorCode::ForwardedForRequired => "error_forwarded_for_required",
        ErrorCode::ProxyNotLocal => "error_proxy_not_local",
        ErrorCode::HostNotAllowed => "error_host_not_allowed",
        _ => return None,
    };

    Some(text(
        language,
        key,
        &[("forwardedForHeader", ForwardedHeader::For.name())],
    ))
}

fn matched(candidate: &str) -> Option<&'static str> {
    let lower = candidate
        .split(['.', '@'])
        .next()?
        .replace('_', "-")
        .to_ascii_lowercase();

    if lower.is_empty() || lower == "c" || lower == "posix" {
        return None;
    }

    if let Some(tag) = known(&lower) {
        return Some(tag);
    }

    if lower.starts_with("es") {
        return known(if lower.contains("es-es") {
            "es-ES"
        } else {
            "es-419"
        });
    }

    if lower.starts_with("pt") {
        return known(if lower.contains("br") {
            "pt-BR"
        } else {
            "pt-PT"
        });
    }

    if lower.starts_with("zh") {
        let traditional = ["tw", "hant", "hk"].iter().any(|part| lower.contains(part));

        return known(if traditional { "zh-TW" } else { "zh-CN" });
    }

    if lower.starts_with("no") || lower.starts_with("nn") {
        return known("nb");
    }

    known(lower.split('-').next()?)
}

fn lookup(language: &str, key: &str) -> Option<&'static Text> {
    TEXTS
        .iter()
        .find(|(tag, _)| *tag == language)?
        .1
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, text)| text)
}

// ! The categories of `Intl.PluralRules` for a whole number, the ones the
// dashboard picks its variant with.
fn plural_category(language: &str, count: i64) -> &'static str {
    let n = count.unsigned_abs();
    let (ten, hundred) = (n % 10, n % 100);
    let few = (2..=4).contains(&ten) && !(12..=14).contains(&hundred);

    match language {
        "zh-CN" | "zh-TW" | "ja" | "ko" | "th" | "vi" | "id" => "other",
        "ru" | "uk" if ten == 1 && hundred != 11 => "one",
        "ru" | "uk" | "pl" if few => "few",
        "ru" | "uk" => "many",
        "pl" if n == 1 => "one",
        "pl" => "many",
        "cs" if n == 1 => "one",
        "cs" if (2..=4).contains(&n) => "few",
        "ro" if n == 1 => "one",
        "ro" if n == 0 || (1..=19).contains(&hundred) => "few",
        "fr" | "pt-BR" if n <= 1 => "one",
        "fr" | "pt-BR" | "pt-PT" | "es-ES" | "es-419" | "it"
            if n != 0 && n.is_multiple_of(1_000_000) =>
        {
            "many"
        }
        _ if n == 1 => "one",
        _ => "other",
    }
}

// ! Mirrors the dashboard's own relative-time rule (minutes under an hour,
// then hours, then days), from the same `time_in_*` keys.
fn relative_in(language: &str, until: Timestamp, now: Timestamp) -> String {
    let seconds = until.duration_since(now).as_secs().max(0);
    let minutes = (seconds as f64 / 60.0).round() as i64;

    if minutes < 60 {
        return text(
            language,
            "time_in_minutes",
            &[("minutesCount", &minutes.to_string())],
        );
    }

    let hours = (seconds as f64 / 3600.0).round() as i64;

    if hours < 48 {
        return text(
            language,
            "time_in_hours",
            &[("hoursCount", &hours.to_string())],
        );
    }

    let days = (seconds as f64 / 86400.0).round() as i64;

    text(
        language,
        "time_in_days",
        &[("daysCount", &days.to_string())],
    )
}

fn pattern(language: &str, text: &'static Text, args: &[(&str, &str)]) -> &'static str {
    match text {
        Text::Plain(text) => text,
        Text::Plural { input, variants } => {
            let category = args
                .iter()
                .find(|(name, _)| name == input)
                .and_then(|(_, value)| value.parse::<i64>().ok())
                .map_or(OTHER, |count| plural_category(language, count));
            let variant = |wanted: &str| {
                variants
                    .iter()
                    .find(|(category, _)| *category == wanted)
                    .map(|(_, text)| *text)
            };

            variant(category)
                .or_else(|| variant(OTHER))
                .unwrap_or_default()
        }
    }
}

// ! One pass: a value is never read as a placeholder.
pub fn text(language: &str, key: &str, args: &[(&str, &str)]) -> String {
    let template = lookup(language, key)
        .map(|text| pattern(language, text, args))
        .or_else(|| lookup(FALLBACK, key).map(|text| pattern(FALLBACK, text, args)))
        .unwrap_or(key);
    let mut out = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let value = after.find('}').and_then(|close| {
            let name = &after[..close];
            args.iter()
                .find(|(arg, _)| *arg == name)
                .map(|(_, value)| (*value, close))
        });

        match value {
            Some((value, close)) => {
                out.push_str(value);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }

    out.push_str(rest);

    out
}

fn group_separator(language: &str) -> &'static str {
    match language {
        "fr" => "\u{202f}",
        "pt-PT" | "cs" | "pl" | "ru" | "uk" | "bg" | "hu" | "sv" | "nb" | "fi" => "\u{a0}",
        "de" | "nl" | "it" | "es-ES" | "pt-BR" | "id" | "tr" | "el" | "ro" | "da" | "vi" => ".",
        _ => ",",
    }
}

// ! « 1,85 », two digits after the point as the dashboard writes them.
pub fn odds(language: &str, value: f64) -> String {
    let hundredths = (value * 100.0).round() as i64;
    let point = match group_separator(language) {
        "," => ".",
        _ => ",",
    };

    format!(
        "{}{point}{:02}",
        number(language, hundredths / 100),
        hundredths % 100
    )
}

pub fn number(language: &str, value: i64) -> String {
    let separator = group_separator(language);

    // ! "1500", not "1 500": these languages group from five digits.
    let min_grouped = match language {
        "es-ES" | "pt-PT" | "it" | "pl" | "hu" | "bg" => 5,
        _ => 4,
    };

    let minus = match language {
        "sv" | "nb" | "fi" => "\u{2212}",
        _ => "-",
    };

    let digits = value.unsigned_abs().to_string();
    let grouped = digits.len() >= min_grouped;
    let mut out = String::new();

    if value < 0 {
        out.push_str(minus);
    }

    for (index, digit) in digits.chars().enumerate() {
        if grouped && index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push_str(separator);
        }

        out.push(digit);
    }

    out
}

pub fn kind_label(language: &str, kind: EventKind) -> String {
    let key = match kind {
        EventKind::Info => "event_kind_info",
        EventKind::Error => "event_kind_error",
        EventKind::WatchStarted => "event_kind_watch_started",
        EventKind::WatchStopped => "event_kind_watch_stopped",
        EventKind::DropProgress => "event_kind_drop_progress",
        EventKind::DropClaimed => "event_kind_drop_claimed",
        EventKind::CampaignFinished => "event_kind_campaign_finished",
        EventKind::DropReady => "event_kind_drop_ready",
        EventKind::CampaignReady => "event_kind_campaign_ready",
        EventKind::CampaignSetAside => "event_kind_campaign_set_aside",
        EventKind::CampaignRetried => "event_kind_campaign_retried",
        EventKind::PointsEarned => "event_kind_points_earned",
        EventKind::PointsSpent => "event_kind_points_spent",
        EventKind::BonusClaimed => "event_kind_bonus_claimed",
        EventKind::PredictionPlaced => "event_kind_prediction_placed",
        EventKind::PredictionSkipped => "event_kind_prediction_skipped",
        EventKind::PredictionResult => "event_kind_prediction_result",
        EventKind::BettingStopped => "event_kind_betting_stopped",
        EventKind::StreamOnline => "event_kind_stream_online",
        EventKind::StreamOffline => "event_kind_stream_offline",
        EventKind::RaidJoined => "event_kind_raid_joined",
        EventKind::MomentClaimed => "event_kind_moment_claimed",
        EventKind::StreakRecovered => "event_kind_streak_recovered",
        EventKind::GoalContributed => "event_kind_goal_contributed",
        EventKind::ChatMention => "event_kind_chat_mention",
        EventKind::SessionExpired => "event_kind_session_expired",
        EventKind::LoginCompleted => "event_kind_login_completed",
        EventKind::LoginRefreshed => "event_kind_login_refreshed",
        EventKind::UpdateAvailable => "event_kind_update_available",
        EventKind::VersionUpdated => "event_kind_version_updated",
        EventKind::RewardRedeemed => "event_kind_reward_redeemed",
        EventKind::Paused => "event_kind_paused",
        EventKind::Resumed => "event_kind_resumed",
        EventKind::MilestoneReached => "event_kind_milestone_reached",
        EventKind::OwnedCampaignUnfinishable => "event_kind_owned_unfinishable",
        EventKind::DropUnlinked => "event_kind_drop_unlinked",
        EventKind::CampaignUnlinked => "event_kind_campaign_unlinked",
        EventKind::SupportRedeemed => "event_kind_support_redeemed",
        EventKind::SupportRedeemRefused => "event_kind_support_redeem_refused",
        EventKind::SteamLinkGone => "event_kind_steam_link_gone",
        EventKind::SteamLinkTaken => "event_kind_steam_link_taken",
        EventKind::CreatorBadgeObtained => "event_kind_creator_badge_obtained",
        EventKind::CreatorBadgeReady => "event_kind_creator_badge_ready",
        EventKind::CreatorBadgeLost => "event_kind_creator_badge_lost",
    };

    text(language, key, &[])
}

// ! A `CampaignUnlinked`'s sentences, its Journal line's then its notice's, by the row that makes
// the campaign the user's own.
fn campaign_unlinked_keys(row: Option<FarmRowKind>) -> Option<(&'static str, &'static str)> {
    match row? {
        FarmRowKind::PriorityCategories => Some((
            "ev_campaign_unlinked_priority_game",
            "ev_notice_campaign_unlinked_priority",
        )),
        FarmRowKind::SteamGames => Some((
            "ev_campaign_unlinked_steam_game",
            "ev_notice_campaign_unlinked_steam",
        )),
        _ => None,
    }
}

fn watch_points_key(reason: PointsReason) -> &'static str {
    match reason {
        PointsReason::StreakBonus => "ev_watch_points_streak_bonus",
        PointsReason::StreakAtRisk => "ev_watch_points_streak_at_risk",
        PointsReason::Goal => "ev_watch_points_goal",
        PointsReason::Subscribed => "ev_watch_points_subscribed",
        PointsReason::Balance => "ev_watch_points_balance",
        PointsReason::ListOrder => "ev_watch_points_list_order",
        PointsReason::MilestoneReached => "ev_watch_points_milestone_reached",
        PointsReason::Followed => "ev_watch_points_followed",
        PointsReason::Support => "ev_watch_points_support",
        PointsReason::DailyWatch => "ev_watch_points_daily_watch",
    }
}

fn no_bet_reason(language: &str, skip: Skip, context: &EventContext) -> Option<String> {
    let count = |value: i64| number(language, value);
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));
    let minimum = context.required.map(|minimum| count(i64::from(minimum)));

    match skip {
        Skip::PredictionsOff => say("ev_no_bet_predictions_off", &[]),
        Skip::Paused => say("ev_no_bet_paused", &[]),
        Skip::NotEnoughPoints => say(
            "ev_no_bet_not_enough_points",
            &[
                ("balance", &count(context.balance?)),
                ("minimum", &minimum?),
            ],
        ),
        Skip::TooFewBettors => say(
            "ev_no_bet_too_few_bettors",
            &[
                ("bettors", &count(i64::from(context.count?))),
                ("minimum", &minimum?),
            ],
        ),
        Skip::NoOutcome => say("ev_no_bet_no_outcome", &[]),
        Skip::Filtered => say("ev_no_bet_filtered", &[]),
        Skip::StakeTooSmall => say("ev_no_bet_stake_too_small", &[("minimum", &minimum?)]),
        Skip::ClosedBeforeBetTime => say("ev_no_bet_closed_before_bet_time", &[]),
        Skip::BetRefused => say("ev_no_bet_bet_refused", &[]),
        Skip::BetFailed => None,
        Skip::Excluded => say("ev_no_bet_excluded", &[]),
        Skip::TitleFiltered => say("ev_no_bet_title_filtered", &[]),
        Skip::OutcomeNotFound => say("ev_no_bet_outcome_not_found", &[]),
        Skip::OutcomeAmbiguous => say("ev_no_bet_outcome_ambiguous", &[]),
        Skip::NoRule => say("ev_no_bet_no_rule", &[]),
        Skip::RuleNotDrawn => say("ev_no_bet_rule_not_drawn", &[]),
        Skip::OddsTooLow => say("ev_no_bet_odds_too_low", &[]),
        Skip::LossLimit => say("ev_no_bet_loss_limit", &[]),
        Skip::LossCountUnread => say("ev_no_bet_loss_count_unread", &[]),
        Skip::NothingToWin => say("ev_no_bet_nothing_to_win", &[]),
    }
}

// ! The label of an event, its kind's but for the reminder of Drops still to claim.
pub fn event_label(language: &str, event: &MinerEvent) -> String {
    if event.kind == EventKind::DropReady && event.context.reminder == Some(true) {
        text(language, "event_kind_drop_ready_reminder", &[])
    } else {
        kind_label(language, event.kind)
    }
}

// ! Drops ready to claim, or their reminder: the only one by its name, several by their count and
// the campaign they share, if any.
fn ready_line(language: &str, event: &MinerEvent) -> Option<String> {
    let context = &event.context;
    let drops = number(language, i64::from(context.count.unwrap_or(1)));
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));

    if context.reminder == Some(true) {
        let time = relative_in(language, context.ends_at?, event.at);

        return match context.drop_name.as_deref() {
            Some(drop) => say("ev_drop_ready_reminder", &[("drop", drop), ("time", &time)]),
            None => say(
                "ev_drops_ready_reminder",
                &[("drops", &drops), ("time", &time)],
            ),
        };
    }

    match (
        context.drop_name.as_deref(),
        context.campaign_name.as_deref(),
    ) {
        (Some(drop), Some(campaign)) => {
            say("ev_drop_ready", &[("drop", drop), ("campaign", campaign)])
        }
        (None, Some(campaign)) => say(
            if event.kind == EventKind::CampaignReady {
                "ev_campaign_ready"
            } else {
                "ev_drops_ready"
            },
            &[("drops", &drops), ("campaign", campaign)],
        ),
        _ => say("ev_drops_ready_many", &[("drops", &drops)]),
    }
}

fn ready_notice(language: &str, event: &MinerEvent, account: &str) -> Option<String> {
    let context = &event.context;
    let drops = number(language, i64::from(context.count.unwrap_or(1)));
    let say = |key: &str, args: &[(&str, &str)]| {
        let mut all = vec![("account", account)];

        all.extend_from_slice(args);

        Some(text(language, key, &all))
    };

    if context.reminder == Some(true) {
        let time = relative_in(language, context.ends_at?, event.at);

        return match context.drop_name.as_deref() {
            Some(drop) => say(
                "ev_notice_drop_ready_reminder",
                &[("drop", drop), ("time", &time)],
            ),
            None => say(
                "ev_notice_drops_ready_reminder",
                &[("drops", &drops), ("time", &time)],
            ),
        };
    }

    match (
        context.drop_name.as_deref(),
        context.campaign_name.as_deref(),
        context.category.as_deref(),
    ) {
        (Some(drop), Some(campaign), Some(game)) => say(
            "ev_notice_drop_ready",
            &[("drop", drop), ("campaign", campaign), ("game", game)],
        ),
        (None, Some(campaign), _) => say(
            if event.kind == EventKind::CampaignReady {
                "ev_notice_campaign_ready"
            } else {
                "ev_notice_drops_ready"
            },
            &[("drops", &drops), ("campaign", campaign)],
        ),
        _ => say("ev_notice_drops_ready_many", &[("drops", &drops)]),
    }
}

// ! A channel's own badge shows in no other chat: its name, or its event's, never stands without
// that in a sentence, but in the one of a badge obtained, which says it itself.
fn named<'a>(language: &str, event: &MinerEvent, name: Option<&'a str>) -> Option<Cow<'a, str>> {
    let context = &event.context;
    let channel = context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|_| {
            context.creator_badge == Some(true) && event.kind != EventKind::CreatorBadgeObtained
        });

    match (name, channel) {
        (Some(name), Some(channel)) => Some(Cow::Owned(text(
            language,
            "ev_creator_badge_named",
            &[("name", name), ("channel", channel)],
        ))),
        (name, _) => name.map(Cow::Borrowed),
    }
}

pub fn event_text(language: &str, event: &MinerEvent) -> String {
    let context = &event.context;
    let drop = named(language, event, context.drop_name.as_deref());
    let campaign = named(language, event, context.campaign_name.as_deref());
    let badge = named(language, event, context.badge.as_deref());
    let (drop, campaign, badge) = (drop.as_deref(), campaign.as_deref(), badge.as_deref());
    let channel = context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|name| !name.is_empty());
    let count = |value: i64| number(language, value);
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));

    let sentence = match event.kind {
        EventKind::WatchStarted => match (channel, campaign, context.watch_reason) {
            (Some(channel), Some(campaign), _) => say(
                "ev_watch_drop",
                &[("channel", channel), ("campaign", campaign)],
            ),
            (Some(channel), None, Some(reason)) => {
                say(watch_points_key(reason), &[("channel", channel)])
            }
            _ => None,
        },
        EventKind::WatchStopped => {
            channel.and_then(|channel| say("ev_watch_stopped", &[("channel", channel)]))
        }
        EventKind::DropClaimed => match (drop, campaign) {
            (Some(drop), Some(campaign)) => {
                say("ev_drop_claimed", &[("drop", drop), ("campaign", campaign)])
            }
            _ => None,
        },
        EventKind::DropReady | EventKind::CampaignReady => ready_line(language, event),
        EventKind::CampaignFinished => {
            campaign.and_then(|campaign| say("ev_campaign_finished", &[("campaign", campaign)]))
        }
        EventKind::DropProgress => match (drop, context.current, context.required) {
            (Some(drop), Some(current), Some(required)) => say(
                "ev_drop_progress",
                &[
                    ("drop", drop),
                    ("current", &count(i64::from(current))),
                    ("required", &count(i64::from(required))),
                ],
            ),
            (None, Some(current), Some(required)) => say(
                "ev_drop_progress_unknown",
                &[
                    ("current", &count(i64::from(current))),
                    ("required", &count(i64::from(required))),
                ],
            ),
            _ => None,
        },
        EventKind::BonusClaimed => {
            channel.and_then(|channel| say("ev_bonus", &[("channel", channel)]))
        }
        EventKind::PointsEarned => match (channel, context.earned) {
            (Some(channel), Some(earned)) => say(
                "ev_points",
                &[
                    ("channel", channel),
                    ("points", &count(earned)),
                    ("count", &earned.to_string()),
                ],
            ),
            _ => None,
        },
        EventKind::PointsSpent => match (channel, context.spent, context.balance) {
            (Some(channel), Some(spent), _) => say(
                "ev_points_spent",
                &[
                    ("channel", channel),
                    ("points", &count(spent)),
                    ("count", &spent.to_string()),
                ],
            ),
            (Some(channel), None, Some(balance)) => say(
                "ev_points_spent_balance",
                &[("channel", channel), ("balance", &count(balance))],
            ),
            _ => None,
        },
        EventKind::StreamOnline => {
            channel.and_then(|channel| say("ev_online", &[("channel", channel)]))
        }
        EventKind::StreamOffline => {
            channel.and_then(|channel| say("ev_offline", &[("channel", channel)]))
        }
        EventKind::RaidJoined => {
            channel.and_then(|channel| say("ev_raid", &[("channel", channel)]))
        }
        EventKind::MomentClaimed => {
            channel.and_then(|channel| say("ev_moment", &[("channel", channel)]))
        }
        EventKind::PredictionPlaced => match (channel, context.points) {
            (Some(channel), Some(points)) => say(
                "ev_bet_placed",
                &[
                    ("channel", channel),
                    ("points", &count(points)),
                    ("count", &points.to_string()),
                    ("outcome", context.outcome.as_deref().unwrap_or_default()),
                ],
            ),
            _ => None,
        },
        EventKind::BettingStopped => match (channel, context.points) {
            (Some(channel), Some(lost)) => say(
                "ev_betting_stopped",
                &[
                    ("channel", channel),
                    ("points", &count(lost)),
                    ("count", &lost.to_string()),
                ],
            ),
            _ => None,
        },
        EventKind::PredictionSkipped => match (channel, context.skip) {
            (Some(channel), Some(skip)) => no_bet_reason(language, skip, context)
                .and_then(|reason| say("ev_no_bet", &[("channel", channel), ("reason", &reason)])),
            _ => None,
        },
        EventKind::PredictionResult => match context.bet_result {
            Some(BetResult::Win) => {
                let won = context.points_won.unwrap_or_default();

                say(
                    "ev_bet_won",
                    &[("points", &count(won)), ("count", &won.to_string())],
                )
            }
            Some(BetResult::Lose) => {
                let lost = context.staked.unwrap_or_default();

                say(
                    "ev_bet_lost",
                    &[("points", &count(lost)), ("count", &lost.to_string())],
                )
            }
            Some(BetResult::Refund) => say("ev_bet_refund", &[]),
            None => context
                .staked
                .and_then(|staked| say("ev_bet_unanswered_short", &[("points", &count(staked))])),
        },
        EventKind::LoginCompleted | EventKind::LoginRefreshed => {
            let key = if event.kind == EventKind::LoginRefreshed {
                "ev_login_refreshed"
            } else {
                "ev_login"
            };

            say(key, &[("login", event.account_label())])
        }
        EventKind::SessionExpired => say("ev_session_expired", &[]),
        EventKind::UpdateAvailable => context
            .version
            .as_deref()
            .and_then(|version| say("ev_update_available", &[("version", version)])),
        EventKind::VersionUpdated => match (
            context.version.as_deref(),
            context.previous_version.as_deref(),
        ) {
            (Some(version), Some(previous)) => say(
                "ev_version_updated",
                &[("version", version), ("previous", previous)],
            ),
            _ => None,
        },
        EventKind::StreakRecovered => channel.and_then(|channel| {
            let key = match context.streak_save {
                Some(StreakSave::Clip) => "ev_streak_saved_clip",
                Some(StreakSave::Replay) => "ev_streak_saved_replay",
                _ => "ev_streak_recovered",
            };

            say(
                key,
                &[
                    ("channel", channel),
                    ("streak", &count(i64::from(context.count.unwrap_or(0)))),
                ],
            )
        }),
        EventKind::OwnedCampaignUnfinishable => match (campaign, context.category.as_deref()) {
            (Some(campaign), Some(game)) => say(
                "ev_owned_unfinishable_game",
                &[("campaign", campaign), ("game", game)],
            ),
            _ => None,
        },
        EventKind::DropUnlinked => match (drop, campaign) {
            (Some(drop), Some(campaign)) => say(
                "ev_drop_unlinked",
                &[("drop", drop), ("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::CampaignUnlinked => match (
            campaign,
            context.category.as_deref(),
            campaign_unlinked_keys(context.farm_row),
        ) {
            (Some(campaign), Some(game), Some((key, _))) => {
                say(key, &[("campaign", campaign), ("game", game)])
            }
            _ => None,
        },
        EventKind::MilestoneReached => match (channel, context.points, context.count) {
            (Some(channel), Some(points), _) => say(
                "ev_milestone_points",
                &[("channel", channel), ("points", &count(points))],
            ),
            (Some(channel), None, Some(streak)) => say(
                "ev_milestone_streak",
                &[("channel", channel), ("streak", &count(i64::from(streak)))],
            ),
            _ => None,
        },
        EventKind::GoalContributed => match (channel, context.points) {
            (Some(channel), Some(points)) => say(
                "ev_goal_contributed",
                &[
                    ("channel", channel),
                    ("points", &count(points)),
                    ("count", &points.to_string()),
                    ("goal", context.goal.as_deref().unwrap_or_default()),
                ],
            ),
            _ => None,
        },
        EventKind::SupportRedeemed => context.points.and_then(|points| {
            say(
                "ev_support_redeemed",
                &[
                    ("points", &count(points)),
                    ("count", &points.to_string()),
                    (
                        "reward",
                        context.reward_title.as_deref().unwrap_or_default(),
                    ),
                ],
            )
        }),
        EventKind::SupportRedeemRefused => say(
            "ev_support_redeem_refused",
            &[
                (
                    "reward",
                    context.reward_title.as_deref().unwrap_or_default(),
                ),
                (
                    "code",
                    context
                        .refusals
                        .as_ref()
                        .and_then(|codes| codes.first())
                        .map(String::as_str)
                        .unwrap_or_default(),
                ),
            ],
        ),
        EventKind::SteamLinkGone => context
            .steam_account
            .as_deref()
            .and_then(|steam| say("ev_steam_link_gone", &[("steam", steam)])),
        EventKind::SteamLinkTaken => context
            .steam_account
            .as_deref()
            .and_then(|steam| say("ev_steam_link_taken", &[("steam", steam)])),
        EventKind::ChatMention => match (channel, context.chatter.as_deref()) {
            (Some(channel), Some(chatter)) => say(
                "ev_chat_mention",
                &[("channel", channel), ("chatter", chatter)],
            ),
            _ => None,
        },
        EventKind::CreatorBadgeObtained => match (channel, badge) {
            (Some(channel), Some(badge)) => say(
                "ev_creator_badge_obtained",
                &[("channel", channel), ("badge", badge)],
            ),
            _ => None,
        },
        EventKind::CreatorBadgeReady => match (badge, context.reminder) {
            (Some(badge), Some(true)) => context.ends_at.and_then(|end| {
                let time = relative_in(language, end, event.at);

                say(
                    "ev_drop_ready_reminder",
                    &[("drop", badge), ("time", &time)],
                )
            }),
            (Some(badge), _) => say("ev_creator_badge_ready", &[("badge", badge)]),
            _ => None,
        },
        EventKind::CreatorBadgeLost => {
            match (channel, badge, context.current.zip(context.required)) {
                (Some(channel), Some(badge), Some((current, required))) if current < required => {
                    say(
                        "ev_creator_badge_lost",
                        &[
                            ("channel", channel),
                            ("badge", badge),
                            ("current", &count(i64::from(current))),
                            ("required", &count(i64::from(required))),
                        ],
                    )
                }
                (Some(channel), Some(badge), _) => say(
                    "ev_creator_badge_unclaimed",
                    &[("channel", channel), ("badge", badge)],
                ),
                _ => None,
            }
        }
        EventKind::Error => match (context.notice, context.error_code) {
            (Some(notice), _) => notice_sentence(language, notice, event),
            (None, Some(ErrorCode::BeaconBlocked)) => say(
                "error_beacon_blocked",
                &[
                    ("beaconHost", BeaconHost::Spade.name()),
                    ("beaconScienceHost", BeaconHost::SpadeScience.name()),
                    ("beaconScienceEdgeHost", BeaconHost::ScienceEdge.name()),
                ],
            ),
            (None, Some(ErrorCode::BeaconUnreachable)) => say(
                "error_beacon_unreachable",
                &[("beaconHost", BeaconHost::Spade.name())],
            ),
            (None, Some(ErrorCode::VideoUnavailable)) => say("error_video_unavailable", &[]),
            (None, Some(ErrorCode::IntegrityCheckFailed)) => {
                say("error_integrity_check_failed", &[])
            }
            _ => match (drop, context.status.as_deref(), &context.drop_id) {
                (Some(drop), Some(status), Some(_)) => {
                    say("ev_claim_refused", &[("drop", drop), ("status", status)])
                }
                _ => None,
            },
        },
        EventKind::CampaignSetAside => {
            match (campaign, context.required, context.set_aside_until) {
                (Some(campaign), Some(minutes), Some(until)) => say(
                    "ev_campaign_set_aside",
                    &[
                        ("campaign", campaign),
                        ("minutes", &count(i64::from(minutes))),
                        ("retryTime", &relative_in(language, until, event.at)),
                    ],
                ),
                _ => None,
            }
        }
        EventKind::CampaignRetried => {
            campaign.and_then(|campaign| say("ev_campaign_retried", &[("campaign", campaign)]))
        }
        EventKind::Paused => match (context.pause_reason, context.pause_until) {
            (Some(PauseReason::QuietWindow), _) => say("ev_paused_quiet_window", &[]),
            (Some(PauseReason::UnreadableProxy), _) => say("ev_paused_unreadable_proxy", &[]),
            (_, Some(until)) => say(
                "ev_paused_scheduled",
                &[("resumeTime", &relative_in(language, until, event.at))],
            ),
            _ => say("ev_paused", &[]),
        },
        EventKind::Resumed => say("ev_resumed", &[]),
        EventKind::Info => match (context.notice, campaign, context.queue_block) {
            (Some(notice), _, _) => notice_sentence(language, notice, event),
            (None, Some(campaign), Some(block)) => {
                passed_over_line(language, block, campaign, channel, context)
            }
            (None, Some(campaign), None) if context.points_pause == Some(PointsPause::Excluded) => {
                channel.and_then(|channel| {
                    say(
                        "ev_points_paused_excluded",
                        &[("channel", channel), ("campaign", campaign)],
                    )
                })
            }
            (None, None, None) if context.points_pause == Some(PointsPause::PointsOff) => {
                channel.and_then(|channel| say("ev_points_paused_off", &[("channel", channel)]))
            }
            (None, None, None) if context.points_pause == Some(PointsPause::StreakOnly) => {
                channel.and_then(|channel| say("ev_points_paused_streak", &[("channel", channel)]))
            }
            (None, None, None) => match (
                channel,
                context.count,
                context.streak_save.and_then(streak_unsaved_key),
            ) {
                (Some(channel), Some(streak), Some(key)) => say(
                    "ev_streak_unsaved",
                    &[
                        ("channel", channel),
                        ("streak", &count(i64::from(streak))),
                        ("reason", &text(language, key, &[]).replace("**", "")),
                    ],
                ),
                _ => None,
            },
            _ => None,
        },
        EventKind::RewardRedeemed => None,
    };

    sentence.unwrap_or_else(|| event.title.clone())
}

// ! What keeps a streak from being saved, for the states the journal tells.
fn streak_unsaved_key(save: StreakSave) -> Option<&'static str> {
    match save {
        StreakSave::NoPlace => Some("streak_save_no_place"),
        StreakSave::NoRecording => Some("streak_save_no_recording"),
        StreakSave::ReplayTooShort => Some("streak_save_replay_too_short"),
        StreakSave::SubscribersOnly => Some("streak_save_subscribers_only"),
        StreakSave::NoTime => Some("streak_save_no_time"),
        StreakSave::StillMissed => Some("streak_save_still_missed"),
        StreakSave::Unreachable => Some("streak_save_unreachable"),
        StreakSave::Clip
        | StreakSave::Replay
        | StreakSave::Off
        | StreakSave::TooShort
        | StreakSave::Excluded
        | StreakSave::WaitingPlace => None,
    }
}

// ! A channel's own event has that channel alone, on any category: it only waits for its stream.
fn passed_over_line(
    language: &str,
    block: QueueBlock,
    campaign: &str,
    channel: Option<&str>,
    context: &EventContext,
) -> Option<String> {
    let own_channel = channel.filter(|_| context.creator_badge == Some(true));
    let key = match (block, own_channel) {
        (QueueBlock::NoLiveChannel, Some(_)) => "ev_creator_event_offline",
        (QueueBlock::NoLiveChannel, None) => "ev_campaign_no_live_channel",
        (QueueBlock::NotOffered, _) => "ev_campaign_not_offered",
        (QueueBlock::ExcludedChannels, _) => "ev_campaign_channels_excluded",
        (QueueBlock::OneCampaignAtATime, _) => "ev_campaign_waiting",
        (QueueBlock::RescueFirst, _) => "ev_campaign_rescue_first",
        (QueueBlock::DropsHeld, _) => "ev_campaign_drops_held",
        (QueueBlock::SetAside | QueueBlock::SinglePointsPriority | QueueBlock::OffersUnread, _) => {
            return None
        }
    };

    Some(text(
        language,
        key,
        &[
            ("campaign", campaign),
            ("channel", own_channel.unwrap_or_default()),
        ],
    ))
}

// ! None when the event lacks what its sentence names: the event's own title is told instead.
fn notice_sentence(language: &str, notice: Notice, event: &MinerEvent) -> Option<String> {
    let context = &event.context;
    let channel = context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|name| !name.is_empty());
    let drop = named(language, event, context.drop_name.as_deref());
    let drop = drop.as_deref();
    let count = |value: i64| number(language, value);
    let say = |key: &str, args: &[(&str, &str)]| Some(text(language, key, args));

    match notice {
        Notice::SessionValidAgain => say("ev_session_valid_again", &[]),
        Notice::SessionRenewed => say("ev_session_renewed", &[]),
        Notice::LiveUpdatesFallback => context.required.and_then(|minutes| {
            say(
                "ev_live_updates_fallback",
                &[("minutes", &count(i64::from(minutes)))],
            )
        }),
        Notice::LiveUpdatesBack => say("ev_live_updates_back", &[]),
        Notice::LiveUpdatesRefused => context.live_update.and_then(|update| {
            let update = match update {
                LiveUpdate::Starts => "live_update_starts",
                LiveUpdate::Raids => "event_kind_raid_joined",
                LiveUpdate::Moments => "event_kind_moment_claimed",
                LiveUpdate::Predictions => "live_update_predictions",
                LiveUpdate::Points => "overview_place_points",
                LiveUpdate::Drops => "nav_kind_drops",
                LiveUpdate::Streaks => "event_kind_streak_recovered",
            };

            say(
                "ev_live_updates_refused",
                &[
                    ("update", &text(language, update, &[])),
                    ("code", context.refusals.as_ref()?.first()?),
                ],
            )
        }),
        Notice::LiveConnectionRefused => say("ev_live_connection_refused", &[]),
        Notice::ChannelRenamed => {
            channel
                .zip(context.previous_channel.as_deref())
                .and_then(|(channel, previous)| {
                    say(
                        "ev_channel_renamed",
                        &[("previous", previous), ("channel", channel)],
                    )
                })
        }
        Notice::ChannelGone => {
            channel.and_then(|channel| say("ev_channel_gone", &[("channel", channel)]))
        }
        Notice::ChannelBanned => {
            channel.and_then(|channel| say("ev_channel_banned", &[("channel", channel)]))
        }
        Notice::ChannelTimedOut => match (channel, context.required) {
            (Some(channel), Some(minutes)) => say(
                "ev_channel_timed_out",
                &[
                    ("channel", channel),
                    ("minutes", &count(i64::from(minutes))),
                ],
            ),
            _ => None,
        },
        Notice::GoalResumed => match (channel, context.balance, context.points) {
            (Some(channel), Some(balance), Some(goal)) => say(
                "ev_goal_resumed",
                &[
                    ("channel", channel),
                    ("balance", &count(balance)),
                    ("goal", &count(goal)),
                ],
            ),
            _ => None,
        },
        Notice::DropAlreadyClaimed => {
            drop.and_then(|drop| say("ev_drop_already_claimed", &[("drop", drop)]))
        }
        Notice::ClaimNeedsLink => match (drop, context.status.as_deref()) {
            (Some(drop), Some(status)) => {
                say("ev_claim_needs_link", &[("drop", drop), ("status", status)])
            }
            _ => None,
        },
        Notice::ClaimNotInInventory => {
            drop.and_then(|drop| say("ev_claim_not_in_inventory", &[("drop", drop)]))
        }
        Notice::BetFailed => {
            channel.and_then(|channel| say("ev_bet_failed", &[("channel", channel)]))
        }
        Notice::BetTermsNotAccepted => say("ev_bet_terms_not_accepted", &[]),
        Notice::BetRegionLocked => say("ev_bet_region_locked", &[]),
        Notice::RevokeUnconfirmed => say(
            "ev_revoke_unconfirmed",
            &[("login", event.account_login.as_str())],
        ),
        Notice::DropsWatchedElsewhere => {
            channel.and_then(|channel| say("ev_drops_watched_elsewhere", &[("channel", channel)]))
        }
        Notice::DropsWatchedElsewhereEnded => say("ev_drops_watched_elsewhere_ended", &[]),
        Notice::ClockSkew => context
            .required
            .and_then(|minutes| say("ev_clock_skew", &[("minutes", &count(i64::from(minutes)))])),
        Notice::KeepAwakeRefused => say("ev_keep_awake_refused", &[]),
        Notice::CreatorEventUnsettled => {
            let badge = named(language, event, context.badge.as_deref());

            channel.zip(badge.as_deref()).and_then(|(channel, badge)| {
                say(
                    "ev_creator_event_unsettled",
                    &[("channel", channel), ("badge", badge)],
                )
            })
        }
    }
}

// ! An event as its notification tells it, in the words of its toast (`ev_notice_*`): one
// sentence led by the account it is about. `channel` stands for the channel's name where the
// line links it itself. None when the event lacks what its sentence names.
pub fn notice_text(language: &str, event: &MinerEvent, channel: Option<&str>) -> Option<String> {
    let context = &event.context;
    let drop = named(language, event, context.drop_name.as_deref());
    let campaign = named(language, event, context.campaign_name.as_deref());
    let badge = named(language, event, context.badge.as_deref());
    let (drop, campaign, badge) = (drop.as_deref(), campaign.as_deref(), badge.as_deref());
    let account = event.account_label();
    let channel = channel.or_else(|| {
        context
            .channel_name
            .as_deref()
            .or(context.channel.as_deref())
            .filter(|name| !name.is_empty())
    });
    let game = context.category.as_deref().filter(|game| !game.is_empty());
    let count = |value: i64| number(language, value);
    let points = |value: i64| match &context.points_name {
        Some(name) => format!("{} {name}", count(value)),
        None => text(
            language,
            "ev_points_amount",
            &[("points", &count(value)), ("count", &value.to_string())],
        ),
    };
    let say = |key: &str, args: &[(&str, &str)]| {
        let mut all = vec![("account", account)];

        all.extend_from_slice(args);

        Some(text(language, key, &all))
    };

    match event.kind {
        EventKind::DropClaimed => match (drop, campaign, game) {
            (Some(drop), Some(campaign), Some(game)) => say(
                "ev_notice_drop_claimed",
                &[("drop", drop), ("campaign", campaign), ("game", game)],
            ),
            (Some(drop), Some(campaign), None) => say(
                "ev_notice_drop_claimed_no_game",
                &[("drop", drop), ("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::DropReady | EventKind::CampaignReady => ready_notice(language, event, account),
        EventKind::CampaignFinished => campaign
            .and_then(|campaign| say("ev_notice_campaign_finished", &[("campaign", campaign)])),
        EventKind::DropProgress => match (drop, context.current, context.required) {
            (Some(drop), Some(current), Some(required)) => say(
                "ev_notice_drop_progress",
                &[
                    ("drop", drop),
                    ("current", &count(i64::from(current))),
                    ("required", &count(i64::from(required))),
                ],
            ),
            _ => None,
        },
        EventKind::CampaignSetAside => {
            match (campaign, context.required, context.set_aside_until) {
                (Some(campaign), Some(minutes), Some(until)) => say(
                    "ev_notice_campaign_set_aside",
                    &[
                        ("campaign", campaign),
                        ("minutes", &count(i64::from(minutes))),
                        ("retryTime", &relative_in(language, until, event.at)),
                    ],
                ),
                _ => None,
            }
        }
        EventKind::CampaignRetried => campaign
            .and_then(|campaign| say("ev_notice_campaign_retried", &[("campaign", campaign)])),
        EventKind::DropUnlinked => match (drop, campaign) {
            (Some(drop), Some(campaign)) => say(
                "ev_notice_drop_unlinked",
                &[("drop", drop), ("campaign", campaign)],
            ),
            _ => None,
        },
        EventKind::OwnedCampaignUnfinishable => campaign
            .and_then(|campaign| say("ev_notice_owned_unfinishable", &[("campaign", campaign)])),
        EventKind::CampaignUnlinked => match (campaign, campaign_unlinked_keys(context.farm_row)) {
            (Some(campaign), Some((_, key))) => say(key, &[("campaign", campaign)]),
            _ => None,
        },
        EventKind::BonusClaimed => match (channel, context.chest_points) {
            (Some(channel), Some(gained)) => say(
                "ev_notice_bonus",
                &[("channel", channel), ("points", &points(gained))],
            ),
            _ => None,
        },
        EventKind::PredictionPlaced => match (channel, context.points) {
            (Some(channel), Some(staked)) => say(
                "ev_notice_bet_placed",
                &[
                    ("channel", channel),
                    ("points", &points(staked)),
                    ("outcome", context.outcome.as_deref().unwrap_or_default()),
                ],
            ),
            _ => None,
        },
        EventKind::PredictionResult => match (channel, context.bet_result) {
            (Some(channel), Some(BetResult::Win)) => say(
                "ev_notice_bet_won",
                &[
                    ("channel", channel),
                    ("points", &points(context.points_won.unwrap_or_default())),
                ],
            ),
            (Some(channel), Some(BetResult::Lose)) => say(
                "ev_notice_bet_lost",
                &[
                    ("channel", channel),
                    ("points", &points(context.staked.unwrap_or_default())),
                ],
            ),
            (Some(channel), Some(BetResult::Refund)) => {
                say("ev_notice_bet_refund", &[("channel", channel)])
            }
            (Some(channel), None) => context.staked.and_then(|staked| {
                say(
                    "ev_notice_bet_unanswered",
                    &[("channel", channel), ("points", &points(staked))],
                )
            }),
            _ => None,
        },
        EventKind::BettingStopped => match (channel, context.points) {
            (Some(channel), Some(lost)) => say(
                "ev_notice_betting_stopped",
                &[("channel", channel), ("points", &points(lost))],
            ),
            _ => None,
        },
        EventKind::StreamOnline => {
            channel.and_then(|channel| say("ev_notice_online", &[("channel", channel)]))
        }
        EventKind::StreamOffline => {
            channel.and_then(|channel| say("ev_notice_offline", &[("channel", channel)]))
        }
        EventKind::RaidJoined => {
            channel.and_then(|channel| say("ev_notice_raid", &[("channel", channel)]))
        }
        EventKind::MomentClaimed => {
            channel.and_then(|channel| say("ev_notice_moment", &[("channel", channel)]))
        }
        EventKind::ChatMention => match (channel, context.chatter.as_deref()) {
            (Some(channel), Some(chatter)) => say(
                "ev_notice_chat_mention",
                &[("channel", channel), ("chatter", chatter)],
            ),
            _ => None,
        },
        EventKind::CreatorBadgeObtained => match (channel, badge) {
            (Some(channel), Some(badge)) => say(
                "ev_notice_creator_badge_obtained",
                &[("channel", channel), ("badge", badge)],
            ),
            _ => None,
        },
        EventKind::CreatorBadgeReady => match (badge, context.reminder) {
            (Some(badge), Some(true)) => context.ends_at.and_then(|end| {
                let time = relative_in(language, end, event.at);

                say(
                    "ev_notice_creator_badge_ready_reminder",
                    &[("badge", badge), ("time", &time)],
                )
            }),
            (Some(badge), _) => say("ev_notice_creator_badge_ready", &[("badge", badge)]),
            _ => None,
        },
        EventKind::CreatorBadgeLost => {
            match (channel, badge, context.current.zip(context.required)) {
                (Some(channel), Some(badge), Some((current, required))) if current < required => {
                    say(
                        "ev_notice_creator_badge_lost",
                        &[
                            ("channel", channel),
                            ("badge", badge),
                            ("current", &count(i64::from(current))),
                            ("required", &count(i64::from(required))),
                        ],
                    )
                }
                (Some(channel), Some(badge), _) => say(
                    "ev_notice_creator_badge_unclaimed",
                    &[("channel", channel), ("badge", badge)],
                ),
                _ => None,
            }
        }
        EventKind::SessionExpired => say("ev_notice_session_expired", &[]),
        EventKind::LoginCompleted => say("ev_notice_login", &[]),
        EventKind::LoginRefreshed => say("ev_notice_login_refreshed", &[]),
        // ! About the computer, no account.
        EventKind::Error if context.notice == Some(Notice::KeepAwakeRefused) => {
            say("ev_keep_awake_refused", &[])
        }
        EventKind::Error => {
            let message = event_text(language, event);

            say(
                "ev_notice_error",
                &[("message", message.trim_end_matches(['.', '。']))],
            )
        }
        EventKind::UpdateAvailable => context
            .version
            .as_deref()
            .and_then(|version| say("ev_notice_update_available", &[("version", version)])),
        EventKind::VersionUpdated => match (
            context.version.as_deref(),
            context.previous_version.as_deref(),
        ) {
            (Some(version), Some(previous)) => say(
                "ev_notice_version_updated",
                &[("version", version), ("previous", previous)],
            ),
            _ => None,
        },
        EventKind::MilestoneReached => match (channel, context.points, context.count) {
            (Some(channel), Some(reached), _) => say(
                "ev_notice_milestone_points",
                &[("channel", channel), ("points", &points(reached))],
            ),
            (Some(channel), None, Some(streak)) => say(
                "ev_notice_milestone_streak",
                &[("channel", channel), ("streak", &count(i64::from(streak)))],
            ),
            _ => None,
        },
        EventKind::SupportRedeemed => match (context.reward_title.as_deref(), context.points) {
            (Some(reward), Some(spent)) => say(
                "ev_notice_support_redeemed",
                &[("reward", reward), ("points", &points(spent))],
            ),
            _ => None,
        },
        EventKind::SupportRedeemRefused => context.reward_title.as_deref().and_then(|reward| {
            say(
                "ev_notice_support_refused",
                &[
                    ("reward", reward),
                    (
                        "code",
                        context
                            .refusals
                            .as_ref()
                            .and_then(|codes| codes.first())
                            .map(String::as_str)
                            .unwrap_or_default(),
                    ),
                ],
            )
        }),
        EventKind::WatchStarted
        | EventKind::WatchStopped
        | EventKind::PointsEarned
        | EventKind::PointsSpent
        | EventKind::PredictionSkipped
        | EventKind::StreakRecovered
        | EventKind::GoalContributed
        | EventKind::RewardRedeemed
        | EventKind::Info
        | EventKind::Paused
        | EventKind::Resumed
        | EventKind::SteamLinkGone
        | EventKind::SteamLinkTaken => None,
    }
}
