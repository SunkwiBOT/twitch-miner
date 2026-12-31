// ! The day's summary as this app writes it: its colours, its words and the sample the page shows
// before there is anything to tell.

use jiff::civil::Date;
use miner_kit::notifications::TEST_PICTURE_URL;
use miner_kit::summary::{Attention, Bets, Day, Look, Portrait, Theme, VirtualBets};

use crate::i18n;

pub const SIGN_IN: &str = "status_login_required";
pub const PROBLEM: &str = "status_error";
pub const DROP_TO_LINK: &str = "notify_drop_unlinked";
pub const DROP_TO_CLAIM: &str = "notify_drop_ready";
pub const BADGE_TO_CLAIM: &str = "event_kind_creator_badge_ready";
pub const STREAK_AT_RISK: &str = "channel_points_reason_streak_at_risk";

pub static LOOK: Look = Look {
    theme: Theme {
        band: "#bf94ff",
        on_band: "#0e0e10",
        background: "#0e0e10",
        card: "#18181b",
        border: "#2f2f35",
        text: "#efeff1",
        muted: "#adadb8",
        points: "#ff8fbc",
        success: "#00f593",
        drops: "#8f96ff",
        warning: "#ffd37a",
        warning_card: "#33280a",
    },
    maker: "Twitch Alerts",
    maker_logo: include_bytes!(
        "../../node_modules/miner-kit/ui/src/lib/brands/logos/twitch-alerts.svg"
    ),
    site: "ttv-alerts.com",
    text: i18n::text,
    number: i18n::number,
    accent: 0x9146ff,
};

// ! A channel's own badge counts beside the Drops, under a label that says so.
pub fn drops_label(drops: u32, badges: u32) -> &'static str {
    match (drops, badges) {
        (0, 1) => "notify_site_badge_obtained",
        (1, 0) => "notify_drop_claimed",
        (_, 0) => "stats_tile_drops",
        _ => "summary_drops_and_badges",
    }
}

// ! How many the sample tells: as many tiles, drawn by the app where the catalogue gives no picture.
pub const SAMPLE_REWARDS: usize = 4;

// ! Its names are the test message's own, its rewards (`pictures`) some of those to win now.
pub fn sample(
    language: &str,
    date: Date,
    per_account: bool,
    virtual_bets: bool,
    pictures: Vec<String>,
) -> Day {
    let mut rewards: Vec<Option<String>> = pictures.into_iter().map(Some).collect();

    rewards.resize(SAMPLE_REWARDS, None);

    let portrait = |key: &str, channel: bool| Portrait {
        name: i18n::text(language, key, &[]),
        login: i18n::text(language, key, &[]),
        avatar: Some(TEST_PICTURE_URL.to_owned()),
        chosen_avatar: None,
        channel,
    };

    Day {
        date,
        accounts: 3,
        account: per_account.then(|| portrait("notify_test_account", false)),
        points: 3240,
        minutes: 560,
        bets: Bets { won: 3, settled: 5 },
        virtual_bets: virtual_bets.then_some(VirtualBets {
            net: 3900,
            won: 3,
            settled: 8,
        }),
        drops: SAMPLE_REWARDS as u32,
        drops_label: drops_label(4, 1),
        rewards,
        attention: vec![
            Attention {
                text: SIGN_IN,
                of: portrait("notify_test_account", false),
            },
            Attention {
                text: STREAK_AT_RISK,
                of: portrait("notify_test_streamer", true),
            },
        ],
    }
}
