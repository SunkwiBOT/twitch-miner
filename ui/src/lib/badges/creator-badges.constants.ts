import { type BadgeViewType, OWNED_VIEW } from "../badge-views.constants";
import { t } from "../i18n/i18n.svelte";
import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";

export enum CreatorBadgeFilter {
  WATCH = "WATCH",
  SUB = "SUB",
  OWNED = "OWNED",
  ALL = "ALL",
}

export const CREATOR_BADGE_FILTER_PARAM: TabGroupType<CreatorBadgeFilter> = {
  param: RouteParam.FILTER,
  slugs: {
    [CreatorBadgeFilter.WATCH]: "watch-time",
    [CreatorBadgeFilter.SUB]: "subscription",
    [CreatorBadgeFilter.OWNED]: "unlocked",
    [CreatorBadgeFilter.ALL]: "all",
  },
};

// ! Its own word: a language may have another gender for a badge than for a reward.
export const BADGE_OWNED_VIEW = {
  ...OWNED_VIEW,
  text: () => t.creator_badge_owned(),
} satisfies BadgeViewType;

export const CREATOR_BADGE_CARD_ESTIMATE_PX = 170;
