import type {
  FarmMasterViewType,
  FarmRowViewType,
  PinnedChoiceType,
} from "../lib/accounts/farm.utils";
import { pinnedOnlyHint, withOtherRowsOn } from "../lib/accounts/farm.utils";
import type { QueueBlockViewType, SharedQueueBlockType } from "../lib/accounts/accounts.utils";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import { QueueBlock } from "../lib/bindings/QueueBlock";
import type { QueueItemType } from "../lib/bindings/QueueItemType";
import { CampaignKind } from "../lib/bindings/CampaignKind";
import type { CampaignType } from "../lib/bindings/CampaignType";
import { campaignGivesBadge, dropGivesBadge } from "../lib/catalogue/campaign.utils";
import type { CategoryEntryType } from "../lib/bindings/CategoryEntryType";
import { SlotsMode } from "../lib/bindings/SlotsMode";
import type { AccountSettingsType } from "../lib/bindings/AccountSettingsType";
import { FarmRowKind } from "../lib/bindings/FarmRowKind";
import { MinerKind } from "../lib/bindings/MinerKind";
import { t } from "../lib/i18n/i18n.svelte";
import { number } from "../lib/format.utils";
import { IconName } from "../lib/icons.constants";
import { app } from "../lib/state/app.svelte";
import { navigateTab } from "../lib/state/router";
import { AccountDropsTab, ACCOUNT_DROPS_TAB_PARAM } from "../lib/state/routes.constants";
import { Page } from "../lib/state/state.constants";
import { openChannelList, openFarmRow } from "../lib/accounts/farm-switches";
import { showSpotlight } from "../lib/spotlight.svelte";
import { noSteamAccount, steamLinksOf, steamOwnedGames } from "../lib/steam.utils";
import { linkMarker, strong, type TextLinkType } from "../lib/text.utils";
import { maxWatchedChannelsParams } from "../lib/accounts/slots.utils";

// ! The games of the account's linked Steam accounts, a priority category among them marked owned.
export const PLATFORM_STEAM_OWNED = (account: AccountSnapshotType): CategoryEntryType[] =>
  app.snapshot ? steamOwnedGames(app.snapshot, account.settings.steam_links) : [];

const PINNED_CAMPAIGNS: PinnedChoiceType = {
  all: () => t.farm_pinned_all_campaigns(),
  only: () => t.farm_pinned_only_campaigns(),
  onlyHint: () => t.farm_pinned_only_campaigns_hint(),
};

const PINNED_LINKED: PinnedChoiceType = {
  ...PINNED_CAMPAIGNS,
  onlyHint: (farm) => pinnedOnlyHint(farm, PLATFORM_FARM_ROWS),
};

const PINNED_BADGES: PinnedChoiceType = {
  all: () => t.farm_pinned_all_badges(),
  only: () => t.farm_pinned_only_badges(),
  onlyHint: (farm) => withOtherRowsOn(t.farm_pinned_only_badges_hint(), farm, PLATFORM_FARM_ROWS),
};

// ! « Copy from another account », Drops & badges side: what it farms, its
// exclusions and the Steam accounts it takes the games of.
export const copyFarmSettings = (
  settings: AccountSettingsType,
  copied: AccountSettingsType,
): void => {
  settings.farm = structuredClone(copied.farm);
  settings.drops = structuredClone(copied.drops);
  settings.badges = structuredClone(copied.badges);
  settings.exclusions = structuredClone(copied.exclusions);
  settings.steam_links = [...copied.steam_links];
};

// ! The two lists of channels whose creator badges are farmed, by the names of their rows: the
// account's own opens that list; what it follows opens its row, as Twitch lists the channels of
// whoever is signed in there, not this account's.
export const creatorListLinks = (accountId: string): TextLinkType[] => [
  { label: t.farm_row_my_channels(), open: () => openChannelList(accountId) },
  {
    label: t.farm_row_followed_channels(),
    open: () => openFarmRow(accountId, FarmRowKind.FOLLOWED_CHANNELS),
  },
];

const ofGame = (campaign: CampaignType): boolean => campaign.creator === undefined;

const givesItems = (campaign: CampaignType): boolean =>
  campaign.kind === CampaignKind.DROPS && campaign.drops.some((drop) => !dropGivesBadge(drop));

export const PLATFORM_FARM_MASTERS: readonly FarmMasterViewType[] = [
  {
    key: "drops",
    miner: MinerKind.DROPS,
    label: () => t.farm_master_drops(),
    hint: () => t.farm_master_drops_hint(),
    takes: (campaign) => ofGame(campaign) && givesItems(campaign),
  },
  {
    key: "badges",
    miner: MinerKind.BADGES,
    label: () => t.farm_master_badges(),
    hint: () => t.farm_master_badges_hint(),
    takes: (campaign) => ofGame(campaign) && campaignGivesBadge(campaign),
  },
  {
    key: "creator_badges",
    miner: MinerKind.BADGES,
    label: () => t.farm_master_creator_badges(),
    hint: () =>
      `${t.farm_master_creator_badges_hint({ list: linkMarker(0), followed: linkMarker(1) })} ${t.creator_badges_only_in_chat()}`,
    links: creatorListLinks,
    takes: (campaign) => campaign.creator !== undefined,
  },
];

export const PLATFORM_FARM_ROWS: Record<FarmRowKind, FarmRowViewType> = {
  [FarmRowKind.PRIORITY_CATEGORIES]: {
    icon: IconName.STAR,
    label: () => t.farm_row_priority_categories(),
    hint: () => t.farm_row_priority_categories_hint(),
    detail: (account) =>
      t.farm_priority_count({
        count: strong(number(account.settings.farm.priority_categories.length)),
      }),
    beta: false,
    pinned: null,
    setAsideByPins: true,
    // ! Any campaign of a listed category, drops-only, badges-only or both: stopped only once
    // both masters are off.
    master: ["drops", "badges"],
    goto: {
      label: () => t.drops_tab_priorities_exclusions(),
      open: (account) => {
        navigateTab(
          Page.ACCOUNT_DROPS,
          ACCOUNT_DROPS_TAB_PARAM,
          AccountDropsTab.PRIORITIES_EXCLUSIONS,
          account.id,
        );
        void showSpotlight(["[data-priority-categories]"]);
      },
    },
  },
  [FarmRowKind.STEAM_GAMES]: {
    icon: IconName.STEAM,
    label: () => t.farm_row_steam_games(),
    hint: () => t.farm_row_steam_games_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: true,
    // ! An owned game's category, drops-only, badges-only or both: stopped only once both masters
    // are off.
    master: ["drops", "badges"],
    // ! Off while the account takes the games of no Steam account; its choice sits under it.
    unavailable: (account) =>
      app.snapshot && steamLinksOf(app.snapshot, account.settings.steam_links).length === 0
        ? noSteamAccount(app.snapshot)
        : null,
  },
  [FarmRowKind.SUBSCRIBER_ONLY]: {
    icon: IconName.VERIFIED,
    label: () => t.farm_row_subscriber_only(),
    hint: () => t.farm_row_subscriber_only_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: true,
    master: "drops",
  },
  [FarmRowKind.BADGES]: {
    icon: IconName.AWARD,
    label: () => t.farm_row_badges(),
    hint: () => t.farm_row_badges_hint(),
    beta: true,
    pinned: PINNED_BADGES,
    setAsideByPins: false,
    master: "badges",
  },
  [FarmRowKind.MY_CHANNELS]: {
    icon: IconName.LIST,
    label: () => t.farm_row_my_channels(),
    hint: () =>
      `${t.farm_row_my_channels_hint({ list: linkMarker(0) })} ${t.creator_badges_only_in_chat()}`,
    links: (accountId) => creatorListLinks(accountId).slice(0, 1),
    beta: true,
    pinned: null,
    setAsideByPins: false,
    master: "creator_badges",
  },
  [FarmRowKind.FOLLOWED_CHANNELS]: {
    icon: IconName.USERS,
    label: () => t.farm_row_followed_channels(),
    hint: () => `${t.farm_row_followed_channels_hint()} ${t.creator_badges_only_in_chat()}`,
    beta: true,
    pinned: null,
    setAsideByPins: false,
    master: "creator_badges",
  },
  [FarmRowKind.IN_GAME_ITEMS]: {
    icon: IconName.PACKAGE,
    label: () => t.farm_row_in_game_items(),
    hint: () => t.farm_row_in_game_items_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.EMOTES]: {
    icon: IconName.SMILE_PLUS,
    label: () => t.farm_row_emotes(),
    hint: () => t.farm_row_emotes_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.LINKED]: {
    icon: IconName.LINK,
    label: () => t.farm_row_linked(),
    hint: () => t.farm_row_linked_hint(),
    beta: false,
    pinned: PINNED_LINKED,
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.UNLINKED]: {
    icon: IconName.GIFT,
    label: () => t.farm_row_unlinked(),
    hint: () => t.farm_row_unlinked_hint(),
    beta: false,
    pinned: {
      ...PINNED_CAMPAIGNS,
      priority: {
        label: () => t.farm_unlinked_priority_only(),
        hint: () =>
          t.farm_unlinked_priority_only_hint({ row: strong(t.farm_row_priority_categories()) }),
      },
    },
    setAsideByPins: false,
    master: "drops",
  },
};

// ! The three watch-slot options, in the order the cards show them.
export const PLATFORM_SLOTS_MODES = [
  {
    value: SlotsMode.TWO_POINTS_CHANNELS,
    title: () => t.slots_mode_two_points_title(),
    description: () => t.slots_mode_two_points_hint(maxWatchedChannelsParams()),
    summary: () => t.slots_summary_two_points(maxWatchedChannelsParams()),
  },
  {
    value: SlotsMode.ONE_POINTS_CHANNEL,
    title: () => t.slots_mode_one_point_title(),
    description: () => t.slots_mode_one_point_hint(),
    // ! The campaign's own channel takes one of the credited places, the rest go to points.
    summary: () => {
      const watched = maxWatchedChannelsParams();

      return t.slots_summary_one_point({
        ...watched,
        formattedPointsChannels: strong(watched.maxWatchedChannels - 1),
      });
    },
  },
  {
    value: SlotsMode.SINGLE_CHANNEL,
    title: () => t.slots_mode_single_title(),
    description: () => t.slots_mode_single_hint(),
    summary: () => t.slots_summary_single(),
  },
];

// ! Every master switch off: the hint names each one, a link to it (`masterLinks`).
export const farmNothingHint = (): string =>
  t.overview_farm_nothing({
    drops: linkMarker(0),
    badges: linkMarker(1),
    creators: linkMarker(2),
    points: linkMarker(3),
  });

// ! What keeps a campaign waiting on Twitch alone, beside the shared reasons.
export const PLATFORM_QUEUE_BLOCKS: Record<
  Exclude<QueueBlock, SharedQueueBlockType>,
  QueueBlockViewType
> = {
  [QueueBlock.NOT_OFFERED]: {
    label: () => t.dashboard_queue_blocked_not_offered(),
    hint: () => t.badge_hint_blocked_not_offered(),
  },
  [QueueBlock.OFFERS_UNREAD]: {
    label: () => t.dashboard_queue_blocked_offers_unread(),
    hint: () => t.badge_hint_blocked_offers_unread(),
  },
  [QueueBlock.DROPS_HELD]: {
    label: () => t.dashboard_queue_blocked_drops_held(),
    hint: () => t.badge_hint_blocked_drops_held(),
  },
};

// ! `SlotsMode::SingleChannel` hysteresis on a channel's streak bonus: the minutes left on it.
export const singlePointsPriorityHint = (item: QueueItemType): string =>
  item.streak_bonus_finish_in !== undefined
    ? t.queue_hint_single_channel_streak_bonus({ minutes: strong(item.streak_bonus_finish_in) })
    : "";
