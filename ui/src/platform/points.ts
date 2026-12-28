import type { Component } from "svelte";

import LiveUpdatesBadge from "../components/account/points/LiveUpdatesBadge.svelte";
import LiveUpdatesCount from "../components/account/points/LiveUpdatesCount.svelte";
import MilestoneReachedBadge from "../components/account/points/MilestoneReachedBadge.svelte";
import StreakAtRiskBadge from "../components/account/points/StreakAtRiskBadge.svelte";
import SupportProgress from "../components/account/points/SupportProgress.svelte";
import { streamerView } from "../lib/accounts/streamer-view.utils";
import type {
  StreamerBadgePropsType,
  StreamerListNotePropsType,
} from "../lib/accounts/streamer-slots.types";
import { MilestoneKind } from "../lib/bindings/MilestoneKind";
import { PointsPause } from "../lib/bindings/PointsPause";
import { PointsReason } from "../lib/bindings/PointsReason";
import { PointsRule } from "../lib/bindings/PointsRule";
import { BALANCE_RULE } from "../lib/points/balance-rule";
import { subscriberPriorityHint } from "../lib/points/points.utils";
import type {
  PointsFallbackViewType,
  PointsRuleViewType,
  PointsSupportViewType,
} from "../lib/points/viewing-order";
import { TWITCH_BONUS_CHEST_MINUTES } from "../lib/points/points.constants";
import { SUB_POINTS_MULTIPLIERS } from "./platform.constants";
import { number, points } from "../lib/format.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { strong } from "../lib/text.utils";
import { IconName } from "../lib/icons.constants";
import type { MilestoneKindSpecType } from "../lib/points/milestones.utils";

// ! A streamer row's own badges, between the watching and the paused ones.
export const PLATFORM_STREAMER_BADGES: Component<StreamerBadgePropsType>[] = [
  StreakAtRiskBadge,
  MilestoneReachedBadge,
  LiveUpdatesBadge,
];

// ! In the channel list's header: how many channels ask for Twitch's live updates, against the ones
// it sends them for.
export const PLATFORM_STREAMER_LIST_NOTES: Component<StreamerListNotePropsType>[] = [
  LiveUpdatesCount,
];

export const PLATFORM_POINTS_PAUSE_HINTS: Record<PointsPause, () => string> = {
  [PointsPause.EXCLUDED]: () => t.badge_hint_points_paused_excluded(),
  [PointsPause.OWN_CHANNEL]: () => t.own_channel_reason(),
  [PointsPause.POINTS_OFF]: () => t.ev_points_paused_off_short(),
  [PointsPause.STREAK_ONLY]: () => t.ev_points_paused_streak_short(),
};

// ! A streamer row's own blocks under it: DropsAlerts' progress toward its pass days.
export const PLATFORM_STREAMER_FOOTERS: Component<StreamerBadgePropsType>[] = [SupportProgress];

export const PLATFORM_MILESTONE_KINDS: Record<MilestoneKind, MilestoneKindSpecType> = {
  [MilestoneKind.POINTS]: {
    label: () => t.milestone_kind_points(),
    icon: IconName.CHANNEL_POINTS,
    max: (limits) => limits.milestone_points_max,
    current: (view) => view.points.balance,
    written: points,
    title: (value) => t.milestone_value_points({ points: value }),
  },
  [MilestoneKind.STREAK]: {
    label: () => t.milestone_kind_streak(),
    icon: IconName.WATCH_STREAK,
    max: (limits) => limits.milestone_streak_max,
    current: (view) => view.points.streak?.count ?? 0,
    written: (value) => strong(number(value)),
    title: (streak) => t.milestone_value_streak({ streak }),
  },
};

// ! The viewing order's rules, each with the setting that switches it when it has one.
export const PLATFORM_POINTS_RULES: Record<PointsRule, PointsRuleViewType> = {
  [PointsRule.STREAK]: {
    reasons: [PointsReason.STREAK_AT_RISK, PointsReason.STREAK_BONUS],
    title: () => t.account_points_streak_priority(),
    text: () => t.channel_points_streak_priority_hint(),
    summary: () => t.channel_points_order_streaks(),
    toggle: {
      on: (settings) => settings.channel_points.streak_priority,
      set: (settings, on) => (settings.channel_points.streak_priority = on),
    },
    takes: (account, login) =>
      streamerView(account, login)?.streak_at_risk === true ||
      account.slots.some(
        (slot) =>
          slot.channel.login === login &&
          slot.purpose.kind === "POINTS" &&
          slot.purpose.reason === PointsReason.STREAK_BONUS,
      ),
  },
  [PointsRule.GOAL]: {
    reasons: [PointsReason.GOAL],
    title: () => t.channel_points_reason_goal(),
    info: () => t.channel_points_goal_priority_info(),
    text: () => t.channel_points_goal_priority_hint(),
    summary: () => t.channel_points_reason_goal(),
    note: () => t.channel_points_goal_priority_note(),
    toggle: {
      on: (settings) => settings.channel_points.goal_priority,
      set: (settings, on) => (settings.channel_points.goal_priority = on),
    },
    takes: (account, login) => streamerView(account, login)?.goal_pending === true,
  },
  [PointsRule.SUBSCRIBED]: {
    reasons: [PointsReason.SUBSCRIBED],
    title: () => t.channel_points_subscriber_priority(),
    text: () => subscriberPriorityHint(SUB_POINTS_MULTIPLIERS),
    summary: () => t.channel_points_order_subscriptions(),
    toggle: {
      on: (settings) => settings.channel_points.subscriber_priority,
      set: (settings, on) => (settings.channel_points.subscriber_priority = on),
    },
    takes: (account, login) => streamerView(account, login)?.points.subscribed === true,
  },
  [PointsRule.BALANCE]: {
    ...BALANCE_RULE,
    takes: (account, login) =>
      BALANCE_RULE.takes(account, login) && !streamerView(account, login)?.points.balance_unknown,
  },
  [PointsRule.LIST_ORDER]: {
    reasons: [PointsReason.LIST_ORDER],
    title: null,
    text: () => t.farm_viewing_list_order(),
    summary: () => t.channel_points_order_list(),
    toggle: null,
    takes: () => true,
  },
  [PointsRule.MILESTONE_REACHED]: {
    reasons: [PointsReason.MILESTONE_REACHED],
    title: null,
    text: () => t.farm_viewing_milestone(),
    summary: null,
    toggle: null,
    takes: (account, login) => (streamerView(account, login)?.milestones_reached.length ?? 0) > 0,
  },
};

// ! DropsAlerts, last of the list: watched only when nothing else is live.
export const PLATFORM_POINTS_SUPPORT: PointsSupportViewType | null = {
  title: () => t.support_title(),
  text: () => t.farm_viewing_support(),
  switchLabel: () => t.farm_viewing_support_switch(),
  placeText: (place) => t.farm_viewing_support_place({ place: strong(number(place)) }),
  goalText: () => t.channel_points_support_goal({ rule: strong(t.channel_points_reason_goal()) }),
  lifted: (account, login) =>
    account.settings.channel_points.goal_priority &&
    streamerView(account, login)?.goal_pending === true,
};

export const PLATFORM_POINTS_FALLBACK: PointsFallbackViewType = {
  reasons: [PointsReason.FOLLOWED],
  title: () => t.channel_points_follows_enabled(),
  text: () => t.channel_points_follows_hint(),
  toggle: {
    on: (settings) => settings.channel_points.follows.enabled,
    set: (settings, on) => (settings.channel_points.follows.enabled = on),
  },
  takes: () => false,
  options: {
    text: () => t.channel_points_follows_options_hint(),
    switches: [
      {
        key: "claim_bonus",
        title: () => t.streamer_claim_bonus(),
        text: () => t.streamer_claim_bonus_hint({ minutes: strong(TWITCH_BONUS_CHEST_MINUTES) }),
        toggle: {
          on: (settings) => settings.channel_points.follows.claim_bonus,
          set: (settings, on) => (settings.channel_points.follows.claim_bonus = on),
        },
      },
      {
        key: "follow_raids",
        title: () => t.streamer_follow_raids(),
        text: () => t.streamer_follow_raids_hint(),
        toggle: {
          on: (settings) => settings.channel_points.follows.follow_raids,
          set: (settings, on) => (settings.channel_points.follows.follow_raids = on),
        },
      },
      {
        key: "claim_moments",
        title: () => t.streamer_claim_moments(),
        text: () => t.streamer_claim_moments_hint(),
        toggle: {
          on: (settings) => settings.channel_points.follows.claim_moments,
          set: (settings, on) => (settings.channel_points.follows.claim_moments = on),
        },
      },
    ],
  },
};
