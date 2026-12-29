import { BesideFallback } from "../lib/bindings/BesideFallback";
import { EventCategory } from "../lib/bindings/EventCategory";
import { EventKind } from "../lib/bindings/EventKind";
import { MinerKind } from "../lib/bindings/MinerKind";
import type { MinerEventType } from "../lib/bindings/MinerEventType";
import { pointsEarnedIcon } from "../lib/events/event-reasons.utils";
import { TwitchPointsReason } from "../lib/events/events.constants";
import type { MiningOfType, MiningTypeFilterViewType } from "../lib/events/labels.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import { BadgeMeaning } from "../lib/badge-meanings.constants";

export const PLATFORM_EVENT_KIND_LABELS = {
  [EventKind.REWARD_REDEEMED]: () => t.event_kind_reward_redeemed(),
  [EventKind.SUPPORT_REDEEMED]: () => t.event_kind_support_redeemed(),
  [EventKind.SUPPORT_REDEEM_REFUSED]: () => t.event_kind_support_redeem_refused(),
  [EventKind.BONUS_CLAIMED]: () => t.event_kind_bonus_claimed(),
  [EventKind.PREDICTION_PLACED]: () => t.event_kind_prediction_placed(),
  [EventKind.PREDICTION_SKIPPED]: () => t.event_kind_prediction_skipped(),
  [EventKind.PREDICTION_RESULT]: () => t.event_kind_prediction_result(),
  [EventKind.BETTING_STOPPED]: () => t.event_kind_betting_stopped(),
  [EventKind.RAID_JOINED]: () => t.event_kind_raid_joined(),
  [EventKind.MOMENT_CLAIMED]: () => t.event_kind_moment_claimed(),
  [EventKind.STREAK_RECOVERED]: () => t.event_kind_streak_recovered(),
  [EventKind.MILESTONE_REACHED]: () => t.event_kind_milestone_reached(),
  [EventKind.OWNED_CAMPAIGN_UNFINISHABLE]: () => t.event_kind_owned_unfinishable(),
  [EventKind.STEAM_LINK_GONE]: () => t.event_kind_steam_link_gone(),
  [EventKind.STEAM_LINK_TAKEN]: () => t.event_kind_steam_link_taken(),
  [EventKind.GOAL_CONTRIBUTED]: () => t.event_kind_goal_contributed(),
  [EventKind.CHAT_MENTION]: () => t.event_kind_chat_mention(),
  [EventKind.CREATOR_BADGE_OBTAINED]: () => t.event_kind_creator_badge_obtained(),
  [EventKind.CREATOR_BADGE_READY]: () => t.event_kind_creator_badge_ready(),
  [EventKind.CREATOR_BADGE_LOST]: () => t.event_kind_creator_badge_lost(),
};

// ! « Farm badges & quests » on, an account farms both; one watch or event is a badge's or a quest's.
const farmsQuests = (of: MiningOfType): boolean => of.settings?.farm.masters.badges === true;

export const PLATFORM_MINER_TEXTS = {
  [MinerKind.BADGES]: (of: MiningOfType): string => {
    if (of.badgeless_quest) {
      return t.badge_mining_quests();
    }

    return farmsQuests(of) ? t.badges_and_quests() : t.badge_mining_badges();
  },
};

export const PLATFORM_CAMPAIGN_MINERS_TEXT = (): string => t.badge_mining_drops_badges();

export const PLATFORM_MINER_HINTS = {
  [MinerKind.BADGES]: (of: MiningOfType): string => {
    if (of.badgeless_quest) {
      return t.badge_hint_mining_quests();
    }

    return farmsQuests(of) ? t.badge_hint_mining_badges_and_quests() : t.badge_hint_mining_badges();
  },
};

export const PLATFORM_MINING_TYPE_FILTERS_AFTER_DROPS: MiningTypeFilterViewType[] = [
  {
    value: EventCategory.BADGES,
    label: () => t.badges_and_quests(),
    icon: IconName.AWARD,
    meaning: BadgeMeaning.BADGES,
  },
];

export const PLATFORM_MINING_TYPE_FILTERS_AFTER_POINTS: MiningTypeFilterViewType[] = [];

export const PLATFORM_KIND_GROUP_LABELS = {};

// ! Order pins each known reason code to a stable stats tone; any other code is hashed into the
// same palette instead of defaulting to one color.
export const PLATFORM_POINTS_REASONS: readonly string[] = Object.values(TwitchPointsReason);

const BESIDE_ICONS: Record<BesideFallback, IconName> = {
  [BesideFallback.POINTS_FLAT]: IconName.CHANNEL_POINTS,
  [BesideFallback.DROP_SLOW]: IconName.GIFT,
};

// ! A watch streak's bonus or recovery shows its flame; other points show their reason's icon; an
// information line, the kind of what it tells: badges, or what suffers when a Drop and channel points
// are watched side by side, the points or the Drop.
export const platformEventIcon = (event: MinerEventType): IconName | undefined => {
  const { kind, category, context } = event;
  const streakBonus =
    kind === EventKind.POINTS_EARNED && context.reason === TwitchPointsReason.WATCH_STREAK;

  if (streakBonus || kind === EventKind.STREAK_RECOVERED) {
    return IconName.WATCH_STREAK;
  }

  if (kind === EventKind.POINTS_EARNED) {
    return pointsEarnedIcon(context.reason);
  }

  if (kind !== EventKind.INFO) {
    return undefined;
  }

  if (category === EventCategory.BADGES) {
    return IconName.AWARD;
  }

  return context.beside_fallback && BESIDE_ICONS[context.beside_fallback];
};
