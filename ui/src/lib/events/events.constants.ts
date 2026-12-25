import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { MinerKind } from "../bindings/MinerKind";
import { IconName } from "../icons.constants";
import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";
import { BadgeMeaning } from "../badge-meanings.constants";

// ! The Twitch `points-earned` reason codes the app treats specially
// (a dedicated label, icon, meaning, or bucket): kept to `string` on the wire
// since `context.reason` is an open external set, but each of these codes
// is written once here and read through `isTwitchPointsReason`.
export enum TwitchPointsReason {
  WATCH = "WATCH",
  WATCH_STREAK = "WATCH_STREAK",
  CLAIM = "CLAIM",
  RAID = "RAID",
  COMMUNITY_MOMENT_COMPLETE = "COMMUNITY_MOMENT_COMPLETE",
  PREDICTION = "PREDICTION",
  REFUND = "REFUND",
}

const TWITCH_POINTS_REASONS: ReadonlySet<string> = new Set(Object.values(TwitchPointsReason));

export const isTwitchPointsReason = (value: string): value is TwitchPointsReason =>
  TWITCH_POINTS_REASONS.has(value);

export const EVENT_MEANINGS: Record<EventKind, BadgeMeaning> = {
  [EventKind.INFO]: BadgeMeaning.LABEL,
  [EventKind.ERROR]: BadgeMeaning.ERROR,
  [EventKind.WATCH_STARTED]: BadgeMeaning.LABEL,
  [EventKind.WATCH_STOPPED]: BadgeMeaning.LABEL,
  [EventKind.DROP_PROGRESS]: BadgeMeaning.LABEL,
  [EventKind.DROP_CLAIMED]: BadgeMeaning.DONE,
  [EventKind.CAMPAIGN_FINISHED]: BadgeMeaning.DONE,
  [EventKind.DROP_READY]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_READY]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_SET_ASIDE]: BadgeMeaning.ATTENTION,
  [EventKind.OWNED_CAMPAIGN_UNFINISHABLE]: BadgeMeaning.ATTENTION,
  [EventKind.DROP_UNLINKED]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_UNLINKED]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_RETRIED]: BadgeMeaning.LABEL,
  [EventKind.POINTS_EARNED]: BadgeMeaning.DONE,
  [EventKind.POINTS_SPENT]: BadgeMeaning.LABEL,
  [EventKind.REWARD_REDEEMED]: BadgeMeaning.DONE,
  [EventKind.SUPPORT_REDEEMED]: BadgeMeaning.DONE,
  [EventKind.SUPPORT_REDEEM_REFUSED]: BadgeMeaning.ATTENTION,
  [EventKind.BONUS_CLAIMED]: BadgeMeaning.DONE,
  [EventKind.PREDICTION_PLACED]: BadgeMeaning.LABEL,
  [EventKind.PREDICTION_SKIPPED]: BadgeMeaning.LABEL,
  [EventKind.PREDICTION_RESULT]: BadgeMeaning.LABEL,
  [EventKind.BETTING_STOPPED]: BadgeMeaning.ATTENTION,
  [EventKind.STREAM_ONLINE]: BadgeMeaning.LIVE,
  [EventKind.STREAM_OFFLINE]: BadgeMeaning.OFF,
  [EventKind.RAID_JOINED]: BadgeMeaning.LABEL,
  [EventKind.MOMENT_CLAIMED]: BadgeMeaning.DONE,
  [EventKind.STREAK_RECOVERED]: BadgeMeaning.LABEL,
  [EventKind.MILESTONE_REACHED]: BadgeMeaning.DONE,
  [EventKind.GOAL_CONTRIBUTED]: BadgeMeaning.LABEL,
  [EventKind.CHAT_MENTION]: BadgeMeaning.LABEL,
  [EventKind.CREATOR_BADGE_OBTAINED]: BadgeMeaning.DONE,
  [EventKind.CREATOR_BADGE_READY]: BadgeMeaning.ATTENTION,
  [EventKind.CREATOR_BADGE_LOST]: BadgeMeaning.ATTENTION,
  [EventKind.SESSION_EXPIRED]: BadgeMeaning.ERROR,
  [EventKind.LOGIN_COMPLETED]: BadgeMeaning.DONE,
  [EventKind.LOGIN_REFRESHED]: BadgeMeaning.DONE,
  [EventKind.UPDATE_AVAILABLE]: BadgeMeaning.NEW,
  [EventKind.VERSION_UPDATED]: BadgeMeaning.DONE,
  [EventKind.PAUSED]: BadgeMeaning.PAUSED,
  [EventKind.RESUMED]: BadgeMeaning.ACTIVE,
  [EventKind.STEAM_LINK_GONE]: BadgeMeaning.ATTENTION,
  [EventKind.STEAM_LINK_TAKEN]: BadgeMeaning.LABEL,
};

export const EVENT_ICONS: Record<EventKind, IconName> = {
  [EventKind.INFO]: IconName.BELL,
  [EventKind.ERROR]: IconName.ALERT,
  [EventKind.WATCH_STARTED]: IconName.EYE,
  [EventKind.WATCH_STOPPED]: IconName.EYE_OFF,
  [EventKind.DROP_PROGRESS]: IconName.CLOCK,
  [EventKind.DROP_CLAIMED]: IconName.GIFT,
  [EventKind.CAMPAIGN_FINISHED]: IconName.CHECK,
  [EventKind.DROP_READY]: IconName.GIFT,
  [EventKind.CAMPAIGN_READY]: IconName.GIFT,
  [EventKind.CAMPAIGN_SET_ASIDE]: IconName.CLOCK,
  [EventKind.OWNED_CAMPAIGN_UNFINISHABLE]: IconName.HOURGLASS,
  [EventKind.DROP_UNLINKED]: IconName.LINK,
  [EventKind.CAMPAIGN_UNLINKED]: IconName.LINK,
  [EventKind.CAMPAIGN_RETRIED]: IconName.REFRESH,
  [EventKind.POINTS_EARNED]: IconName.CHANNEL_POINTS,
  [EventKind.POINTS_SPENT]: IconName.CHANNEL_POINTS,
  [EventKind.REWARD_REDEEMED]: IconName.ZAP,
  [EventKind.SUPPORT_REDEEMED]: IconName.STAR,
  [EventKind.SUPPORT_REDEEM_REFUSED]: IconName.STAR,
  [EventKind.BONUS_CLAIMED]: IconName.CHANNEL_POINTS,
  [EventKind.PREDICTION_PLACED]: IconName.TARGET,
  [EventKind.PREDICTION_SKIPPED]: IconName.MINUS,
  [EventKind.PREDICTION_RESULT]: IconName.TROPHY,
  [EventKind.BETTING_STOPPED]: IconName.PAUSE,
  [EventKind.STREAM_ONLINE]: IconName.RADIO,
  [EventKind.STREAM_OFFLINE]: IconName.TV,
  [EventKind.RAID_JOINED]: IconName.ZAP,
  [EventKind.MOMENT_CLAIMED]: IconName.STAR,
  [EventKind.STREAK_RECOVERED]: IconName.FLAME,
  [EventKind.MILESTONE_REACHED]: IconName.TARGET,
  [EventKind.GOAL_CONTRIBUTED]: IconName.TARGET,
  [EventKind.CHAT_MENTION]: IconName.AT,
  [EventKind.CREATOR_BADGE_OBTAINED]: IconName.AWARD,
  [EventKind.CREATOR_BADGE_READY]: IconName.AWARD,
  [EventKind.CREATOR_BADGE_LOST]: IconName.AWARD,
  [EventKind.SESSION_EXPIRED]: IconName.LOGOUT,
  [EventKind.LOGIN_COMPLETED]: IconName.LOG_IN,
  [EventKind.LOGIN_REFRESHED]: IconName.REFRESH,
  [EventKind.UPDATE_AVAILABLE]: IconName.IMPORT,
  [EventKind.VERSION_UPDATED]: IconName.CHECK,
  [EventKind.PAUSED]: IconName.PAUSE,
  [EventKind.RESUMED]: IconName.PLAY,
  [EventKind.STEAM_LINK_GONE]: IconName.STEAM,
  [EventKind.STEAM_LINK_TAKEN]: IconName.STEAM,
};

export const MINER_MEANINGS: Record<MinerKind, BadgeMeaning> = {
  [MinerKind.DROPS]: BadgeMeaning.DROPS,
  [MinerKind.BADGES]: BadgeMeaning.BADGES,
  [MinerKind.POINTS]: BadgeMeaning.POINTS,
};

export const MINER_ICONS: Record<MinerKind, IconName> = {
  [MinerKind.DROPS]: IconName.GIFT,
  [MinerKind.BADGES]: IconName.AWARD,
  [MinerKind.POINTS]: IconName.CHANNEL_POINTS,
};

export const MINING_TYPE_ALL = "ALL";

export type MiningTypeFilterType = EventCategory | typeof MINING_TYPE_ALL;

export const MINING_TYPE_PARAM: TabGroupType<MiningTypeFilterType> = {
  param: RouteParam.MINING,
  slugs: {
    [MINING_TYPE_ALL]: "all",
    [EventCategory.DROPS]: "drops",
    [EventCategory.BADGES]: "badges",
    [EventCategory.POINTS]: "points",
    [EventCategory.OTHER]: "other",
  },
};

export enum KindGroup {
  DROPS = "DROPS",
  POINTS = "POINTS",
  WATCH = "WATCH",
  GENERIC = "GENERIC",
  OTHER = "OTHER",
}

export const KIND_GROUPS: { group: KindGroup; kinds: EventKind[]; categories: EventCategory[] }[] =
  [
    {
      group: KindGroup.DROPS,
      kinds: [
        EventKind.DROP_PROGRESS,
        EventKind.DROP_CLAIMED,
        EventKind.CAMPAIGN_FINISHED,
        EventKind.CREATOR_BADGE_OBTAINED,
        EventKind.CREATOR_BADGE_READY,
        EventKind.CREATOR_BADGE_LOST,
        EventKind.DROP_READY,
        EventKind.CAMPAIGN_READY,
        EventKind.CAMPAIGN_SET_ASIDE,
        EventKind.CAMPAIGN_RETRIED,
        EventKind.OWNED_CAMPAIGN_UNFINISHABLE,
        EventKind.DROP_UNLINKED,
        EventKind.CAMPAIGN_UNLINKED,
      ],
      categories: [EventCategory.DROPS, EventCategory.BADGES],
    },
    {
      group: KindGroup.POINTS,
      kinds: [
        EventKind.POINTS_EARNED,
        EventKind.POINTS_SPENT,
        EventKind.REWARD_REDEEMED,
        EventKind.SUPPORT_REDEEMED,
        EventKind.SUPPORT_REDEEM_REFUSED,
        EventKind.BONUS_CLAIMED,
        EventKind.PREDICTION_PLACED,
        EventKind.PREDICTION_SKIPPED,
        EventKind.PREDICTION_RESULT,
        EventKind.BETTING_STOPPED,
        EventKind.CHAT_MENTION,
        EventKind.RAID_JOINED,
        EventKind.MOMENT_CLAIMED,
        EventKind.STREAK_RECOVERED,
        EventKind.STREAM_ONLINE,
        EventKind.STREAM_OFFLINE,
        EventKind.MILESTONE_REACHED,
        EventKind.GOAL_CONTRIBUTED,
      ],
      categories: [EventCategory.POINTS],
    },
    {
      group: KindGroup.WATCH,
      kinds: [EventKind.WATCH_STARTED, EventKind.WATCH_STOPPED],
      categories: [EventCategory.DROPS, EventCategory.BADGES, EventCategory.POINTS],
    },
    {
      group: KindGroup.GENERIC,
      kinds: [EventKind.INFO, EventKind.ERROR],
      categories: [
        EventCategory.DROPS,
        EventCategory.BADGES,
        EventCategory.POINTS,
        EventCategory.OTHER,
      ],
    },
    {
      group: KindGroup.OTHER,
      kinds: [
        EventKind.SESSION_EXPIRED,
        EventKind.LOGIN_COMPLETED,
        EventKind.LOGIN_REFRESHED,
        EventKind.UPDATE_AVAILABLE,
        EventKind.VERSION_UPDATED,
        EventKind.PAUSED,
        EventKind.RESUMED,
        EventKind.STEAM_LINK_GONE,
        EventKind.STEAM_LINK_TAKEN,
      ],
      categories: [EventCategory.OTHER],
    },
  ];

// ! Journal lines kept out of the recent events, as the core keeps them out of its own list.
export const POINTS_ROUTINE: ReadonlySet<EventKind> = new Set([
  EventKind.POINTS_EARNED,
  EventKind.POINTS_SPENT,
  EventKind.PREDICTION_SKIPPED,
]);
