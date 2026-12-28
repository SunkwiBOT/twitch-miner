import { PictureKind } from "../components/ui/picture.constants";
import type { BadgeRefType } from "../lib/bindings/BadgeRefType";
import { BenefitKind } from "../lib/bindings/BenefitKind";
import type { CampaignType } from "../lib/bindings/CampaignType";
import type { TimedDropType } from "../lib/bindings/TimedDropType";
import {
  CampaignState,
  type PlatformCampaignFacet,
  type PlatformCampaignState,
} from "../lib/accounts/campaign-groups.constants";
import type { AccountCampaignType } from "../lib/accounts/campaign-groups.utils";
import type { CampaignStateViewType, StateViewType } from "../lib/accounts/campaign-states.utils";
import type { OpenStateSettingType } from "../lib/accounts/left-out.utils";
import { FarmedFor } from "../lib/bindings/FarmedFor";
import type { QueueItemType } from "../lib/bindings/QueueItemType";
import { subsRequiredOf } from "../lib/accounts/drops.utils";
import {
  EQUIP_REFUSED_VIEW,
  EVOLUTION_OFF_VIEW,
  OWNED_VIEW,
  subRequiredText,
} from "../lib/badge-views.constants";
import { number } from "../lib/format.utils";
import { CHEST_NOT_HELD_VIEW } from "../lib/badges/badges.constants";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import { categoryMarker, strong } from "../lib/text.utils";
import { BadgeMeaning } from "../lib/badge-meanings.constants";
import { AccountSettingsSection } from "../lib/state/routes.constants";
import { openSetting } from "../lib/state/section-spy.svelte";
import { Page } from "../lib/state/state.constants";
import {
  EVOLUTIONS_SETTING_ROW,
  PLATFORM_CAMPAIGN_FACETS,
  RequirementFacet,
} from "./campaign-states";
import { dropDone, dropEvent, dropNeedsSub } from "./drops";

export type PlatformFacetValueType =
  | { facet: typeof PLATFORM_CAMPAIGN_FACETS.REQUIREMENT; value: RequirementFacet }
  | { facet: typeof PLATFORM_CAMPAIGN_FACETS.REWARD; value: BenefitKind };

const evolvesFrom = (campaign: CampaignType): BadgeRefType | undefined =>
  campaign.drops.find((drop) => drop.evolution && !drop.evolution.owned)?.evolution?.from;

// ! What the campaign's first reward left to a subscription asks for, among those the account farms.
const campaignSubs = (entry: AccountCampaignType | undefined): number =>
  entry ? subsRequiredOf(entry.campaign.drops.filter((drop) => !entry.excluded.has(drop.id))) : 1;

// ! The states a setting Twitch Miner alone has decides, and the way to it.
export const PLATFORM_STATE_SETTINGS: Partial<Record<CampaignState, OpenStateSettingType>> = {
  [CampaignState.EVOLUTIONS_OFF]: (accountId) =>
    openSetting(
      Page.ACCOUNT_SETTINGS,
      AccountSettingsSection.DROPS,
      EVOLUTIONS_SETTING_ROW,
      accountId,
    ),
};

export const PLATFORM_STATE_VIEWS: Record<PlatformCampaignState, StateViewType> = {
  [CampaignState.NOT_OFFERED]: {
    text: () => t.dashboard_queue_blocked_not_offered(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.RADIO,
    hint: () => t.badge_hint_blocked_not_offered(),
  },
  [CampaignState.OFFERS_UNREAD]: {
    text: () => t.dashboard_queue_blocked_offers_unread(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.RADIO,
    hint: () => t.badge_hint_blocked_offers_unread(),
  },
  [CampaignState.DROPS_HELD]: {
    text: () => t.dashboard_queue_blocked_drops_held(),
    meaning: BadgeMeaning.ERROR,
    icon: IconName.ALERT,
    hint: () => t.badge_hint_blocked_drops_held(),
  },
  [CampaignState.OWNED]: OWNED_VIEW,
  [CampaignState.EVOLUTIONS_OFF]: EVOLUTION_OFF_VIEW,
  [CampaignState.SUB_REQUIRED]: {
    text: (entry) => subRequiredText(campaignSubs(entry)),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.ALERT,
    hint: () => t.badge_hint_sub_only(),
  },
  [CampaignState.DONE_SUB_REQUIRED]: {
    text: (entry) => {
      const count = campaignSubs(entry);

      return count > 1
        ? t.campaign_state_done_subs_required({ count, formattedCount: strong(number(count)) })
        : t.campaign_state_done_sub_required();
    },
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.ALERT,
    hint: () => t.campaign_hint_done_sub_required(),
  },
  [CampaignState.EVOLUTION_LOCKED]: {
    text: () => t.campaign_state_evolution_locked(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.LOCK,
    hint: (entry) =>
      evolvesFrom(entry.campaign)
        ? t.badge_hint_evolution_locked({ badge: categoryMarker(0) })
        : t.badge_hint_evolution_unknown(),
    categories: (entry) => {
      const from = evolvesFrom(entry.campaign);

      return from
        ? [{ name: from.title, art: from.image_url, url: null, kind: PictureKind.TILE }]
        : [];
    },
  },
  [CampaignState.CHEST_NOT_HELD]: CHEST_NOT_HELD_VIEW,
  [CampaignState.EQUIP_REFUSED]: EQUIP_REFUSED_VIEW,
  [CampaignState.EVENT_TRIGGERED]: {
    text: () => t.campaign_state_event_triggered(),
    meaning: BadgeMeaning.LABEL,
    icon: IconName.CALENDAR,
    hint: () => t.campaign_hint_event_triggered(),
  },
  [CampaignState.PROGRESS_UNREAD]: {
    text: () => t.campaign_state_progress_unread(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.HELP,
    hint: () => t.campaign_hint_progress_unread(),
  },
};

// ! "100 %" only speaks of rewards the watch can give: with none, only the subscription is left.
export const unwatchedState = (drops: readonly TimedDropType[]): CampaignState | null => {
  const open = drops.filter((drop) => !dropDone(drop));

  if (open.length > 0 && open.every(dropEvent)) {
    return CampaignState.EVENT_TRIGGERED;
  }

  if (!drops.some(dropNeedsSub)) {
    return null;
  }

  return drops.some((drop) => drop.required_subs === 0)
    ? CampaignState.DONE_SUB_REQUIRED
    : CampaignState.SUB_REQUIRED;
};

export const PLATFORM_FACET_VALUES: readonly PlatformFacetValueType[] = [
  ...Object.values(RequirementFacet).map((value): PlatformFacetValueType => ({
    facet: PLATFORM_CAMPAIGN_FACETS.REQUIREMENT,
    value,
  })),
  ...Object.values(BenefitKind).map((value): PlatformFacetValueType => ({
    facet: PLATFORM_CAMPAIGN_FACETS.REWARD,
    value,
  })),
];

const requirementFacet = (drops: readonly TimedDropType[]): RequirementFacet => {
  if (drops.some(dropNeedsSub)) {
    return RequirementFacet.SUBSCRIPTION;
  }

  return drops.length > 0 && drops.every(dropEvent)
    ? RequirementFacet.EVENT
    : RequirementFacet.WATCH_TIME;
};

export const platformFacets = (entry: AccountCampaignType): PlatformFacetValueType[] => {
  const drops = entry.campaign.drops.filter((drop) => !entry.excluded.has(drop.id));
  const kinds = new Set(drops.flatMap((drop) => drop.benefits.map((b) => b.kind)));

  return [
    {
      // ! The account's own situation: a drop whose subscription it already holds asks for nothing more.
      facet: PLATFORM_CAMPAIGN_FACETS.REQUIREMENT,
      value: requirementFacet(drops),
    },
    ...[...kinds].map((value): PlatformFacetValueType => ({
      facet: PLATFORM_CAMPAIGN_FACETS.REWARD,
      value,
    })),
  ];
};

export const PLATFORM_FACET_TITLES: Record<PlatformCampaignFacet, () => string> = {
  [PLATFORM_CAMPAIGN_FACETS.REQUIREMENT]: () => t.rewards_filter_requirement(),
  [PLATFORM_CAMPAIGN_FACETS.REWARD]: () => t.rewards_filter_reward(),
};

const REQUIREMENT_LABELS: Record<RequirementFacet, () => string> = {
  [RequirementFacet.WATCH_TIME]: () => t.badges_filter_watch(),
  [RequirementFacet.SUBSCRIPTION]: () => t.badges_filter_sub(),
  [RequirementFacet.EVENT]: () => t.badges_filter_event(),
};

const REWARD_LABELS: Record<BenefitKind, () => string> = {
  [BenefitKind.BADGE]: () => t.reward_kind_badge(),
  [BenefitKind.EMOTE]: () => t.reward_kind_emote(),
  [BenefitKind.IN_GAME_ITEM]: () => t.reward_kind_item(),
  [BenefitKind.OTHER]: () => t.reward_kind_other(),
};

export const platformFacetLabel = (option: PlatformFacetValueType): { label: string } =>
  option.facet === PLATFORM_CAMPAIGN_FACETS.REQUIREMENT
    ? { label: REQUIREMENT_LABELS[option.value]() }
    : { label: REWARD_LABELS[option.value]() };

const FARMED_FOR_TEXTS: Record<FarmedFor, () => string> = {
  [FarmedFor.BOTH]: () => t.farm_farmed_both(),
  [FarmedFor.BADGES]: () => t.farm_farmed_badges(),
  [FarmedFor.DROPS]: () => t.farm_farmed_drops(),
};

// ! A queued campaign that gives items and a badge, and the side it is farmed for while a master
// switch is off. Both sides at once keeps the neutral meaning: no single type colour fits it.
const FARMED_FOR_MEANINGS: Record<FarmedFor, BadgeMeaning> = {
  [FarmedFor.BOTH]: BadgeMeaning.LABEL,
  [FarmedFor.BADGES]: BadgeMeaning.BADGES,
  [FarmedFor.DROPS]: BadgeMeaning.DROPS,
};

const FARMED_FOR_ICONS: Record<FarmedFor, IconName> = {
  [FarmedFor.BOTH]: IconName.GIFT,
  [FarmedFor.BADGES]: IconName.AWARD,
  [FarmedFor.DROPS]: IconName.GIFT,
};

// ! Farmed for its badge only because « Unlinked categories » keeps its Drops out, never because
// « Farm Drops » is off or an exclusion closes its Drops (the core tells which).
export const dropsKeptOutUnlinked = (item: QueueItemType): boolean => item.drops_unlinked === true;

export const farmedForView = (item: QueueItemType): CampaignStateViewType | null =>
  item.farmed_for
    ? {
        text: FARMED_FOR_TEXTS[item.farmed_for](),
        meaning: FARMED_FOR_MEANINGS[item.farmed_for],
        icon: FARMED_FOR_ICONS[item.farmed_for],
        hint: t.farm_farmed_hint({
          drops: strong(t.farm_master_drops()),
          badges: strong(t.farm_master_badges()),
        }),
      }
    : null;
