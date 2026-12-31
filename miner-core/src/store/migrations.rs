use miner_kit::settings_key::SettingsKey;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{foreign_data, json_error, Store, GLOBAL_SETTINGS_KEY};
use crate::config::{
    with_creator_rows, AccountSettings, BadgeSettings, BonusChests, CategoryEntry, DropsSettings,
    ExcludedCategory, ExcludedWord, ExclusionSides, Exclusions, FarmRow, FarmRowKind, FarmSettings,
    FarmSort, GlobalSettings, IgnoredEntry, IgnoredKind,
};
use crate::domain::BenefitKind;
use crate::error::Result;

// ! The one migration: a data folder of the released 1.x line (1.13 to 1.18)
// takes the 2.0 shape once, inside the open's transaction (`Store::finish_open`)
// that also checks the result and records the version: a start refused or
// stopped mid-way leaves the folder as 1.x wrote it. The 1.x names are read
// here only; nothing else in the app knows them.
const FROM_1X: i64 = 1;

// ! The flag 1.x set once it had cleaned its journal: 2.0 has nothing left to clean.
const STALE_MINER_FIELD_KEY: &str = "migrated_stale_miner_field";

impl Store {
    pub(super) fn run_migrations(&self) -> Result<()> {
        let connection = self.lock();

        if !migration_applied(&connection, FROM_1X)? {
            migrate_from_1x(&connection, &self.settings_key)?;
            mark_migrated(&connection, FROM_1X)?;
        }

        Ok(())
    }
}

fn migration_applied(connection: &rusqlite::Connection, version: i64) -> Result<bool> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM migration WHERE version = ?1)",
        [version],
        |row| row.get(0),
    )?)
}

fn mark_migrated(connection: &Connection, version: i64) -> Result<()> {
    connection.execute(
        "INSERT INTO migration(version, applied_at) VALUES (?1, ?2)",
        params![version, jiff::Timestamp::now().as_second()],
    )?;

    Ok(())
}

// ! 1.x's `slots` (1 or 2) becomes `slots_mode`, campaigns first for the
// one-channel case: one channel becomes `SINGLE_CHANNEL`, two become
// `TWO_POINTS_CHANNELS`.
fn slots_mode_from_1x(settings: &mut Map<String, Value>) {
    let slots = settings
        .remove("slots")
        .and_then(|slots| slots.as_u64())
        .unwrap_or(2);
    let mode = if slots <= 1 {
        "SINGLE_CHANNEL"
    } else {
        "TWO_POINTS_CHANNELS"
    };

    settings.insert("slots_mode".to_owned(), Value::String(mode.to_owned()));
    settings.insert(
        "single_priority".to_owned(),
        serde_json::json!(["DROP", "POINTS"]),
    );
}

fn set_in(settings: &mut Map<String, Value>, path: &[&str], value: Value) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let mut object = settings;

    for key in parents {
        let entry = object
            .entry((*key).to_owned())
            .or_insert_with(|| Value::Object(Map::new()));

        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }

        let Value::Object(inner) = entry else {
            return;
        };

        object = inner;
    }

    object.insert((*last).to_owned(), value);
}

// ! 1.x's « Drops & badges only » turns channel points off, « Channel points only » the Drops
// and badges; « Drops & channel points » leaves every switch as it is.
fn switches_from_mode(settings: &mut Map<String, Value>) {
    let Some(mode) = settings.remove("mode") else {
        return;
    };

    match mode.as_str() {
        Some("DROPS") => set_in(settings, &["channel_points", "enabled"], Value::Bool(false)),
        Some("POINTS") => {
            set_in(settings, &["farm", "masters", "drops"], Value::Bool(false));
            set_in(settings, &["farm", "masters", "badges"], Value::Bool(false));
        }
        _ => {}
    }
}

fn migrate_from_1x(connection: &Connection, settings_key: &SettingsKey) -> Result<()> {
    add_request_method(connection)?;
    rewrite_accounts(connection, settings_key)?;
    rewrite_global_settings(connection, settings_key)?;
    rename_history_categories(connection)?;
    drop_history_points_pause(connection)?;
    connection
        .execute(
            "DELETE FROM setting WHERE key = ?1",
            [STALE_MINER_FIELD_KEY],
        )
        .map_err(|error| foreign_data("the setting table", error))?;

    Ok(())
}

// ! 1.x kept no HTTP method per request: its rows show none.
fn add_request_method(connection: &Connection) -> Result<()> {
    let present: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('request') WHERE name = 'method')",
        [],
        |row| row.get(0),
    )?;

    if !present {
        connection.execute_batch("ALTER TABLE request ADD COLUMN method TEXT")?;
    }

    Ok(())
}

// ! 1.x kept every secret in clear: each comes out sealed. A row that does not
// convert whole stops the migration, never replaced by defaults.
fn rewrite_accounts(connection: &Connection, settings_key: &SettingsKey) -> Result<()> {
    let mut select = connection
        .prepare("SELECT id, settings FROM account")
        .map_err(|error| foreign_data("the account table", error))?;
    let rows: Vec<(String, String)> = select
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|error| foreign_data("the account table", error))?
        .collect::<rusqlite::Result<_>>()
        .map_err(|error| foreign_data("an account row", error))?;
    drop(select);

    for (id, settings) in rows {
        let mut value = serde_json::from_str::<Value>(&settings)
            .map_err(|error| foreign_data("the settings of an account", json_error(&error)))?;

        account_settings_from_1x(&mut value)?;
        miner_kit::predictions::upgrade::upgrade_account(connection, &id, &mut value)
            .map_err(|error| foreign_data("the bets of an account", error))?;

        let mut settings = serde_json::from_value::<AccountSettings>(value)
            .map_err(|error| foreign_data("the settings of an account", error))?;

        settings_key.seal_fields(settings.secrets_mut());
        connection
            .execute(
                "UPDATE account SET settings = ?1 WHERE id = ?2",
                params![serde_json::to_string(&settings)?, id],
            )
            .map_err(|error| foreign_data("the account table", error))?;
    }

    Ok(())
}

fn rewrite_global_settings(connection: &Connection, settings_key: &SettingsKey) -> Result<()> {
    let stored: Option<String> = connection
        .query_row(
            "SELECT value FROM setting WHERE key = ?1",
            [GLOBAL_SETTINGS_KEY],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| foreign_data("the setting table", error))?;
    let Some(stored) = stored else {
        return Ok(());
    };
    let mut value = serde_json::from_str::<Value>(&stored)
        .map_err(|error| foreign_data("the app settings", json_error(&error)))?;

    global_settings_from_1x(&mut value);

    let mut settings = serde_json::from_value::<GlobalSettings>(value)
        .map_err(|error| foreign_data("the app settings", error))?;

    settings_key.seal_fields(settings.secrets_mut());
    connection
        .execute(
            "UPDATE setting SET value = ?1 WHERE key = ?2",
            params![serde_json::to_string(&settings)?, GLOBAL_SETTINGS_KEY],
        )
        .map_err(|error| foreign_data("the setting table", error))?;

    Ok(())
}

// ! `game`/`game_slug` → `category`/`category_slug` in every journal row:
// flat top-level keys, so plain SQL over a table that can be large.
fn rename_history_categories(connection: &Connection) -> Result<()> {
    for (old, new) in [("game", "category"), ("game_slug", "category_slug")] {
        connection
            .execute(
                &format!(
                    "UPDATE history SET context = json_set(json_remove(context, '$.{old}'), '$.{new}', json_extract(context, '$.{old}'))
                     WHERE json_extract(context, '$.{old}') IS NOT NULL"
                ),
                [],
            )
            .map_err(|error| foreign_data("the history table", error))?;
    }

    Ok(())
}

// ! The one journal field a 1.x release wrote that 2.0 does not read: its lines
// stay, without it.
fn drop_history_points_pause(connection: &Connection) -> Result<()> {
    connection
        .execute(
            "UPDATE history SET context = json_remove(context, '$.points_pause')
             WHERE json_extract(context, '$.points_pause') IS NOT NULL",
            [],
        )
        .map_err(|error| foreign_data("the history table", error))?;

    Ok(())
}

// ! 1.x's lane kinds.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Lane1x {
    PriorityGames,
    Badges,
    OtherCampaigns,
}

#[derive(Deserialize)]
struct LaneEntry1x {
    kind: Lane1x,
    enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Scope1x {
    LinkedOnly,
    #[default]
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Order1x {
    #[default]
    EndingSoonest,
    LowestRemaining,
}

// ! 1.13 and 1.14 listed plain names, 1.15 on `{ id, name, box_art_url }`
// entries: a name becomes an entry with no id, completed from the catalogue.
#[derive(Deserialize)]
#[serde(untagged)]
enum Category1x {
    Name(String),
    Entry(CategoryEntry),
}

impl From<Category1x> for CategoryEntry {
    fn from(category: Category1x) -> Self {
        match category {
            Category1x::Name(name) => CategoryEntry::from(name.as_str()),
            Category1x::Entry(entry) => entry,
        }
    }
}

// ! The keys 2.0 reads of what a 1.13 to 1.18 release wrote under `drops`,
// with 1.x's own defaults for one a release had not written yet.
#[derive(Deserialize)]
#[serde(default)]
struct Drops1x {
    scope: Scope1x,
    mining_order: Vec<LaneEntry1x>,
    campaign_order: Vec<String>,
    priority_games: Vec<Category1x>,
    order: Order1x,
    exclude_games: Vec<Category1x>,
    exclude_names: Vec<String>,
    exclude_campaign_ids: Vec<String>,
    exclude_drop_ids: Vec<String>,
    selection_only: bool,
    selected_campaign_ids: Vec<String>,
    auto_claim: bool,
    skip_unfinishable: bool,
    mine_points: bool,
    points_followed_only: bool,
    streamers_first: bool,
    reward_priority: Vec<BenefitKind>,
}

impl Default for Drops1x {
    fn default() -> Self {
        Self {
            scope: Scope1x::All,
            mining_order: Vec::new(),
            campaign_order: Vec::new(),
            priority_games: Vec::new(),
            order: Order1x::EndingSoonest,
            exclude_games: Vec::new(),
            exclude_names: Vec::new(),
            exclude_campaign_ids: Vec::new(),
            exclude_drop_ids: Vec::new(),
            selection_only: false,
            selected_campaign_ids: Vec::new(),
            auto_claim: false,
            skip_unfinishable: true,
            mine_points: true,
            points_followed_only: false,
            streamers_first: true,
            reward_priority: BenefitKind::ALL.into(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default)]
struct Badges1x {
    scope: Scope1x,
    exclude_games: Vec<Category1x>,
    exclude_names: Vec<String>,
    selection_only: bool,
    evolutions: bool,
}

impl Default for Badges1x {
    fn default() -> Self {
        Self {
            scope: Scope1x::All,
            exclude_games: Vec::new(),
            exclude_names: Vec::new(),
            selection_only: false,
            evolutions: true,
        }
    }
}

fn section<T: for<'de> Deserialize<'de> + Default>(
    settings: &mut Map<String, Value>,
    key: &str,
) -> Result<T> {
    match settings.remove(key) {
        Some(value) => serde_json::from_value(value)
            .map_err(|error| foreign_data(&format!("the {key} settings of an account"), error)),
        None => Ok(T::default()),
    }
}

// ! The 1.x lanes keep their order and switches; each new row takes the
// place that changes nothing: Steam and « Subscription required » right after the
// priority categories, the creators' rows under every other but the unlinked one (off with their
// master), the reward kinds just above the linked categories in
// `reward_priority`'s order, on as a new account's while « Other campaigns »
// was on, and 1.x's « Other campaigns » split into linked then unlinked.
// « Linked only » on either side is the unlinked row turned off. « Only my
// selection » keeps the reward kinds off: 1.x then farmed no campaign for its
// reward alone.
fn farm_rows_from_1x(drops: &Drops1x, badges: &Badges1x) -> Vec<FarmRow> {
    let mut lanes: Vec<(Lane1x, bool)> = Vec::new();

    for lane in &drops.mining_order {
        if !lanes.iter().any(|(kind, _)| *kind == lane.kind) {
            lanes.push((lane.kind, lane.enabled));
        }
    }

    for kind in [
        Lane1x::PriorityGames,
        Lane1x::Badges,
        Lane1x::OtherCampaigns,
    ] {
        if !lanes.iter().any(|(known, _)| *known == kind) {
            lanes.push((kind, true));
        }
    }

    let linked_only = drops.scope == Scope1x::LinkedOnly || badges.scope == Scope1x::LinkedOnly;
    let reward_row =
        |kind: FarmRowKind, enabled: bool| FarmRow::new(kind, enabled && !drops.selection_only);
    let mut rows = Vec::with_capacity(FarmRowKind::ALL.len());

    for (lane, enabled) in lanes {
        match lane {
            Lane1x::PriorityGames => rows.extend([
                FarmRow::new(FarmRowKind::PriorityCategories, enabled),
                FarmRow::new(FarmRowKind::SteamGames, true),
                FarmRow::new(FarmRowKind::SubscriberOnly, true),
            ]),
            Lane1x::Badges => rows.push(FarmRow {
                pinned_only: badges.selection_only,
                ..FarmRow::new(FarmRowKind::Badges, enabled)
            }),
            Lane1x::OtherCampaigns => {
                rows.extend(
                    drops
                        .reward_priority
                        .iter()
                        .filter_map(|kind| match kind {
                            BenefitKind::InGameItem => Some(FarmRowKind::InGameItems),
                            BenefitKind::Emote => Some(FarmRowKind::Emotes),
                            _ => None,
                        })
                        .map(|kind| reward_row(kind, enabled)),
                );

                for kind in [FarmRowKind::InGameItems, FarmRowKind::Emotes] {
                    if !rows.iter().any(|row| row.kind == kind) {
                        rows.push(reward_row(kind, enabled));
                    }
                }

                rows.extend([
                    FarmRow {
                        pinned_only: drops.selection_only,
                        ..FarmRow::new(FarmRowKind::Linked, enabled)
                    },
                    FarmRow {
                        pinned_only: drops.selection_only,
                        ..FarmRow::new(FarmRowKind::Unlinked, enabled && !linked_only)
                    },
                ]);
            }
        }
    }

    with_creator_rows(rows)
}

fn exclusions_from_1x(drops: Drops1x, badges: Badges1x) -> Exclusions {
    let side = |drops: bool, badges: bool| ExclusionSides {
        drops,
        badges,
        channel_points: false,
    };
    let mut exclusions = Exclusions::default();

    for (list, sides) in [
        (drops.exclude_games, side(true, false)),
        (badges.exclude_games, side(false, true)),
    ] {
        for category in list {
            exclusions.add_category(ExcludedCategory {
                category: category.into(),
                sides,
            });
        }
    }

    for (list, sides) in [
        (drops.exclude_names, side(true, false)),
        (badges.exclude_names, side(false, true)),
    ] {
        for word in list.into_iter().filter(|word| !word.trim().is_empty()) {
            exclusions.add_word(ExcludedWord { word, sides });
        }
    }

    // ! 1.x ignored a campaign whole, badge included, and a Drop alone: its
    // own Drops side stops that Drop only, whatever it gives. The catalogue
    // is not read here, so a badge stays a Drop entry: same effect.
    for (kind, ids, sides) in [
        (
            IgnoredKind::Campaign,
            drops.exclude_campaign_ids,
            side(true, true),
        ),
        (IgnoredKind::Drop, drops.exclude_drop_ids, side(true, false)),
    ] {
        for id in ids {
            exclusions.add_ignored(IgnoredEntry {
                kind,
                id,
                campaign_id: None,
                name: None,
                category: None,
                sides,
            });
        }
    }

    exclusions
}

// ! An account's settings as 1.13 to 1.18 stored them, in the 2.0 shape: a
// 1.x setting keeps its effect where 2.0 still has it, a 2.0 one takes its
// default. The top-level keys 2.0 kept (`enabled`, `proxy`, `paused_until`)
// stay; 1.x's own `slots` becomes `slots_mode` (`slots_mode_from_1x`) and its
// `mode` the master switches (`switches_from_mode`).
fn account_settings_from_1x(value: &mut Value) -> Result<()> {
    let Some(settings) = value.as_object_mut() else {
        return Err(foreign_data("the settings of an account", "not an object"));
    };
    let mut drops: Drops1x = section(settings, "drops")?;
    let badges: Badges1x = section(settings, "badges")?;
    let mut points = match settings.remove("points") {
        Some(Value::Object(points)) => points,
        None => Map::new(),
        Some(_) => {
            return Err(foreign_data(
                "the points settings of an account",
                "not an object",
            ))
        }
    };
    let rows = farm_rows_from_1x(&drops, &badges);

    points.remove("streamer_defaults");

    let farm = FarmSettings {
        rows,
        sort: match drops.order {
            Order1x::EndingSoonest => FarmSort::EndingSoonest,
            Order1x::LowestRemaining => FarmSort::LowestRemaining,
        },
        campaign_order: std::mem::take(&mut drops.campaign_order),
        pinned_campaign_ids: std::mem::take(&mut drops.selected_campaign_ids),
        priority_categories: std::mem::take(&mut drops.priority_games)
            .into_iter()
            .map(Into::into)
            .collect(),
        skip_unfinishable: drops.skip_unfinishable,
        ..FarmSettings::default()
    };
    let rest = DropsSettings {
        auto_claim: drops.auto_claim,
        bonus_chests: match (drops.mine_points, drops.points_followed_only) {
            (false, _) => BonusChests::Never,
            (true, true) => BonusChests::Followed,
            (true, false) => BonusChests::Always,
        },
        streamers_first: drops.streamers_first,
        followed_first: false,
    };
    let evolutions = BadgeSettings {
        evolutions: badges.evolutions,
    };
    let exclusions = exclusions_from_1x(drops, badges);

    for (key, value) in [
        ("farm", serde_json::to_value(farm)),
        ("drops", serde_json::to_value(rest)),
        ("badges", serde_json::to_value(evolutions)),
        ("exclusions", serde_json::to_value(exclusions)),
    ] {
        if let Ok(value) = value {
            settings.insert(key.to_owned(), value);
        }
    }

    settings.insert("channel_points".to_owned(), Value::Object(points));
    slots_mode_from_1x(settings);
    switches_from_mode(settings);

    Ok(())
}

// ! The app settings as 1.13 to 1.18 stored them, in the 2.0 shape: 1.18's
// `dropsalerts_proxy` becomes `account_proxy`.
fn global_settings_from_1x(value: &mut Value) {
    let Some(settings) = value.as_object_mut() else {
        return;
    };

    if let Some(proxy) = settings.remove("dropsalerts_proxy") {
        settings.insert("account_proxy".to_owned(), proxy);
    }
}
