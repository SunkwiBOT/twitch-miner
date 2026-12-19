import type { Component } from "svelte";

import BadgeSheet from "../components/badges/BadgeSheet.svelte";
import BadgesCatalogue from "../components/badges/BadgesCatalogue.svelte";
import AccountSpamPoints from "../components/account/AccountSpamPoints.svelte";
import SupportInfoDialog from "../components/support/SupportInfoDialog.svelte";
import { badgeList, loadBadges } from "../lib/badges/badges.svelte";
import { minableBadgeCount } from "../lib/badges/badges.utils";
import type { PlacesPlatformType } from "../lib/accounts/places.utils";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import { CampaignKind } from "../lib/bindings/CampaignKind";
import type { SnapshotType } from "../lib/bindings/SnapshotType";
import { SlotsMode } from "../lib/bindings/SlotsMode";
import { campaignGivesBadge } from "../lib/catalogue/campaign.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import { BadgeMeaning } from "../lib/badge-meanings.constants";
import type {
  CatalogueKindType,
  PlatformAccountViewType,
  PlatformPageViewType,
} from "../lib/state/page-views";
import { app } from "../lib/state/app.svelte";
import { Page } from "../lib/state/state.constants";
import { ticker } from "../lib/state/ticker.svelte";
import { strong } from "../lib/text.utils";

export const PLATFORM_PAGE_VIEWS: Partial<Record<Page, PlatformPageViewType>> = {};

export const PLATFORM_ACCOUNT_VIEWS: Partial<Record<Page, PlatformAccountViewType>> = {
  [Page.ACCOUNT_SPAM]: {
    component: AccountSpamPoints,
    label: () => t.nav_account_channel_points_spam(),
    after: Page.ACCOUNT_POINTS,
  },
};

// ! The badges, beside the Drops campaigns on the one « Drops & badges » page.
export const PLATFORM_CATALOGUE_KINDS: CatalogueKindType[] = [
  {
    value: "badges",
    label: () => t.nav_kind_badges(),
    icon: IconName.AWARD,
    meaning: BadgeMeaning.BADGES,
    count: () => minableBadgeCount(badgeList.badges, ticker.now),
    component: BadgesCatalogue,
  },
];

// ! A Drop beside the 2 credited points channels (`SlotsMode.TWO_POINTS_CHANNELS`); a badge quest
// takes one of them, as it needs a real watch.
export const PLATFORM_PLACES: PlacesPlatformType = {
  beside: {
    on: (account) => account.settings.slots_mode === SlotsMode.TWO_POINTS_CHANNELS,
    setting: () => t.slots_mode_two_points_title(),
  },
  shared: (campaign) => campaign.kind === CampaignKind.QUEST,
  badge: campaignGivesBadge,
  supportLogin: () => app.snapshot?.support_channel ?? null,
  farmOff: () =>
    t.overview_farm_off({
      drops: strong(t.farm_master_drops()),
      badges: strong(t.farm_master_badges()),
    }),
  farmHalf: (account) => {
    const { drops, badges } = account.settings.farm.masters;

    if (drops === badges) {
      return null;
    }

    return drops
      ? t.overview_farm_drops_only({ setting: strong(t.farm_master_badges()) })
      : t.overview_farm_badges_only({ setting: strong(t.farm_master_drops()) });
  },
  farmNothing: () =>
    t.overview_farm_nothing({
      drops: strong(t.farm_master_drops()),
      badges: strong(t.farm_master_badges()),
      points: strong(t.farm_master_points()),
    }),
};

export const PLATFORM_SHEETS: Component[] = [BadgeSheet];

// ! The account overview's own panels, after the shared ones.
export const PLATFORM_ACCOUNT_PANELS: Component<{ account: AccountSnapshotType }>[] = [];

export const PLATFORM_DIALOGS: Component[] = [SupportInfoDialog];

// ! Read once the vault opens, like the catalogue.
export const loadPlatformData = (snapshot: SnapshotType): void => {
  void loadBadges(snapshot.badges.read_at);
};
