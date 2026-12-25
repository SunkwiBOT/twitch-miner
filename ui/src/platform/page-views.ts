import type { Component } from "svelte";

import BadgeSheet from "../components/badges/BadgeSheet.svelte";
import BadgesCatalogue from "../components/badges/BadgesCatalogue.svelte";
import CreatorBadgesCatalogue from "../components/badges/CreatorBadgesCatalogue.svelte";
import AccountSpamPoints from "../components/account/AccountSpamPoints.svelte";
import SupportInfoDialog from "../components/support/SupportInfoDialog.svelte";
import { badgeList, loadBadges } from "../lib/badges/badges.svelte";
import { minableBadgeCount } from "../lib/badges/badges.utils";
import { creatorBadgeCount } from "../lib/badges/creator-badges.utils";
import type { PlacesPlatformType } from "../lib/accounts/places.utils";
import { CampaignKind } from "../lib/bindings/CampaignKind";
import type { SnapshotType } from "../lib/bindings/SnapshotType";
import { SlotsMode } from "../lib/bindings/SlotsMode";
import { campaignGivesBadge } from "../lib/catalogue/campaign.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import { app } from "../lib/state/app.svelte";
import { BadgeMeaning } from "../lib/badge-meanings.constants";
import type {
  AccountPanelPropsType,
  CatalogueKindType,
  PlatformAccountViewType,
  PlatformPageViewType,
} from "../lib/state/page-views";
import { Page } from "../lib/state/state.constants";
import { ticker } from "../lib/state/ticker.svelte";
import { linkMarker } from "../lib/text.utils";
import { PLATFORM_FAILING, PLATFORM_REFUSING } from "./errors";
import { farmNothingHint } from "./farm";
import { supportChannelOf } from "./support";

export const PLATFORM_PAGE_VIEWS: Partial<Record<Page, PlatformPageViewType>> = {};

export const PLATFORM_ACCOUNT_VIEWS: Partial<Record<Page, PlatformAccountViewType>> = {
  [Page.ACCOUNT_SPAM]: {
    component: AccountSpamPoints,
    label: () => t.nav_account_channel_points_spam(),
    after: Page.ACCOUNT_POINTS,
  },
};

// ! The badges, beside the Drops campaigns on the one « Drops & badges » page, and those of the
// channels' own events, counted apart: each shows in one channel's chat only.
export const PLATFORM_CATALOGUE_KINDS: CatalogueKindType[] = [
  {
    value: "badges",
    label: () => t.nav_kind_badges(),
    icon: IconName.AWARD,
    meaning: BadgeMeaning.BADGES,
    count: () => minableBadgeCount(badgeList.badges, ticker.now),
    component: BadgesCatalogue,
  },
  {
    value: "creator-badges",
    label: () => t.nav_kind_creator_badges(),
    icon: IconName.AWARD,
    meaning: BadgeMeaning.BADGES,
    count: () => creatorBadgeCount(app.snapshot?.accounts ?? [], ticker.now),
    component: CreatorBadgesCatalogue,
    apart: true,
  },
];

// ! A Drop beside the 2 credited points channels (`SlotsMode.TWO_POINTS_CHANNELS`); a badge quest
// or a channel's badge event takes one of them, as it needs a real watch.
export const PLATFORM_PLACES: PlacesPlatformType = {
  beside: {
    on: (account) => account.settings.slots_mode === SlotsMode.TWO_POINTS_CHANNELS,
    setting: () => t.slots_mode_two_points_title(),
  },
  shared: (campaign) => campaign.kind !== CampaignKind.DROPS,
  badge: campaignGivesBadge,
  supportLogin: supportChannelOf,
  farmOff: () =>
    t.overview_farm_off({
      drops: linkMarker(0),
      badges: linkMarker(1),
      creators: linkMarker(2),
    }),
  farmHalf: (account) => {
    const { drops, badges, creator_badges } = account.settings.farm.masters;

    if (drops === badges || creator_badges) {
      return null;
    }

    return drops
      ? {
          text: t.overview_farm_drops_only({ setting: linkMarker(0) }),
          setting: t.farm_master_badges(),
          off: "badges",
        }
      : {
          text: t.overview_farm_badges_only({ setting: linkMarker(0) }),
          setting: t.farm_master_drops(),
          off: "drops",
        };
  },
  farmNothing: farmNothingHint,
  unanswered: [PLATFORM_FAILING, PLATFORM_REFUSING],
};

export const PLATFORM_SHEETS: Component[] = [BadgeSheet];

// ! The account overview's own panels, after the shared ones.
export const PLATFORM_ACCOUNT_PANELS: Component<AccountPanelPropsType>[] = [];

export const PLATFORM_DIALOGS: Component[] = [SupportInfoDialog];

// ! Read once the vault opens, like the catalogue.
export const loadPlatformData = (snapshot: SnapshotType): void => {
  void loadBadges(snapshot.badges.read_at);
};
