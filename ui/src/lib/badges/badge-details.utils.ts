import { subsRequiredOf } from "../accounts/drops.utils";
import { campaignIgnored, ignoredRewardIds } from "../accounts/exclusions.utils";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { BadgeRequirementType } from "../bindings/BadgeRequirementType";
import type { CategoryType } from "../bindings/CategoryType";
import type { BadgeRefType } from "../bindings/BadgeRefType";
import { BenefitKind } from "../bindings/BenefitKind";
import type { CampaignType } from "../bindings/CampaignType";
import type { EvolutionType } from "../bindings/EvolutionType";
import type { GlobalBadgeType } from "../bindings/GlobalBadgeType";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QuestGroupType } from "../bindings/QuestGroupType";
import { QuestStatus } from "../bindings/QuestStatus";
import type { QuestType } from "../bindings/QuestType";
import type { RepeatType } from "../bindings/RepeatType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { absenceOf } from "../catalogue/absence.utils";
import { evolutionBlocked, periodTotals, type PeriodsType } from "../catalogue/campaign.utils";
import { uniqueBy } from "../compare.utils";
import { dropDone } from "../../platform/drops";
import { campaignOf, catalogueCampaign } from "../catalogue/catalogue.svelte";
import { ProgressState, type AccountProgressType } from "../catalogue/progress.constants";
import { badgeKey, badgeSubs, questSubs } from "./badges.utils";

export type BadgeProgressType = AccountProgressType & {
  done: number;
  repeat: RepeatType | undefined;
};

type WatchedType = {
  id: string;
  periods: PeriodsType;
  claimable: boolean;
  done: boolean;
  subs: number;
  // ! Asks for subscriptions, bought or gifted, met or not.
  takesSubs: boolean;
  reachable: boolean;
  started: boolean;
  evolution: EvolutionType | undefined;
};

const isBadge = (badge: GlobalBadgeType, refs: BadgeRefType[]): boolean =>
  refs.some((ref) => ref.set_id === badge.set_id && ref.version === badge.version_id);

const badgeDrop = (campaign: CampaignType, badge: GlobalBadgeType): TimedDropType | undefined => {
  const giving = campaign.drops.filter((drop) =>
    drop.benefits.some((benefit) => benefit.kind === BenefitKind.BADGE),
  );

  return (
    giving.find((drop) => drop.benefits.some((benefit) => isBadge(badge, benefit.badges))) ??
    giving.find((drop) => drop.name === badge.title) ??
    (giving.length === 1 ? giving[0] : undefined)
  );
};

const badgeGroup = (
  quest: QuestType | undefined,
  badge: GlobalBadgeType,
): QuestGroupType | undefined =>
  quest?.groups.find((group) => group.rewards.some((reward) => isBadge(badge, reward.badges))) ??
  quest?.groups.find((group) => group.name === badge.title);

const watchedProgress = (
  account: AccountSnapshotType,
  campaignId: string,
  item: WatchedType,
): BadgeProgressType => {
  const totals = periodTotals(item.periods);
  const exclusions = account.settings.exclusions;
  const queued = account.queue.find((q) => q.campaign_id === campaignId);
  const entry = {
    account,
    current: totals.current,
    required: totals.required,
    minable: false,
    subsRequired: 0,
    done: item.periods.done,
    repeat: item.periods.repeat,
    setAsideUntil: queued?.set_aside_until ?? null,
  };

  if (item.claimable) {
    return { ...entry, state: ProgressState.CLAIMABLE };
  }

  if (item.done) {
    return { ...entry, state: ProgressState.OWNED };
  }

  const minable =
    item.reachable &&
    !(item.takesSubs && item.periods.required === 0) &&
    !evolutionBlocked(item.evolution, account.settings.badges.evolutions);

  const state = (): ProgressState => {
    if (campaignIgnored(exclusions, campaignId) || ignoredRewardIds(exclusions).includes(item.id)) {
      return ProgressState.IGNORED;
    }

    if (!item.reachable) {
      return ProgressState.NOT_MINABLE;
    }

    if (queued?.blocked === QueueBlock.SET_ASIDE) {
      return ProgressState.SET_ASIDE;
    }

    if (
      account.slots.some(
        (slot) => slot.drop?.campaign_id === campaignId && slot.drop.drop_id === item.id,
      )
    ) {
      return ProgressState.MINING;
    }

    return item.started ? ProgressState.IN_PROGRESS : ProgressState.NOT_STARTED;
  };

  return { ...entry, state: state(), minable, subsRequired: item.subs };
};

export const badgeProgress = (
  account: AccountSnapshotType,
  badge: GlobalBadgeType,
  // ! The badge it evolves from, when it is one's evolution.
  from: GlobalBadgeType | undefined,
): BadgeProgressType => {
  const owns = ({ set_id, version_id }: GlobalBadgeType): boolean =>
    account.owned_badges.some(
      (owned) => badgeKey(owned.set_id, owned.version) === badgeKey(set_id, version_id),
    );
  const none = {
    account,
    current: 0,
    required: 0,
    minable: false,
    subsRequired: 0,
    done: 0,
    repeat: undefined,
    setAsideUntil: null,
  };

  if (owns(badge)) {
    return { ...none, state: ProgressState.OWNED };
  }

  const id = badge.requirement?.campaign_id;
  const quest = account.quests.find((item) => item.id === id);
  const group = badgeGroup(quest, badge);

  if (quest && group) {
    return watchedProgress(account, quest.id, {
      id: group.id,
      periods: {
        current: group.current_minutes,
        required: group.required_minutes,
        done: group.grant_count,
        closed: group.status === QuestStatus.CLAIMED,
        repeat: group.repeat,
      },
      claimable: group.status === QuestStatus.CLAIMABLE,
      done: group.repeat
        ? group.grant_count >= group.repeat.times
        : group.status === QuestStatus.CLAIMED,
      subs: questSubs(group),
      takesSubs: group.required_subs > 0,
      reachable:
        group.categories.length > 0 &&
        group.status !== QuestStatus.UNKNOWN &&
        group.chest_held !== false,
      started: group.current_minutes > 0 || group.grant_count > 0,
      evolution: group.evolution,
    });
  }

  const campaign = id ? campaignOf(account, id) : undefined;
  const drop = campaign && badgeDrop(campaign, badge);

  if (!campaign || !drop) {
    const subs = badgeSubs(badge);

    return {
      ...none,
      ...absenceOf(account, {
        startsAt: badge.requirement?.starts_at,
        endsAt: badge.requirement?.ends_at,
        dropIds: [],
        subs,
        badge: from && !owns(from) ? from.title : undefined,
      }),
      subsRequired: subs,
    };
  }

  return watchedProgress(account, campaign.id, {
    id: drop.id,
    periods: {
      current: drop.current_minutes,
      required: drop.required_minutes,
      done: drop.periods_done,
      closed: drop.claimed,
      repeat: drop.repeat,
    },
    claimable: drop.instance_id !== undefined && !drop.claimed,
    done: drop.badge_owned || dropDone(drop),
    subs: subsRequiredOf([drop]),
    takesSubs: drop.required_subs > 0,
    reachable: drop.chest_held !== false,
    started: drop.current_minutes > 0 || drop.periods_done > 0,
    evolution: drop.evolution,
  });
};

export const badgeCampaign = (
  badge: GlobalBadgeType,
  accounts: AccountSnapshotType[],
): CampaignType | null => {
  const id = badge.requirement?.campaign_id;

  if (!id) {
    return null;
  }

  for (const account of accounts) {
    const campaign = campaignOf(account, id);

    if (campaign) {
      return campaign;
    }
  }

  return catalogueCampaign(id) ?? null;
};

// ! The badge list sends its first channels only; the campaign it belongs to lists them all.
export const badgeChannels = (
  requirement: BadgeRequirementType,
  campaign: CampaignType | null | undefined,
): string[] =>
  uniqueBy(
    campaign && campaign.allowed_channels.length > requirement.channels.length
      ? campaign.allowed_channels.map((channel) => channel.login)
      : requirement.channels,
    (login) => login,
  );

// ! The badge's own category leads; a requirement listing none still names its game.
export const badgeCategories = (requirement: BadgeRequirementType): CategoryType[] => {
  const main = requirement.category_name
    ? (requirement.categories.find((category) => category.name === requirement.category_name) ?? {
        id: requirement.category_id ?? "",
        name: requirement.category_name,
      })
    : undefined;
  const others = requirement.categories.filter((category) => category !== main);

  return uniqueBy(main ? [main, ...others] : others, (category) => category.name);
};

// ! Every drop of a collection can give the same chest: each badge it may hold shows once.
export const chestBadges = (campaign: CampaignType | null): BadgeRefType[] =>
  uniqueBy(
    (campaign?.drops ?? [])
      .flatMap((drop) => drop.benefits)
      .filter((benefit) => benefit.chest_size && benefit.badges.length > 1)
      .flatMap((benefit) => benefit.badges),
    (badge) => badgeKey(badge.set_id, badge.version),
  );

// ! The badge list names the badge an evolution comes from; until it does, an account's quest may still flag the evolution.
export const badgeEvolution = (
  badge: GlobalBadgeType,
  list: GlobalBadgeType[],
  accounts: AccountSnapshotType[],
): EvolutionType | null => {
  const from = badge.requirement?.evolves_from;
  const named = from
    ? list.find((other) => badgeKey(other.set_id, other.version_id) === from)
    : null;

  if (named) {
    return {
      from: {
        set_id: named.set_id,
        version: named.version_id,
        title: named.title,
        image_url: named.image_url,
      },
      owned: false,
    };
  }

  const flagged = accounts.flatMap(
    (account) =>
      badgeGroup(
        account.quests.find((quest) => quest.id === badge.requirement?.campaign_id),
        badge,
      )?.evolution ?? [],
  );

  return flagged.find((evolution) => evolution.from) ?? flagged.at(0) ?? null;
};
