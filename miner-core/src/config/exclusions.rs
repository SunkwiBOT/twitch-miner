use super::*;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};

// ! The three things an exclusion can keep out, in any combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ExclusionSide {
    Drops,
    Badges,
    ChannelPoints,
}

impl ExclusionSide {
    pub const ALL: [Self; 3] = [Self::Drops, Self::Badges, Self::ChannelPoints];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "ExclusionSidesType")]
pub struct ExclusionSides {
    pub drops: bool,
    pub badges: bool,
    pub channel_points: bool,
}

impl ExclusionSides {
    pub const fn covers(&self, side: ExclusionSide) -> bool {
        match side {
            ExclusionSide::Drops => self.drops,
            ExclusionSide::Badges => self.badges,
            ExclusionSide::ChannelPoints => self.channel_points,
        }
    }

    pub const fn any(&self) -> bool {
        self.drops || self.badges || self.channel_points
    }

    // ! Adding an entry that is already listed turns on the new sides only.
    pub fn merge(&mut self, other: Self) {
        self.drops |= other.drops;
        self.badges |= other.badges;
        self.channel_points |= other.channel_points;
    }
}

// ! The list an exclusion belongs to, as « Why? » names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ExclusionList {
    Ignored,
    Category,
    Word,
    // ! On every side: the channel is never watched.
    Channel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ExcludedCategoryType")]
pub struct ExcludedCategory {
    pub category: CategoryEntry,
    pub sides: ExclusionSides,
}

// ! Matched anywhere in a name, whatever the case, its edge spaces trimmed;
// on the channel points side, as a whole word of the live title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ExcludedWordType")]
pub struct ExcludedWord {
    pub word: String,
    pub sides: ExclusionSides,
}

// ! A channel never watched, for anything. Its id is what stays when it is renamed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ExcludedChannelType")]
pub struct ExcludedChannel {
    pub id: String,
    pub login: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum IgnoredKind {
    Campaign,
    Drop,
    Badge,
}

// ! A campaign, one of its Drops or its badge, kept with the name and
// category it had when it was ignored: one that left the catalogue still
// shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "IgnoredEntryType")]
pub struct IgnoredEntry {
    pub kind: IgnoredKind,
    // ! The campaign id for `CAMPAIGN`, the Drop id for `DROP` and `BADGE`.
    pub id: String,
    // ! The campaign a Drop or badge belongs to, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub campaign_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<CategoryEntry>,
    pub sides: ExclusionSides,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "ExclusionsType")]
pub struct Exclusions {
    pub ignored: Vec<IgnoredEntry>,
    pub categories: Vec<ExcludedCategory>,
    pub words: Vec<ExcludedWord>,
    pub channels: Vec<ExcludedChannel>,
}

pub fn same_word(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl IgnoredKind {
    // ! The side that stops the ignored reward itself: never followed nor
    // claimed. Its other sides act on the rest of its campaign.
    pub const fn own_side(self) -> Option<ExclusionSide> {
        match self {
            Self::Campaign => None,
            Self::Drop => Some(ExclusionSide::Drops),
            Self::Badge => Some(ExclusionSide::Badges),
        }
    }
}

impl IgnoredEntry {
    // ! Whether this Drop or badge entry keeps the rest of its campaign out
    // of `side`: an object's badges side stops its campaign's badge, a
    // badge's Drops side the campaign's other Drops, and the channel points
    // side the whole campaign.
    pub fn covers_campaign(&self, side: ExclusionSide) -> bool {
        self.kind != IgnoredKind::Campaign
            && self.kind.own_side() != Some(side)
            && self.sides.covers(side)
    }
}

impl Exclusions {
    // ! The Drops and badges ignored on their own side.
    pub fn ignored_drop_ids(&self) -> Vec<String> {
        self.ignored
            .iter()
            .filter(|entry| {
                entry
                    .kind
                    .own_side()
                    .is_some_and(|side| entry.sides.covers(side))
            })
            .map(|entry| entry.id.clone())
            .collect()
    }

    pub fn ignored_campaign(&self, campaign_id: &str) -> Option<&IgnoredEntry> {
        self.ignored
            .iter()
            .find(|entry| entry.kind == IgnoredKind::Campaign && entry.id == campaign_id)
    }

    pub fn excludes_channel(&self, id: &str) -> bool {
        self.channels.iter().any(|channel| channel.id == id)
    }

    // ! A channel is told by its id; by its name only while its id is not known.
    pub fn excludes(&self, id: Option<&str>, login: &str) -> bool {
        match id {
            Some(id) => self.excludes_channel(id),
            None => self
                .channels
                .iter()
                .any(|channel| channel.login.eq_ignore_ascii_case(login)),
        }
    }

    // ! `names` gives the login and, when read, the name a channel's id has now. Whether one
    // changed.
    pub fn rename_channels<'a>(
        &mut self,
        names: impl Fn(&str) -> Option<(&'a str, Option<&'a str>)>,
    ) -> bool {
        let mut renamed = false;

        for channel in &mut self.channels {
            let Some((login, display_name)) = names(&channel.id) else {
                continue;
            };

            let display_name = display_name.unwrap_or(&channel.display_name).to_owned();

            if channel.login != login || channel.display_name != display_name {
                login.clone_into(&mut channel.login);
                channel.display_name = display_name;
                renamed = true;
            }
        }

        renamed
    }

    // ! Each entry once: a later duplicate only adds its sides to the first.
    pub fn add_category(&mut self, entry: ExcludedCategory) {
        match self
            .categories
            .iter_mut()
            .find(|known| known.category.same_category(&entry.category))
        {
            Some(known) => known.sides.merge(entry.sides),
            None => self.categories.push(entry),
        }
    }

    pub fn add_word(&mut self, entry: ExcludedWord) {
        match self
            .words
            .iter_mut()
            .find(|known| same_word(&known.word, &entry.word))
        {
            Some(known) => known.sides.merge(entry.sides),
            None => self.words.push(entry),
        }
    }

    pub fn add_ignored(&mut self, entry: IgnoredEntry) {
        match self
            .ignored
            .iter_mut()
            .find(|known| known.kind == entry.kind && known.id == entry.id)
        {
            Some(known) => known.sides.merge(entry.sides),
            None => self.ignored.push(entry),
        }
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.ignored.len() > LIST_MAX {
            return invalid("exclusions.ignored");
        }

        if self.categories.len() > LIST_MAX {
            return invalid("exclusions.categories");
        }

        if self.words.len() > LIST_MAX {
            return invalid("exclusions.words");
        }

        if self.channels.len() > LIST_MAX {
            return invalid("exclusions.channels");
        }

        let no_side = || {
            Err(Error::InvalidRequest(
                "an exclusion covers at least one side".into(),
            ))
        };
        let duplicate = |list: &str| {
            Err(Error::InvalidRequest(format!(
                "exclusions.{list} holds each entry once"
            )))
        };

        for (index, entry) in self.ignored.iter().enumerate() {
            if !entry.sides.any() {
                return no_side();
            }

            short("exclusions.ignored.id", &entry.id)?;

            for text in [&entry.campaign_id, &entry.name].into_iter().flatten() {
                short("exclusions.ignored", text)?;
            }

            if let Some(category) = &entry.category {
                short_game_entry("exclusions.ignored.category", category)?;
            }

            if self.ignored[..index]
                .iter()
                .any(|other| other.kind == entry.kind && other.id == entry.id)
            {
                return duplicate("ignored");
            }
        }

        for (index, entry) in self.categories.iter().enumerate() {
            if !entry.sides.any() {
                return no_side();
            }

            short_game_entry("exclusions.categories", &entry.category)?;

            if self.categories[..index]
                .iter()
                .any(|other| other.category.same_category(&entry.category))
            {
                return duplicate("categories");
            }
        }

        for (index, entry) in self.words.iter().enumerate() {
            if !entry.sides.any() {
                return no_side();
            }

            if entry.word.trim().is_empty() {
                return invalid("exclusions.words");
            }

            short("exclusions.words", &entry.word)?;

            if self.words[..index]
                .iter()
                .any(|other| same_word(&other.word, &entry.word))
            {
                return duplicate("words");
            }
        }

        for (index, entry) in self.channels.iter().enumerate() {
            if entry.id.trim().is_empty() || entry.login.trim().is_empty() {
                return invalid("exclusions.channels");
            }

            for text in [&entry.id, &entry.login, &entry.display_name] {
                short("exclusions.channels", text)?;
            }

            if self.channels[..index]
                .iter()
                .any(|other| other.id == entry.id)
            {
                return duplicate("channels");
            }
        }

        Ok(())
    }
}
