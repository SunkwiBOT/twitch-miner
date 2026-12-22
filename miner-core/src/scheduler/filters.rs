use super::*;

use std::borrow::Cow;

use jiff::Timestamp;

use crate::config::{
    AccountSettings, CategoryEntry, ExclusionList, ExclusionSide, FarmRow, FarmRowKind, IgnoredKind,
};
use crate::domain::{
    BenefitKind, Campaign, CampaignKind, Category, Channel, LinkStanding, TimedDrop,
};

pub(super) fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

// ! `word` (trimmed, any case) standing alone in `text`: no letter or digit
// right before or after it. An edge of the word that is not a letter or a
// digit ("#ad") needs no boundary on that side.
pub fn whole_word(text: &str, word: &str) -> bool {
    let word = word.trim().to_lowercase();

    if word.is_empty() {
        return false;
    }

    let text = text.to_lowercase();
    let starts_alnum = word.chars().next().is_some_and(char::is_alphanumeric);
    let ends_alnum = word.chars().next_back().is_some_and(char::is_alphanumeric);

    text.match_indices(&word).any(|(at, found)| {
        let before = text[..at].chars().next_back();
        let after = text[at + found.len()..].chars().next();

        !(starts_alnum && before.is_some_and(char::is_alphanumeric))
            && !(ends_alnum && after.is_some_and(char::is_alphanumeric))
    })
}

fn same_name(category: &Category, name: &str) -> bool {
    let name = name.trim();

    if name.is_empty() {
        return false;
    }

    if category.name.eq_ignore_ascii_case(name) || category.id == name {
        return true;
    }

    // ! Slugs only once the cheap comparisons failed. A name without Latin
    // letters or digits ("原神") has no slug: two empty slugs would make
    // every such game match.
    let slug = miner_kit::text::category_slug(name);

    !slug.is_empty() && category.slug().eq_ignore_ascii_case(&slug)
}

// ! Mirrors the kit's own `sameCategory` (`vendor/miner-kit/ui/src/lib/catalogue/categories.utils.ts`):
// an id only settles the match when both sides actually carry one, so a
// renamed category still matches by id; an id that is missing on either
// side, or that drifted apart (a brand-new campaign whose catalogue record
// has not caught up yet), falls back to the name/slug match instead of
// letting the drift slip the exclusion.
pub fn entry_matches(category: &Category, entry: &CategoryEntry) -> bool {
    let same_id = match entry.id.as_deref().filter(|id| !id.is_empty()) {
        Some(id) if !category.id.is_empty() => category.id == id,
        _ => false,
    };

    same_id || same_name(category, &entry.name)
}

pub(crate) fn category_entry_matches(campaign: &Campaign, entry: &CategoryEntry) -> bool {
    entry_matches(&campaign.category, entry)
}

fn names_contain(campaign: &Campaign, word: &str) -> bool {
    !word.trim().is_empty()
        && (contains_ci(&campaign.name, word.trim())
            || campaign
                .drops
                .iter()
                .any(|d| contains_ci(&d.name, word.trim())))
}

// ! Which of the two sides a campaign has: Drops for any reward but a badge,
// Badges for a badge the account does not own yet or a quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CampaignSides {
    pub drops: bool,
    pub badges: bool,
}

impl CampaignSides {
    pub fn of(campaign: &Campaign, now: Timestamp, ignored: &[String]) -> Self {
        Self {
            drops: campaign.kind == CampaignKind::Drops
                && campaign.drops.iter().any(|d| !d.gives_badge()),
            badges: campaign.gives_badge(now, ignored),
        }
    }

    pub fn has(self, side: ExclusionSide) -> bool {
        match side {
            ExclusionSide::Drops => self.drops,
            ExclusionSide::Badges => self.badges,
            ExclusionSide::ChannelPoints => false,
        }
    }

    pub fn mixed(self) -> bool {
        self.drops && self.badges
    }
}

// ! The first exclusion keeping the campaign out of `side`: the campaign
// ignored, then its category, then a word of its names.
pub fn excluded_by(
    settings: &AccountSettings,
    campaign: &Campaign,
    side: ExclusionSide,
) -> Option<ExcludedBy> {
    let exclusions = &settings.exclusions;
    let by = |list| Some(ExcludedBy { list, side });

    if ignored_on(settings, campaign, side) {
        return by(ExclusionList::Ignored);
    }

    if exclusions
        .categories
        .iter()
        .any(|entry| entry.sides.covers(side) && category_entry_matches(campaign, &entry.category))
    {
        return by(ExclusionList::Category);
    }

    if exclusions
        .words
        .iter()
        .any(|entry| entry.sides.covers(side) && names_contain(campaign, &entry.word))
    {
        return by(ExclusionList::Word);
    }

    None
}

// ! A campaign is kept out once every side it has is excluded or its
// master is off: the first exclusion found is told, else the master.
pub(super) fn exclusion(
    settings: &AccountSettings,
    campaign: &Campaign,
    sides: CampaignSides,
) -> Option<Refusal> {
    if !settings.badges.evolutions && campaign.evolves() {
        return Some(LeftOutReason::EvolutionsOff.into());
    }

    let masters = settings.farm.masters;
    let mut first: Option<Refusal> = None;

    for (side, has, master) in [
        (ExclusionSide::Drops, sides.drops, masters.drops),
        (ExclusionSide::Badges, sides.badges, masters.badges),
    ] {
        if !has {
            continue;
        }

        let refusal = match excluded_by(settings, campaign, side) {
            Some(by) if by.list == ExclusionList::Ignored => Refusal {
                reason: LeftOutReason::Ignored,
                excluded_by: Some(by),
            },
            Some(by) => Refusal {
                reason: LeftOutReason::Filtered,
                excluded_by: Some(by),
            },
            None if !master => LeftOutReason::MasterOff.into(),
            None => return None,
        };

        first.get_or_insert(refusal);
    }

    first
}

// ! Whether the campaign is farmed for `side`: its master on and no
// exclusion covering it there.
pub fn side_open(settings: &AccountSettings, campaign: &Campaign, side: ExclusionSide) -> bool {
    let master = match side {
        ExclusionSide::Drops => settings.farm.masters.drops,
        ExclusionSide::Badges => settings.farm.masters.badges,
        ExclusionSide::ChannelPoints => true,
    };

    master && excluded_by(settings, campaign, side).is_none()
}

// ! « Unlinked categories » is a filter, not only a row: off, or on with « Only my pinned
// campaigns » for a campaign not pinned, a Drops campaign whose publisher account is not linked is
// not farmed for its Drops side, whatever other row would take it, unless it is placed by hand. Its
// badge, which Twitch hands out itself, still is.
fn unlinked_refusal(settings: &AccountSettings, campaign: &Campaign) -> Option<LeftOutReason> {
    if campaign.kind != CampaignKind::Drops
        || campaign.link_standing() != LinkStanding::NotLinked
        || settings.farm.campaign_order.contains(&campaign.id)
    {
        return None;
    }

    let row = settings.farm.row(FarmRowKind::Unlinked)?;

    if !row.enabled {
        Some(LeftOutReason::NotLinked)
    } else if row.pinned_only && !settings.farm.pinned(&campaign.id) {
        Some(LeftOutReason::NotPinned)
    } else {
        None
    }
}

// ! Its Drops side open but for « Unlinked categories ».
pub fn drops_unlinked(settings: &AccountSettings, campaign: &Campaign) -> bool {
    side_open(settings, campaign, ExclusionSide::Drops)
        && unlinked_refusal(settings, campaign).is_some()
}

// ! For a campaign with both sides, the ones it is farmed for.
pub fn farmed_for(
    settings: &AccountSettings,
    campaign: &Campaign,
    sides: CampaignSides,
) -> Option<FarmedFor> {
    if !sides.mixed() {
        return None;
    }

    match (
        side_open(settings, campaign, ExclusionSide::Drops)
            && unlinked_refusal(settings, campaign).is_none(),
        side_open(settings, campaign, ExclusionSide::Badges),
    ) {
        (true, false) => Some(FarmedFor::Drops),
        (false, true) => Some(FarmedFor::Badges),
        _ => Some(FarmedFor::Both),
    }
}

// ! The side a reward of the campaign belongs to: a quest's rewards and a
// badge are the Badges side, any other reward the Drops side.
pub fn drop_side(campaign: &Campaign, drop: &TimedDrop) -> ExclusionSide {
    if campaign.kind == CampaignKind::Quest || drop.gives_badge() {
        ExclusionSide::Badges
    } else {
        ExclusionSide::Drops
    }
}

// ! The Drops a ranking ignores in this campaign: those ignored on their own
// side, plus, for a campaign farmed for one side only, the other side's
// rewards. Twitch still moves them along; they are neither followed nor
// counted.
pub fn campaign_ignored<'a>(
    input: &'a FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Cow<'a, [String]> {
    let closed = match farmed_for(
        input.settings,
        campaign,
        CampaignSides::of(campaign, now, &input.ignored),
    ) {
        Some(FarmedFor::Drops) => ExclusionSide::Badges,
        Some(FarmedFor::Badges) => ExclusionSide::Drops,
        Some(FarmedFor::Both) | None => return Cow::Borrowed(&input.ignored),
    };
    let mut ignored = input.ignored.clone();

    ignored.extend(
        campaign
            .drops
            .iter()
            .filter(|drop| drop_side(campaign, drop) == closed)
            .map(|drop| drop.id.clone()),
    );

    Cow::Owned(ignored)
}

pub fn excluded(settings: &AccountSettings, campaign: &Campaign, now: Timestamp) -> bool {
    let ignored = settings.ignored_drop_ids();

    exclusion(
        settings,
        campaign,
        CampaignSides::of(campaign, now, &ignored),
    )
    .is_some()
}

// ! Whether the account claims this reward by itself: never one ignored on
// its own side (`ignored`, `AccountSettings::ignored_drop_ids`), nor one of a
// side the campaign is not farmed for (its master off or an exclusion
// covering it). Such a reward stays claimable by hand.
pub fn auto_claims(
    settings: &AccountSettings,
    campaign: &Campaign,
    drop: &TimedDrop,
    ignored: &[String],
) -> bool {
    !ignored.contains(&drop.id)
        && !(campaign.evolves() && !settings.badges.evolutions)
        && side_open(settings, campaign, drop_side(campaign, drop))
}

// ! The channel points side of a category or a word, on a stream: its
// category, else a whole word of its live title.
pub(super) fn stream_excluded<'a>(
    settings: &'a AccountSettings,
    channel: &Channel,
) -> Option<(ExclusionList, &'a str)> {
    let exclusions = &settings.exclusions;
    let side = ExclusionSide::ChannelPoints;

    if let Some(category) = &channel.category {
        if let Some(entry) = exclusions
            .categories
            .iter()
            .find(|entry| entry.sides.covers(side) && entry_matches(category, &entry.category))
        {
            return Some((ExclusionList::Category, entry.category.name.as_str()));
        }
    }

    let title = channel.title.as_deref()?;

    exclusions
        .words
        .iter()
        .find(|entry| entry.sides.covers(side) && whole_word(title, &entry.word))
        .map(|entry| (ExclusionList::Word, entry.word.as_str()))
}

// ! An ignored entry keeping the campaign out of `side`: the campaign
// itself, or one of its Drops or its badge on its other sides
// (`IgnoredEntry::covers_campaign`).
pub(super) fn ignored_on(
    settings: &AccountSettings,
    campaign: &Campaign,
    side: ExclusionSide,
) -> bool {
    settings
        .exclusions
        .ignored
        .iter()
        .any(|entry| match entry.kind {
            IgnoredKind::Campaign => entry.id == campaign.id && entry.sides.covers(side),
            IgnoredKind::Drop | IgnoredKind::Badge => {
                entry.covers_campaign(side)
                    && (entry.campaign_id.as_deref() == Some(campaign.id.as_str())
                        || campaign.drops.iter().any(|drop| drop.id == entry.id))
            }
        })
}

// ! Why no reward of the campaign can be watched now. A reward still earnable
// later waits; otherwise the most telling block of its open rewards wins.
pub(super) fn idle_reason(
    campaign: &Campaign,
    now: Timestamp,
    excluded: &[String],
) -> LeftOutReason {
    if campaign.finished(now, excluded) {
        return LeftOutReason::Finished;
    }

    let open: Vec<&TimedDrop> = campaign
        .drops
        .iter()
        .filter(|d| !d.complete() && d.ends_at > now)
        .collect();

    if open.iter().any(|d| d.earnable(now, excluded)) {
        return LeftOutReason::Waiting;
    }

    let blocked = |test: fn(&TimedDrop) -> bool| open.iter().copied().any(test);

    if blocked(|d| d.event_triggered) {
        LeftOutReason::EventTriggered
    } else if blocked(|d| !d.badge_owned && !d.subs_met()) {
        LeftOutReason::SubRequired
    } else if blocked(|d| !d.badge_owned && d.evolution.as_ref().is_some_and(|e| !e.ready())) {
        LeftOutReason::EvolutionLocked
    } else if blocked(|d| !d.badge_owned && d.chest_held == Some(false)) {
        LeftOutReason::ChestNotHeld
    } else if blocked(|d| !d.badge_owned && d.lane.as_ref().is_some_and(|l| l.refused)) {
        LeftOutReason::EquipRefused
    } else if blocked(|d| d.badge_owned) {
        LeftOutReason::Owned
    } else if open.is_empty() {
        LeftOutReason::NotActive
    } else {
        LeftOutReason::Ignored
    }
}

pub(super) fn priority_index(settings: &AccountSettings, campaign: &Campaign) -> Option<usize> {
    settings
        .farm
        .priority_categories
        .iter()
        .position(|entry| category_entry_matches(campaign, entry))
}

// ! What one row says of a campaign: `None` when the row is not meant for
// it, its place within the row when it takes it, the reason when it is meant
// for it but refuses it.
pub(super) fn row_fit(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
    row: &FarmRow,
) -> Option<Result<i64, LeftOutReason>> {
    let settings = input.settings;
    let ignored = &input.ignored;
    let pinned = |place: i64| {
        if row.pinned_only && !settings.farm.pinned(&campaign.id) {
            Err(LeftOutReason::NotPinned)
        } else {
            Ok(place)
        }
    };
    let next_gives = |kind: BenefitKind| {
        campaign
            .next_drop(now, ignored, &input.priority)
            .is_some_and(|drop| drop.benefits.iter().any(|b| b.kind == kind))
    };
    let drops_campaign = campaign.kind == CampaignKind::Drops;

    match row.kind {
        FarmRowKind::PriorityCategories => {
            priority_index(settings, campaign).map(|index| Ok(index as i64))
        }
        FarmRowKind::SteamGames => input
            .owned
            .iter()
            .position(|game| category_entry_matches(campaign, game))
            .map(|index| Ok(index as i64)),
        FarmRowKind::SubscriberOnly => campaign
            .drops
            .iter()
            .any(|d| d.required_subs > 0 && d.subs_counted() && !d.complete())
            .then_some(Ok(0)),
        FarmRowKind::Badges => campaign.gives_badge(now, ignored).then(|| pinned(0)),
        FarmRowKind::InGameItems => next_gives(BenefitKind::InGameItem).then_some(Ok(0)),
        FarmRowKind::Emotes => next_gives(BenefitKind::Emote).then_some(Ok(0)),
        FarmRowKind::Linked => (drops_campaign
            && campaign.link_standing() != LinkStanding::NotLinked)
            .then(|| pinned(0)),
        FarmRowKind::Unlinked => (drops_campaign
            && campaign.link_standing() == LinkStanding::NotLinked)
            .then(|| pinned(0)),
    }
}

// ! The refusal of `unlinked_refusal` for a campaign it leaves without a badge to farm; else the first
// enabled row taking the campaign, with its position and the campaign's place within it; else the
// refusal of the first enabled row meant for it, `NotLinked` when only the unlinked row would take
// it, or `RowOff`. The Steam row takes nothing while the account has no Steam account.
pub fn row_of(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Result<(FarmRowKind, usize, i64), LeftOutReason> {
    let settings = input.settings;

    if let Some(refusal) = unlinked_refusal(settings, campaign) {
        if !(CampaignSides::of(campaign, now, &input.ignored).badges
            && side_open(settings, campaign, ExclusionSide::Badges))
        {
            return Err(refusal);
        }
    }

    let mut refusal = None;
    let mut unlinked_off = false;

    for (position, row) in input.settings.farm.rows.iter().enumerate() {
        if !row.enabled
            || (row.kind == FarmRowKind::SteamGames && input.settings.steam_links.is_empty())
        {
            unlinked_off |=
                row.kind == FarmRowKind::Unlinked && row_fit(input, campaign, now, row).is_some();

            continue;
        }

        match row_fit(input, campaign, now, row) {
            Some(Ok(place)) => return Ok((row.kind, position, place)),
            Some(Err(reason)) => {
                refusal.get_or_insert(reason);
            }
            None => {}
        }
    }

    Err(refusal.unwrap_or(if unlinked_off {
        LeftOutReason::NotLinked
    } else {
        LeftOutReason::RowOff
    }))
}
