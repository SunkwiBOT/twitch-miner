import AccountBadges from "../components/account/AccountBadges.svelte";
import AccountDailyBadges from "../components/account/AccountDailyBadges.svelte";
import DropsSteamTab from "../components/account/drops/DropsSteamTab.svelte";
import { PlatformDropsTab } from "../lib/accounts/accounts.constants";
import type { DropsPlatformTabType, OrderColumnType } from "../lib/accounts/drops-platform.types";
import { badgeList } from "../lib/badges/badges.svelte";
import { ownedBadges } from "../lib/badges/badges.utils";
import { campaignGivesBadge } from "../lib/catalogue/campaign.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import { app } from "../lib/state/app.svelte";
import type { CampaignKindType, FinishedCampaignLinkType } from "../lib/state/page-views";
import { AccountDropsTab } from "../lib/state/routes.constants";
import { steamOwnedGames } from "../lib/steam.utils";

// ! The badges the account owns, and the Steam accounts whose games join the « Owned Steam
// games » row of the accounts that choose them (counted: the account's own Twitch games among them).
export const PLATFORM_ACCOUNT_DROPS_TABS: DropsPlatformTabType[] = [
  {
    value: PlatformDropsTab.COLLECTION,
    after: AccountDropsTab.INVENTORY,
    label: () => t.nav_tab_collection(),
    icon: IconName.AWARD,
    count: (account) => ownedBadges(account, badgeList.badges).length,
    component: AccountBadges,
    dropsOnly: true,
  },
  {
    value: PlatformDropsTab.STEAM,
    after: AccountDropsTab.PRIORITIES_EXCLUSIONS,
    label: () => t.steam_tab(),
    count: (account) =>
      (app.snapshot ? steamOwnedGames(app.snapshot, account.settings.steam_links).length : 0) ||
      undefined,
    component: DropsSteamTab,
    // ! A Steam library only feeds the Drops order's « Owned Steam games » row.
    dropsOnly: true,
  },
];

// ! The account's own inventory is its Twitch one: the tab carries the Twitch mark, as Kick's
// carries Kick's, so an account with both platforms never confuses the two.
export const PLATFORM_INVENTORY_ICON = IconName.TWITCH;

// ! Each campaign is a Drops one or a badges one: one giving a badge, a quest or a campaign with
// both is a badges one.
export const PLATFORM_CAMPAIGN_KINDS: CampaignKindType[] = [
  {
    value: "badges",
    label: () => t.nav_kind_badges(),
    icon: IconName.AWARD,
    matches: campaignGivesBadge,
  },
];

// ! A finished campaign's line offers the Collection too: Twitch credits some badges without
// going through a campaign this app catalogues at all (a sub, bits or Creator Badge Drops
// event), so the Inventory alone never tells the account's whole badge collection.
export const PLATFORM_FINISHED_LINK: FinishedCampaignLinkType = {
  value: PlatformDropsTab.COLLECTION,
  label: () => t.nav_tab_collection(),
  icon: IconName.AWARD,
};

// ! The middle column of the farm order tab: the badges watched each day, only while the account
// has some (its unlock notices come from those same goals).
export const PLATFORM_ORDER_COLUMN: OrderColumnType | null = {
  component: AccountDailyBadges,
  shown: (account) => account.daily_watches.length > 0,
};
