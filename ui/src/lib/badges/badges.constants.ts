import type { BadgeViewType } from "../badge-views.constants";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";
import { BadgeMeaning } from "../badge-meanings.constants";

export enum BadgeFilter {
  WATCH = "WATCH",
  SUB = "SUB",
  UPCOMING = "UPCOMING",
  OWNED = "OWNED",
  ALL = "ALL",
}

export const BADGE_FILTER_PARAM: TabGroupType<BadgeFilter> = {
  param: RouteParam.FILTER,
  slugs: {
    [BadgeFilter.WATCH]: "watch-time",
    [BadgeFilter.SUB]: "subscription",
    [BadgeFilter.UPCOMING]: "upcoming",
    [BadgeFilter.OWNED]: "unlocked",
    [BadgeFilter.ALL]: "all",
  },
};

// ! The badge cards' grid: columns of at least 300 px, 12 px apart, and a card's height before it is measured.
export const BADGE_CARD_GRID = { min: 300, gap: 12 };
export const BADGE_CARD_ESTIMATE_PX = 150;

// ! Every channel owner has the Broadcaster badge: listing it says nothing.
export const HIDDEN_BADGE_SETS: ReadonlySet<string> = new Set(["broadcaster"]);

export const NEW_BADGE_MS = 7 * 24 * 60 * 60 * 1000;

// ! A watch that opens a chest Twitch gives elsewhere: badge mining waits for this account to hold it.
export const CHEST_NOT_HELD_VIEW = {
  text: () => t.campaign_progress_sub_required(),
  meaning: BadgeMeaning.ATTENTION,
  icon: IconName.LOCK,
  hint: () => t.badge_hint_chest_not_held(),
} satisfies BadgeViewType;

// ! The journal's `reason` for a badge new in the account's collection, as the core sends it.
export const BADGE_OBTAINED_REASON = "BADGE_OBTAINED";
