import { badgeKey } from "../lib/badges/badges.utils";
import type { GlobalBadgeType } from "../lib/bindings/GlobalBadgeType";
import { app } from "../lib/state/app.svelte";

export const openBadgeSheet = (badge: GlobalBadgeType, accountId: string | null): void => {
  app.campaignSheet = null;
  app.badgeSheet = { key: badgeKey(badge.set_id, badge.version_id), accountId };
};

export const closePlatformSheets = (): void => {
  app.badgeSheet = null;
};
