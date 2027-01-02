// ! The credentials the global settings hold, once, for both the length
// check (`&`) and their redaction (`&mut`).
macro_rules! secret_fields {
    ($settings:expr, $($borrow:tt)+) => {
        [
            ("default_proxy", $($borrow)+ $settings.default_proxy),
            ("account_proxy", $($borrow)+ $settings.account_proxy),
            ("discord.webhook_url", $($borrow)+ $settings.notifications.discord.webhook_url),
            ("telegram.bot_token", $($borrow)+ $settings.notifications.telegram.bot_token),
            ("telegram.chat_id", $($borrow)+ $settings.notifications.telegram.chat_id),
            ("ntfy.server", $($borrow)+ $settings.notifications.ntfy.server),
            ("ntfy.topic", $($borrow)+ $settings.notifications.ntfy.topic),
            ("ntfy.token", $($borrow)+ $settings.notifications.ntfy.token),
            ("webhook.url", $($borrow)+ $settings.notifications.webhook.url),
            ("webhook.authorization", $($borrow)+ $settings.notifications.webhook.authorization),
            ("steam.api_key", $($borrow)+ $settings.steam.api_key),
            ("steam.steam_id", $($borrow)+ $settings.steam.steam_id),
        ]
    };
}

mod account;
mod exclusions;
mod farm;
mod global;
mod input;

pub use account::*;
pub use exclusions::*;
pub use farm::*;
pub use global::*;
pub use input::*;

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};

pub use miner_kit::account::site_events::SiteNotificationSettings;
pub use miner_kit::keep_awake::KeepAwakeSettings;
pub use miner_kit::notifications::{
    DiscordSettings, NtfySettings, TelegramSettings, WebhookSettings,
};
pub use miner_kit::predictions::{
    BetFilter, BetRule, BetStrategy, BetTiming, FilterBy, FilterOp, OutcomeTitle,
    PredictionSettings, RuleShare, Strategy, TitleFilter, BET_DELAY_SECONDS, BET_GAP_PERCENT,
    BET_MIN_BETTORS, BET_PERCENTAGE, BET_POINTS_MIN, BET_TIMING_PERCENT,
};

// ! Twitch credits at most two channels per account at a time.
pub const MAX_WATCHED_CHANNELS: u8 = 2;

pub const MILESTONES_MAX: usize = 10;

pub const MILESTONE_POINTS: RangeInclusive<u32> = 1..=100_000_000;

// ! Twitch's watch streak counts consecutive streams watched.
pub const MILESTONE_STREAK: RangeInclusive<u32> = 1..=1_000;

const TEXT_MAX_CHARS: usize = 2048;

pub const LIST_MAX: usize = 1_000;

const TIME_ZONE_MAX_CHARS: usize = 64;

pub const SPAM_DELAY_MIN_MS: u32 = 0;

pub const SPAM_DELAY_MAX_MS: u32 = 5_000;

const MINUTES_IN_DAY_MAX: u16 = 1439;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(repr(enum = name))]
pub enum ProxyScheme {
    Http,
    Https,
    Socks4,
    Socks4a,
    Socks5,
    Socks5h,
}

impl ProxyScheme {
    pub const ALL: [Self; 6] = [
        Self::Socks5h,
        Self::Socks5,
        Self::Socks4a,
        Self::Socks4,
        Self::Http,
        Self::Https,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
            Self::Socks4 => "socks4",
            Self::Socks4a => "socks4a",
            Self::Socks5 => "socks5",
            Self::Socks5h => "socks5h",
        }
    }
}

fn invalid(field: &str) -> Result<()> {
    Err(Error::InvalidRequest(format!("{field} is out of bounds")))
}

fn within<T: PartialOrd>(field: &str, value: T, bounds: &RangeInclusive<T>) -> Result<()> {
    if bounds.contains(&value) {
        return Ok(());
    }

    invalid(field)
}

fn short(field: &str, text: &str) -> Result<()> {
    if text.chars().count() > TEXT_MAX_CHARS {
        return invalid(field);
    }

    Ok(())
}

fn short_game_entry(field: &str, entry: &CategoryEntry) -> Result<()> {
    short(field, &entry.name)?;

    if let Some(id) = &entry.id {
        short(field, id)?;
    }

    if let Some(box_art_url) = &entry.box_art_url {
        short(field, box_art_url)?;
    }

    Ok(())
}
