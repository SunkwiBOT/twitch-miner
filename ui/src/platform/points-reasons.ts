import { BadgeMeaning } from "../lib/badge-meanings.constants";
import { PointsReason } from "../lib/bindings/PointsReason";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import type { PointsReasonViewType, SharedPointsReasonType } from "../lib/points/points-reasons";

// ! DropsAlerts' support is told by the one « Support » badge (`SupportBadge`), never by a label.
export type PlatformBadgedReasonType = PointsReason.SUPPORT;

export const PLATFORM_POINTS_REASONS: Record<
  Exclude<PointsReason, SharedPointsReasonType | PlatformBadgedReasonType>,
  PointsReasonViewType
> = {
  [PointsReason.STREAK_BONUS]: {
    label: () => t.channel_points_reason_streak_bonus(),
    hint: () => t.channel_points_reason_streak_bonus_hint(),
    icon: IconName.WATCH_STREAK,
    meaning: BadgeMeaning.REASON,
  },
  [PointsReason.STREAK_AT_RISK]: {
    label: () => t.channel_points_reason_streak_at_risk(),
    hint: () => t.channel_points_reason_streak_at_risk_hint(),
    icon: IconName.WATCH_STREAK,
    meaning: BadgeMeaning.ATTENTION,
  },
  [PointsReason.GOAL]: {
    label: () => t.channel_points_reason_goal(),
    hint: () => t.channel_points_reason_goal_hint(),
    icon: IconName.TARGET,
    meaning: BadgeMeaning.REASON,
  },
  [PointsReason.DAILY_WATCH]: {
    label: () => t.channel_points_reason_daily_watch(),
    hint: () => t.channel_points_reason_daily_watch_hint(),
    icon: IconName.CALENDAR,
    meaning: BadgeMeaning.REASON,
  },
};
