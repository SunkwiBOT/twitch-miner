import { CampaignState } from "../accounts/campaign-groups.constants";
import {
  accountCampaigns,
  finishedCampaigns,
  type AccountCampaignType,
} from "../accounts/campaign-groups.utils";
import {
  campaignStateView,
  queueReasonView,
  queueStateView,
  type CampaignStateViewType,
} from "../accounts/campaign-states.utils";
import { BadgeMeaning } from "../badge-meanings.constants";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CreatorType } from "../bindings/CreatorType";
import { QueueBlock } from "../bindings/QueueBlock";
import type { TimedDropType } from "../bindings/TimedDropType";
import { minesDrop } from "../catalogue/campaign-progress.utils";
import { campaignsOf } from "../catalogue/catalogue.svelte";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import { matchesSearch } from "../search/search.utils";
import { CreatorBadgeFilter } from "./creator-badges.constants";

// ! One badge of a channel's event. `drop`: what the account has of it, none for the one kept for
// the event's first gifters, whose `places` it says.
export type CreatorBadgeType = {
  key: string;
  event: CampaignType;
  creator: CreatorType;
  title: string;
  image: string | undefined;
} & ({ drop: TimedDropType; places: null } | { drop: null; places: number });

export const creatorBadgeWatched = ({ drop }: CreatorBadgeType): boolean =>
  drop !== null && drop.required_minutes > 0;

export const creatorBadgeObtained = ({ drop }: CreatorBadgeType): boolean => drop?.claimed ?? false;

export const creatorBadgesOf = (account: AccountSnapshotType, now: number): CreatorBadgeType[] =>
  campaignsOf(account).flatMap((event): CreatorBadgeType[] => {
    const { creator } = event;

    if (!creator || Date.parse(event.ends_at) <= now) {
      return [];
    }

    const top = creator.top_supporters;

    return [
      ...event.drops
        .toSorted((a, b) => b.required_minutes - a.required_minutes)
        .map((drop) => ({
          key: drop.id,
          event,
          creator,
          title: drop.name,
          image: drop.benefits.at(0)?.image_url,
          drop,
          places: null,
        })),
      ...(top
        ? [
            {
              key: `${event.id}/${top.badge.set_id}`,
              event,
              creator,
              title: top.badge.title,
              image: top.badge.image_url,
              drop: null,
              places: top.places,
            },
          ]
        : []),
    ];
  });

const MATCHES: Record<CreatorBadgeFilter, (badge: CreatorBadgeType) => boolean> = {
  [CreatorBadgeFilter.WATCH]: (badge) => creatorBadgeWatched(badge) && !creatorBadgeObtained(badge),
  [CreatorBadgeFilter.SUB]: (badge) => !creatorBadgeWatched(badge) && !creatorBadgeObtained(badge),
  [CreatorBadgeFilter.OWNED]: creatorBadgeObtained,
  [CreatorBadgeFilter.ALL]: () => true,
};

export const matchingCreatorBadges = (
  badges: readonly CreatorBadgeType[],
  filter: CreatorBadgeFilter,
  needle: string,
): CreatorBadgeType[] =>
  badges.filter(
    (badge) =>
      MATCHES[filter](badge) &&
      (!needle ||
        [badge.title, badge.event.name, badge.creator.display_name, badge.creator.login].some(
          (name) => matchesSearch(name, needle),
        )),
  );

// ! The one farmed now, those whose channel is live, the others, the obtained ones last, each by its
// end.
export const sortedCreatorBadges = (
  account: AccountSnapshotType,
  badges: readonly CreatorBadgeType[],
): CreatorBadgeType[] => {
  const rank = (badge: CreatorBadgeType): number => {
    if (creatorBadgeObtained(badge)) {
      return 3;
    }

    if (badge.drop && minesDrop(account, badge.drop.id)) {
      return 0;
    }

    return badge.creator.live ? 1 : 2;
  };

  return badges.toSorted(
    (a, b) =>
      rank(a) - rank(b) ||
      Date.parse(a.event.ends_at) - Date.parse(b.event.ends_at) ||
      a.key.localeCompare(b.key),
  );
};

const bannedView = (): CampaignStateViewType => ({
  text: t.creator_badge_banned(),
  meaning: BadgeMeaning.ERROR,
  icon: IconName.LOCK,
  hint: t.ev_channel_banned_short(),
});

const badgeState = (
  account: AccountSnapshotType,
  badge: CreatorBadgeType,
  entry: AccountCampaignType,
  now: number,
): CampaignStateViewType | undefined => {
  const { queued } = entry;

  if (badge.drop && account.refused_claims.includes(badge.drop.id)) {
    return campaignStateView({ ...entry, state: CampaignState.CLAIM_FAILED }, now);
  }

  if (!creatorBadgeWatched(badge)) {
    return undefined;
  }

  if (queued?.blocked === QueueBlock.NO_LIVE_CHANNEL && badge.creator.banned) {
    return bannedView();
  }

  return queued
    ? (queueStateView(account, queued, now) ?? queueReasonView(queued.reason))
    : campaignStateView(entry, now);
};

export const creatorBadgeStates = (
  account: AccountSnapshotType,
  badges: readonly CreatorBadgeType[],
  now: number,
): Map<string, CampaignStateViewType> => {
  const events = [...new Set(badges.map(({ event }) => event))];
  const entries = new Map(
    [
      ...Object.values(accountCampaigns(account, events)).flat(),
      ...finishedCampaigns(account, events),
    ].map((entry) => [entry.campaign.id, entry]),
  );

  return new Map(
    badges.flatMap((badge): [string, CampaignStateViewType][] => {
      const entry = entries.get(badge.event.id);
      const state = entry && badgeState(account, badge, entry, now);

      return state ? [[badge.key, state]] : [];
    }),
  );
};

export const creatorBadgeCount = (accounts: readonly AccountSnapshotType[], now: number): number =>
  new Set(
    accounts.flatMap((account) =>
      matchingCreatorBadges(creatorBadgesOf(account, now), CreatorBadgeFilter.WATCH, "").map(
        ({ key }) => key,
      ),
    ),
  ).size;
