import { campaignIgnored, ignoredRewardIds } from "../accounts/exclusions.utils";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { BadgeRefType } from "../bindings/BadgeRefType";
import { BenefitKind } from "../bindings/BenefitKind";
import type { CampaignType } from "../bindings/CampaignType";
import { CampaignKind } from "../bindings/CampaignKind";
import type { EvolutionType } from "../bindings/EvolutionType";
import type { CategoryType } from "../bindings/CategoryType";
import type { GlobalBadgeType } from "../bindings/GlobalBadgeType";
import type { QuestGroupType } from "../bindings/QuestGroupType";
import { QuestStatus } from "../bindings/QuestStatus";
import type { QuestType } from "../bindings/QuestType";
import type { RepeatType } from "../bindings/RepeatType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { dropGivesBadge } from "../catalogue/campaign.utils";
import { dropDone, dropNeedsSub } from "../../platform/drops";
import { campaignOf, campaignsOf } from "../catalogue/catalogue.svelte";
import { categoryArt } from "../catalogue/categories.utils";
import {
  toTimelineRows,
  type TimelineHeadType,
  type TimelineRowType,
} from "../catalogue/timeline.utils";
import { BoxArtSize } from "../format.constants";
import { boxArt, number } from "../format.utils";
import { matchesSearch } from "../search/search.utils";
import { strong } from "../text.utils";
import { t } from "../i18n/i18n.svelte";
import type { BadgeRequirementType } from "../bindings/BadgeRequirementType";
import type { IgnoredType } from "../accounts/drops.utils";
import { BadgeFilter, HIDDEN_BADGE_SETS, NEW_BADGE_MS } from "./badges.constants";

const time = (iso: string | undefined): number => (iso ? new Date(iso).getTime() : Number.NaN);

export const badgeKey = (setId: string, version: string): string => `${setId}/${version}`;

export const badgeEnded = (badge: GlobalBadgeType, now: number): boolean =>
  time(badge.requirement?.ends_at) <= now;

export const badgeMinable = (badge: GlobalBadgeType, now: number): boolean =>
  badge.requirement?.watch_time_only === true &&
  time(badge.requirement.starts_at) <= now &&
  time(badge.requirement.ends_at) > now;

export const badgeSubs = (badge: GlobalBadgeType): number => badge.requirement?.required_subs ?? 0;

// ! The core watches only quest groups without subscriptions (`quests.rs`): any count it lacks, or no
// watch time at all, leaves the group to a subscription.
export const questSubsOnly = (group: QuestGroupType): boolean =>
  group.current_subs < group.required_subs || group.required_minutes === 0;

// ! A group left to a subscription asks for at least one, whatever count Twitch gives.
export const questSubs = (group: QuestGroupType): number =>
  questSubsOnly(group) ? Math.max(1, group.required_subs) : 0;

export const badgeIsNew = (badge: GlobalBadgeType, now: number): boolean =>
  now - time(badge.first_seen_at) < NEW_BADGE_MS;

export const badgeOwnedByAny = (
  badge: GlobalBadgeType,
  accounts: readonly AccountSnapshotType[],
): boolean =>
  accounts.some((account) =>
    account.owned_badges.some(
      (ref) => ref.set_id === badge.set_id && ref.version === badge.version_id,
    ),
  );

// ! Same facet a campaign's own channels line shows: allowed channels first, a requirement's
// categories next, any channel in the category last.
export const badgeChannelsText = (requirement: BadgeRequirementType): string =>
  requirement.channel_count > 0
    ? t.campaign_channels_some({ channelCount: strong(requirement.channel_count) })
    : requirement.categories.length > 1
      ? t.campaign_channels_categories({ categoryCount: strong(requirement.categories.length) })
      : t.campaign_channels_any();

export const minableBadgeCount = (badges: GlobalBadgeType[], now: number): number =>
  badges.filter((badge) => badgeMinable(badge, now)).length;

export const badgeUpcoming = (badge: GlobalBadgeType, now: number): boolean =>
  time(badge.requirement?.starts_at) > now;

const filtered: Record<
  BadgeFilter,
  (badge: GlobalBadgeType, now: number, accounts: readonly AccountSnapshotType[]) => boolean
> = {
  [BadgeFilter.WATCH]: badgeMinable,
  [BadgeFilter.SUB]: (badge) => badgeSubs(badge) > 0,
  [BadgeFilter.UPCOMING]: badgeUpcoming,
  [BadgeFilter.OWNED]: (badge, _, accounts) => badgeOwnedByAny(badge, accounts),
  [BadgeFilter.ALL]: () => true,
};

// ! A filter's badges matching the search, unsorted: its segment counts them.
export const matchingBadges = (
  badges: GlobalBadgeType[],
  filter: BadgeFilter,
  needle: string,
  now: number,
  accounts: readonly AccountSnapshotType[],
): GlobalBadgeType[] =>
  badges.filter(
    (badge) =>
      filtered[filter](badge, now, accounts) &&
      (!needle ||
        matchesSearch(badge.title, needle) ||
        matchesSearch(badge.requirement?.category_name ?? "", needle) ||
        matchesSearch(badge.requirement?.campaign_name ?? "", needle)),
  );

export const visibleBadges = (
  badges: GlobalBadgeType[],
  filter: BadgeFilter,
  needle: string,
  now: number,
  accounts: readonly AccountSnapshotType[],
): GlobalBadgeType[] =>
  matchingBadges(badges, filter, needle, now, accounts).sort(
    (a, b) =>
      Number(badgeMinable(b, now)) - Number(badgeMinable(a, now)) ||
      (time(b.first_seen_at) || 0) - (time(a.first_seen_at) || 0) ||
      a.title.localeCompare(b.title),
  );

// ! A collection or a sitewide quest spans many games: its badges share the collection's row, a Drops campaign's the game's.
const badgeRow = (badge: GlobalBadgeType, rule: BadgeRequirementType): TimelineHeadType => {
  const collection = rule.collection !== undefined || rule.categories.length > 1;

  if (collection && rule.campaign_name) {
    return {
      key: `campaign/${rule.campaign_name.toLowerCase()}`,
      name: rule.campaign_name,
      art: badge.image_url ?? null,
      contain: true,
    };
  }

  const name = rule.category_name || rule.campaign_name || badge.title;
  const game = rule.categories.find((category) => category.name === name);
  const art = boxArt(categoryArt(name, game?.box_art_url), BoxArtSize.ROW);

  // ! No game box art known for this row (a sitewide event whose game isn't running a Drops
  // campaign, the only source of box art the public catalogue carries): the badge's own icon,
  // always present, beats an empty box.
  return art
    ? { key: `game/${name.toLowerCase()}`, name, art, contain: false }
    : { key: `game/${name.toLowerCase()}`, name, art: badge.image_url ?? null, contain: true };
};

export const badgeTimelineRows = (
  badges: GlobalBadgeType[],
  now: number,
): TimelineRowType<GlobalBadgeType>[] =>
  toTimelineRows(
    badges.flatMap((badge) => {
      const rule = badge.requirement;
      const start = time(rule?.starts_at);
      const end = time(rule?.ends_at);

      if (!rule || Number.isNaN(start) || !(end > now)) {
        return [];
      }

      return [
        {
          head: badgeRow(badge, rule),
          item: {
            key: badgeKey(badge.set_id, badge.version_id),
            name: badge.title,
            image: badge.image_url,
            start,
            end,
            value: badge,
          },
        },
      ];
    }),
    (items) =>
      t.badges_count({
        badgeCount: items.length,
        formattedBadgeCount: strong(number(items.length)),
      }),
  );

export enum AccountBadgeState {
  IN_PROGRESS = "IN_PROGRESS",
  CLAIMABLE = "CLAIMABLE",
  AVAILABLE = "AVAILABLE",
  SUB_ONLY = "SUB_ONLY",
  NOT_MINABLE = "NOT_MINABLE",
  WAITING = "WAITING",
  EVOLUTION_UNKNOWN = "EVOLUTION_UNKNOWN",
  EVOLUTION_LOCKED = "EVOLUTION_LOCKED",
  CHEST_NOT_HELD = "CHEST_NOT_HELD",
  EVOLUTION_OFF = "EVOLUTION_OFF",
  EQUIP_REFUSED = "EQUIP_REFUSED",
}

const NOT_MINED_STATES: ReadonlySet<AccountBadgeState> = new Set([
  AccountBadgeState.SUB_ONLY,
  AccountBadgeState.NOT_MINABLE,
  AccountBadgeState.EVOLUTION_UNKNOWN,
  AccountBadgeState.EVOLUTION_LOCKED,
  AccountBadgeState.CHEST_NOT_HELD,
  AccountBadgeState.EVOLUTION_OFF,
  AccountBadgeState.EQUIP_REFUSED,
]);

export type AccountBadgeType = {
  key: string;
  dropId: string;
  campaignId: string;
  title: string;
  image: string | undefined;
  category: CategoryType | null;
  source: string;
  current: number;
  required: number;
  repeat: RepeatType | undefined;
  periodsDone: number;
  closed: boolean;
  badges: BadgeRefType[];
  chest: number | undefined;
  endsAt: string;
  state: AccountBadgeState;
  quest: QuestType | null;
  campaign: CampaignType | null;
  nextAt: string | undefined;
  ignored: IgnoredType | null;
  evolution: EvolutionType | undefined;
};

// ! One row per campaign: its badges are mined, moved and ignored together.
export type BadgeRowType = {
  campaignId: string;
  campaign: CampaignType | null;
  items: AccountBadgeType[];
  current: number;
  required: number;
};

export type AccountBadgesType = {
  minable: AccountBadgeType[];
  notMined: AccountBadgeType[];
  ignored: AccountBadgeType[];
};

// ! An evolution is mined only once the badge it evolves from is named and owned, and only with evolutions switched on.
const evolutionHold = (
  evolution: EvolutionType | undefined,
  enabled: boolean,
): AccountBadgeState | null => {
  if (!evolution) {
    return null;
  }

  if (!evolution.from) {
    return AccountBadgeState.EVOLUTION_UNKNOWN;
  }

  if (!evolution.owned) {
    return AccountBadgeState.EVOLUTION_LOCKED;
  }

  return enabled ? null : AccountBadgeState.EVOLUTION_OFF;
};

// ! A group opening a chest the account does not hold, or on a lane Twitch would not equip, is not mined.
const trackHold = (item: Pick<TimedDropType, "lane" | "chest_held">): AccountBadgeState | null => {
  if (item.chest_held === false) {
    return AccountBadgeState.CHEST_NOT_HELD;
  }

  return item.lane?.refused ? AccountBadgeState.EQUIP_REFUSED : null;
};

const dropState = (
  drop: TimedDropType,
  now: number,
  hold: AccountBadgeState | null,
): AccountBadgeState => {
  if (drop.instance_id && !drop.claimed) {
    return AccountBadgeState.CLAIMABLE;
  }

  if (dropNeedsSub(drop)) {
    return AccountBadgeState.SUB_ONLY;
  }

  if (hold) {
    return hold;
  }

  if (time(drop.next_period_at) > now) {
    return AccountBadgeState.WAITING;
  }

  return drop.current_minutes > 0 ? AccountBadgeState.IN_PROGRESS : AccountBadgeState.AVAILABLE;
};

const groupState = (
  group: QuestGroupType,
  now: number,
  hold: AccountBadgeState | null,
): AccountBadgeState => {
  if (group.status === QuestStatus.CLAIMABLE) {
    return AccountBadgeState.CLAIMABLE;
  }

  if (questSubsOnly(group)) {
    return AccountBadgeState.SUB_ONLY;
  }

  if (hold) {
    return hold;
  }

  if (group.status === QuestStatus.UNKNOWN) {
    return AccountBadgeState.NOT_MINABLE;
  }

  if (groupWaitUntil(group, now)) {
    return AccountBadgeState.WAITING;
  }

  return group.status === QuestStatus.IN_PROGRESS
    ? AccountBadgeState.IN_PROGRESS
    : AccountBadgeState.AVAILABLE;
};

const groupDone = (group: QuestGroupType): boolean =>
  group.repeat ? group.grant_count >= group.repeat.times : group.status === QuestStatus.CLAIMED;

// ! Same as `QuestGroup::waiting_until` in the core: Twitch's next window, or the end of the current one once its minutes are all in.
const groupWaitUntil = (group: QuestGroupType, now: number): string | undefined => {
  if (time(group.next_eligible_at) > now) {
    return group.next_eligible_at;
  }

  const met =
    group.status !== QuestStatus.CLAIMABLE &&
    group.required_minutes > 0 &&
    group.current_minutes >= group.required_minutes &&
    !groupDone(group);

  return met && time(group.window_ends_at) > now ? group.window_ends_at : undefined;
};

// ! Same lanes as `Quest::lanes` in the core: watch groups are one track; subscription groups and the whole-collection badge stand apart. On a Twitch track, the equipped lane keeps the watch while it has a group left to earn.
export const questLanes = (quest: QuestType): QuestGroupType[] => {
  const lane = (group: QuestGroupType): boolean => group.required_subs === 0 && !group.after_all;
  const started = quest.groups.some(
    (group) => lane(group) && group.status !== QuestStatus.NOT_STARTED,
  );
  const held = (track: string): boolean =>
    quest.groups.some(
      (group) =>
        group.status !== QuestStatus.UNKNOWN &&
        (group.status === QuestStatus.CLAIMABLE || !groupDone(group)) &&
        group.lane?.equipped === true &&
        group.lane.track === track,
    );

  return quest.groups
    .filter((group) => !started || !lane(group) || group.status !== QuestStatus.NOT_STARTED)
    .filter((group) => !group.lane || group.lane.equipped || !held(group.lane.track));
};

const groupOwned = (
  account: AccountSnapshotType,
  quest: QuestType,
  group: QuestGroupType,
): boolean => {
  const owned = new Set(account.owned_badges.map((badge) => badgeKey(badge.set_id, badge.version)));
  const drop = campaignOf(account, quest.id)?.drops.find((item) => item.id === group.id);

  return (
    drop?.badge_owned === true ||
    (group.rewards.length > 0 &&
      group.rewards.every(
        (reward) =>
          reward.badges.length > 0 &&
          reward.badges.every((badge) => owned.has(badgeKey(badge.set_id, badge.version))),
      ))
  );
};

const ignoredOf = (
  account: AccountSnapshotType,
  campaign: CampaignType | null,
  campaignId: string,
  dropId: string,
  name: string,
): IgnoredType | null => {
  const exclusions = account.settings.exclusions;

  if (ignoredRewardIds(exclusions).includes(dropId)) {
    return { id: dropId, name, drop: true, campaign };
  }

  if (campaignIgnored(exclusions, campaignId)) {
    return { id: campaignId, name: campaign?.name ?? name, drop: false, campaign };
  }

  return null;
};

export const accountBadges = (account: AccountSnapshotType, now: number): AccountBadgesType => {
  const items: AccountBadgeType[] = [];
  const evolutions = account.settings.badges.evolutions;

  for (const campaign of campaignsOf(account)) {
    if (campaign.kind !== CampaignKind.DROPS || time(campaign.ends_at) <= now) {
      continue;
    }

    for (const drop of campaign.drops) {
      if (!dropGivesBadge(drop) || dropDone(drop) || drop.badge_owned) {
        continue;
      }

      const benefit = drop.benefits.find((b) => b.kind === BenefitKind.BADGE);

      items.push({
        key: `${campaign.id}/${drop.id}`,
        dropId: drop.id,
        campaignId: campaign.id,
        title: drop.name,
        image: benefit?.image_url,
        category: campaign.category,
        source: campaign.name,
        current: drop.current_minutes,
        required: drop.required_minutes,
        repeat: drop.repeat,
        periodsDone: drop.periods_done,
        closed: drop.claimed,
        badges: benefit?.badges ?? [],
        chest: benefit?.chest_size,
        endsAt: drop.ends_at < campaign.ends_at ? drop.ends_at : campaign.ends_at,
        state: dropState(drop, now, evolutionHold(drop.evolution, evolutions) ?? trackHold(drop)),
        quest: null,
        campaign,
        nextAt: drop.next_period_at,
        ignored: ignoredOf(account, campaign, campaign.id, drop.id, drop.name),
        evolution: drop.evolution,
      });
    }
  }

  for (const quest of account.quests) {
    if (time(quest.ends_at) <= now) {
      continue;
    }

    for (const group of questLanes(quest)) {
      // ! A quest of one category may give an item, no badge.
      const badge = quest.sitewide || group.rewards.some((reward) => reward.badges.length > 0);

      if (!badge || groupDone(group) || groupOwned(account, quest, group)) {
        continue;
      }

      const reward = group.rewards.at(0);
      const title = group.name || reward?.name || quest.name;
      const campaign = campaignOf(account, quest.id) ?? null;
      const single = reward?.badges.length === 1 ? reward.badges[0] : undefined;

      items.push({
        key: `${quest.id}/${group.id}`,
        dropId: group.id,
        campaignId: quest.id,
        title,
        image: single?.image_url ?? reward?.image_url ?? quest.image_url,
        category: null,
        source: quest.name,
        current: time(group.window_ends_at) <= now ? 0 : group.current_minutes,
        required: group.required_minutes,
        repeat: group.repeat,
        periodsDone: group.grant_count,
        closed: group.status === QuestStatus.CLAIMED,
        badges: reward?.badges ?? [],
        chest: reward?.chest_size,
        endsAt: quest.ends_at,
        state: group.categories.length
          ? groupState(group, now, evolutionHold(group.evolution, evolutions) ?? trackHold(group))
          : AccountBadgeState.NOT_MINABLE,
        quest,
        campaign,
        nextAt: groupWaitUntil(group, now),
        ignored: ignoredOf(account, campaign, quest.id, group.id, title),
        evolution: group.evolution,
      });
    }
  }

  const byEnd = (a: AccountBadgeType, b: AccountBadgeType): number =>
    time(a.endsAt) - time(b.endsAt) || a.title.localeCompare(b.title);

  const notMinable = (item: AccountBadgeType): boolean => NOT_MINED_STATES.has(item.state);

  return {
    minable: items.filter((item) => !item.ignored && !notMinable(item)).sort(byEnd),
    notMined: items.filter((item) => !item.ignored && notMinable(item)).sort(byEnd),
    ignored: items.filter((item) => item.ignored).sort(byEnd),
  };
};

export type OwnedBadgeType = {
  key: string;
  title: string;
  image: string | undefined;
  // ! Only set when the owned badge is also in the global catalogue: the account
  // page's dialog needs the full record, not just the title and image it kept.
  badge: GlobalBadgeType | null;
};

// ! The latest obtained first, then by title the ones Twitch gives no date for.
export const ownedBadges = (
  account: AccountSnapshotType,
  catalogue: GlobalBadgeType[],
): OwnedBadgeType[] => {
  const global = new Map(
    catalogue.map((badge) => [badgeKey(badge.set_id, badge.version_id), badge]),
  );

  const obtainedAt = (badge: OwnedBadgeType): number =>
    time(account.owned_badge_dates[badge.key]) || 0;

  return account.owned_badges
    .filter((owned) => !HIDDEN_BADGE_SETS.has(owned.set_id))
    .map((owned) => ({ owned, known: global.get(badgeKey(owned.set_id, owned.version)) }))
    .filter(({ known }) => catalogue.length === 0 || known)
    .map(({ owned, known }) => ({
      key: badgeKey(owned.set_id, owned.version),
      title: known?.title ?? owned.title,
      image: known?.image_url ?? owned.image_url,
      badge: known ?? null,
    }))
    .sort((a, b) => obtainedAt(b) - obtainedAt(a) || a.title.localeCompare(b.title));
};

export const collectionText = (rule: BadgeRequirementType): string => {
  const collection = strong(rule.campaign_name ?? "");

  if (rule.collection?.complete_all) {
    return t.badges_collection_all({ collection });
  }

  return rule.collection?.chest_size
    ? t.badges_collection_chest({ collection, chestCount: strong(rule.collection.chest_size) })
    : t.badges_collection({ collection });
};
