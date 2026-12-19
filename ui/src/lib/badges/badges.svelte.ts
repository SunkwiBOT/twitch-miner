import { fetchBadges } from "../../platform/client";
import type { GlobalBadgeType } from "../bindings/GlobalBadgeType";
import { HIDDEN_BADGE_SETS } from "./badges.constants";

type BadgeListType = { badges: GlobalBadgeType[] };

export const badgeList: BadgeListType = $state({ badges: [] });

let asked: string | null = null;

export const loadBadges = async (revision: string | undefined): Promise<void> => {
  const key = revision ?? "";

  if (asked === key) {
    return;
  }

  asked = key;

  try {
    const { badges } = await fetchBadges();

    if (asked === key) {
      badgeList.badges = badges.filter((badge) => !HIDDEN_BADGE_SETS.has(badge.set_id));
    }
  } catch (e: unknown) {
    if (asked === key) {
      asked = null;
    }
  }
};
