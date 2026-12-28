use super::*;

use std::borrow::Cow;

use jiff::Timestamp;

use crate::config::{
    AccountSettings, CategoryEntry, ExclusionList, ExclusionSide, FarmRow, FarmRowKind, IgnoredKind,
};
use crate::domain::{
    BenefitKind, Campaign, CampaignKind, Category, Channel, Creator, LinkStanding, TimedDrop,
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

// ! Mirrors the kit's own `sameCategory` (`node_modules/miner-kit/ui/src/lib/catalogue/categories.utils.ts`):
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

    let mut first: Option<Refusal> = None;

    for (side, has) in [
        (ExclusionSide::Drops, sides.drops),
        (ExclusionSide::Badges, sides.badges),
    ] {
        if !has {
            continue;
        }

        let refusal = match excluded_by(settings, campaign, side) {
            Some(by) if by.list == ExclusionList::Ignored => Refusal {
                excluded_by: Some(by),
                ..LeftOutReason::Ignored.into()
            },
            Some(by) => Refusal {
                excluded_by: Some(by),
                ..LeftOutReason::Filtered.into()
            },
            None if !master_on(settings, campaign, side) => LeftOutReason::MasterOff.into(),
            None => return None,
        };

        first.get_or_insert(refusal);
    }

    first
}

// ! A campaign only some channels stream, every one of them excluded: nothing can be watched for it.
pub(super) fn channels_excluded(
    settings: &AccountSettings,
    campaign: &Campaign,
) -> Option<Refusal> {
    let mut allowed = campaign.allowed_channels.iter().peekable();

    allowed.peek()?;

    allowed
        .all(|channel| settings.exclusions.excludes_channel(&channel.id))
        .then(|| Refusal {
            excluded_by: Some(ExcludedBy {
                list: ExclusionList::Channel,
                side: if campaign.kind == CampaignKind::Drops {
                    ExclusionSide::Drops
                } else {
                    ExclusionSide::Badges
                },
            }),
            ..LeftOutReason::Filtered.into()
        })
}

// ! A channel's own badge has its own switch, « Farm creator badges »: « Farm badges » is for
// Twitch's global ones.
fn master_on(settings: &AccountSettings, campaign: &Campaign, side: ExclusionSide) -> bool {
    let masters = settings.farm.masters;

    match side {
        ExclusionSide::Drops => masters.drops,
        ExclusionSide::Badges if campaign.of_creator() => masters.creator_badges,
        ExclusionSide::Badges => masters.badges,
        ExclusionSide::ChannelPoints => true,
    }
}

// ! Whether the campaign is farmed for `side`: its master on and no
// exclusion covering it there.
pub fn side_open(settings: &AccountSettings, campaign: &Campaign, side: ExclusionSide) -> bool {
    master_on(settings, campaign, side) && excluded_by(settings, campaign, side).is_none()
}

fn refuses_unpinned(settings: &AccountSettings, campaign: &Campaign, row: &FarmRow) -> bool {
    row.pinned_only && !settings.farm.pinned(&campaign.id)
}

// ! The enabled row a Drops campaign belongs to by its publisher account.
fn link_row<'a>(settings: &'a AccountSettings, campaign: &Campaign) -> Option<&'a FarmRow> {
    if campaign.kind != CampaignKind::Drops {
        return None;
    }

    let kind = if campaign.link_standing() == LinkStanding::NotLinked {
        FarmRowKind::Unlinked
    } else {
        FarmRowKind::Linked
    };

    settings.farm.row(kind).filter(|row| row.takes())
}

fn in_priority_row(settings: &AccountSettings, campaign: &Campaign) -> bool {
    settings
        .farm
        .row(FarmRowKind::PriorityCategories)
        .is_some_and(|row| row.enabled)
        && priority_index(settings, campaign).is_some()
}

// ! « Unlinked categories » is a filter, not only a row. What it refuses is not farmed for its Drops
// side, whatever other row would take it. Off, it refuses a Drops campaign whose publisher account is
// not linked, unless it is pinned, placed by hand, or of a priority category the row lets pass. On
// with « Only my pinned campaigns », it refuses every such campaign that is not pinned. The
// campaign's badge, which Twitch hands out itself, is still farmed.
fn unlinked_refusal(settings: &AccountSettings, campaign: &Campaign) -> Option<LeftOutReason> {
    if campaign.kind != CampaignKind::Drops
        || campaign.link_standing() != LinkStanding::NotLinked
        || settings.farm.pinned(&campaign.id)
    {
        return None;
    }

    let row = settings.farm.row(FarmRowKind::Unlinked)?;

    if row.takes() {
        row.pinned_only.then_some(LeftOutReason::NotPinned)
    } else {
        let passes = settings.farm.campaign_order.contains(&campaign.id)
            || (row.lets_priority_pass() && in_priority_row(settings, campaign));

        (!passes).then_some(LeftOutReason::NotLinked)
    }
}

// ! « Unlinked categories » off keeps it out for its Drops: the user chose not to be told about its
// publisher account.
pub fn unlinked_off(settings: &AccountSettings, campaign: &Campaign) -> bool {
    unlinked_refusal(settings, campaign) == Some(LeftOutReason::NotLinked)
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

// ! The channel points side of an exclusion, on a stream: the channel itself, its
// category, else a whole word of its live title.
pub(super) fn stream_excluded<'a>(
    settings: &'a AccountSettings,
    channel: &'a Channel,
) -> Option<(ExclusionList, &'a str)> {
    let exclusions = &settings.exclusions;
    let side = ExclusionSide::ChannelPoints;

    if exclusions.excludes_channel(&channel.id) {
        return Some((ExclusionList::Channel, channel.login.as_str()));
    }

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
pub(crate) fn ignored_on(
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

// ! A channel's event belongs to the creators' rows alone, first by the channel's place in the list
// for a listed one. A channel turned off in the list is of neither, though followed.
fn creator_fit(settings: &AccountSettings, creator: &Creator, row: FarmRowKind) -> Option<i64> {
    let streamers = &settings.channel_points.streamers;
    let listed = streamers
        .iter()
        .position(|streamer| streamer.login == creator.login);

    if listed.is_some_and(|index| !streamers[index].enabled) {
        return None;
    }

    match row {
        FarmRowKind::MyChannels => listed.map(|index| index as i64),
        FarmRowKind::FollowedChannels => creator.followed.then_some(0),
        _ => None,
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
// for it but refuses it. `ignored` is the campaign's own (`campaign_ignored`): a
// reward of a side it is not farmed for makes no row take it.
pub(super) fn row_fit(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    ignored: &[String],
    now: Timestamp,
    row: &FarmRow,
) -> Option<Result<i64, LeftOutReason>> {
    let settings = input.settings;

    if let Some(creator) = &campaign.creator {
        return creator_fit(settings, creator, row.kind).map(Ok);
    }

    let pinned_by = |row: &FarmRow| {
        if refuses_unpinned(settings, campaign, row) {
            Err(LeftOutReason::NotPinned)
        } else {
            Ok(0)
        }
    };
    // ! A reward's row follows « Only my pinned campaigns » of the row the campaign's link puts it
    // in; the categories, games and subscriptions the user chose take theirs, pinned or not.
    let reward = || link_row(settings, campaign).map_or(Ok(0), pinned_by);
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
        FarmRowKind::Badges => campaign.gives_badge(now, ignored).then(|| pinned_by(row)),
        FarmRowKind::MyChannels | FarmRowKind::FollowedChannels => None,
        FarmRowKind::InGameItems => campaign
            .leads_to(BenefitKind::InGameItem, now, ignored)
            .then(reward),
        FarmRowKind::Emotes => campaign
            .leads_to(BenefitKind::Emote, now, ignored)
            .then(reward),
        FarmRowKind::Linked => (drops_campaign
            && campaign.link_standing() != LinkStanding::NotLinked)
            .then(|| pinned_by(row)),
        FarmRowKind::Unlinked => (drops_campaign
            && campaign.link_standing() == LinkStanding::NotLinked)
            .then(|| pinned_by(row)),
    }
}

// ! The refusal of `unlinked_refusal` for a campaign it leaves without a badge to farm; else the first
// enabled row taking the campaign, with its position and the campaign's place within it; else the
// refusal of the first enabled row meant for it, `NotLinked` when only the unlinked row would take
// it, or `RowOff`. A refusal names its row, if one is meant for the campaign: the one turned off, or
// the one taking only the pinned campaigns. A pinned campaign no enabled row takes is farmed in the
// place of its own row, though off. The Steam row takes nothing while the account has no Steam
// account.
pub fn row_of(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Result<(QueueReason, usize, i64), Refusal> {
    let settings = input.settings;
    let refused_by = |row: Option<FarmRowKind>, reason: LeftOutReason| Refusal {
        row,
        ..reason.into()
    };

    if let Some(reason) = unlinked_refusal(settings, campaign) {
        if !(CampaignSides::of(campaign, now, &input.ignored).badges
            && side_open(settings, campaign, ExclusionSide::Badges))
        {
            return Err(refused_by(Some(FarmRowKind::Unlinked), reason));
        }
    }

    let ignored = &campaign_ignored(input, campaign, now);
    let pinned = settings.farm.pinned(&campaign.id);
    let mut by_pin = None;
    let mut refusal = None;
    let mut unlinked_off = false;
    let mut row_off = None;

    for (position, row) in settings.farm.rows.iter().enumerate() {
        if !row.takes() || (row.kind == FarmRowKind::SteamGames && settings.steam_links.is_empty())
        {
            let fit = row_fit(input, campaign, ignored, now, row);

            unlinked_off |= row.kind == FarmRowKind::Unlinked && fit.is_some();

            if !row.takes() && fit.is_some() {
                row_off.get_or_insert(row.kind);
            }

            if let (true, None, Some(Ok(place))) = (pinned, by_pin, fit) {
                by_pin = Some((QueueReason::Pinned, position, place));
            }

            continue;
        }

        match row_fit(input, campaign, ignored, now, row) {
            Some(Ok(place)) => return Ok((row.kind.into(), position, place)),
            // ! A reward's row reads « Only my pinned campaigns » from the row the campaign's link
            // puts it in.
            Some(Err(reason)) => {
                refusal.get_or_insert_with(|| {
                    let asks = if row.pinned_only {
                        Some(row)
                    } else {
                        link_row(settings, campaign)
                    };

                    refused_by(asks.map(|row| row.kind), reason)
                });
            }
            None => {}
        }
    }

    by_pin.ok_or(refusal.unwrap_or(if unlinked_off {
        refused_by(Some(FarmRowKind::Unlinked), LeftOutReason::NotLinked)
    } else {
        refused_by(row_off, LeftOutReason::RowOff)
    }))
}
