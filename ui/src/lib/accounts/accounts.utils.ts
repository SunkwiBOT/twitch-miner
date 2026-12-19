import { AccountState } from "../bindings/AccountState";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { PointsReason } from "../bindings/PointsReason";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import { FarmRowKind } from "../bindings/FarmRowKind";
import type { FarmRowViewType } from "./farm.utils";
import { PLATFORM_FARM_ROWS } from "../../platform/farm";
import { describeCode } from "../errors/errors.utils";
import { formatClock, formatDate, formatShortDateTime, relativeTime } from "../time/time.utils";
import { IconName } from "../icons.constants";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import { BadgeMeaning } from "../badge-meanings.constants";
import { PauseScope } from "./account-state.constants";
import { scheduledPause } from "./account-state.utils";
import { PROXY_CREDENTIALS_MASK } from "./accounts.constants";
import { MinerKind } from "../bindings/MinerKind";
import { farmSwitches, farmsNothing } from "./farm-switches";
import { MINING_BADGE_HINTS, MINING_BADGE_TEXTS } from "../events/labels.utils";

const STATUS_LABELS: Record<AccountStatus, () => string> = {
  [AccountStatus.STARTING]: () => t.status_starting(),
  [AccountStatus.MINING]: () => t.status_looking(),
  [AccountStatus.IDLE]: () => t.status_idle(),
  [AccountStatus.PAUSED]: () => t.status_paused(),
  [AccountStatus.LOGIN_REQUIRED]: () => t.status_login_required(),
};

const STATUS_HINTS: Record<AccountStatus, (() => string) | null> = {
  [AccountStatus.STARTING]: null,
  [AccountStatus.MINING]: null,
  [AccountStatus.IDLE]: null,
  [AccountStatus.PAUSED]: () => t.badge_hint_paused(),
  [AccountStatus.LOGIN_REQUIRED]: () => t.badge_hint_login_required(),
};

// ! A mining account names what it mines, in its Mining badges' words; with no channel watched yet, it is still looking.
// What a master switch turns off never reads as farmed, even while a slot still holds it in the
// moment the miner takes to follow the switch.
export const activeMiners = (account: AccountSnapshotType): MinerKind[] => {
  if (account.status !== AccountStatus.MINING) {
    return [];
  }

  const off = farmSwitches()
    .filter((farmSwitch) => !farmSwitch.on(account.settings))
    .map((farmSwitch) => farmSwitch.miner);

  return Object.values(MinerKind).filter(
    (kind) => !off.includes(kind) && account.slots.some((slot) => slot.miner === kind),
  );
};

// ! Every switch off, a running account watches nothing on purpose: it never reads as looking for a channel.
const idleOnPurpose = (account: AccountSnapshotType): boolean =>
  account.status === AccountStatus.MINING && farmsNothing(account.settings);

// ! A pause for a while names its end; one until resumed is the switch alone.
const pausedUntil = (account: AccountSnapshotType, now: number): string | null =>
  account.settings.enabled && scheduledPause(account.settings, now)
    ? (account.settings.paused_until ?? null)
    : null;

export const accountStateLabel = (
  account: AccountSnapshotType,
  state: AccountState,
  now: number,
): string => {
  if (account.status !== AccountStatus.LOGIN_REQUIRED) {
    if (state === AccountState.ERROR) {
      return t.status_error();
    }

    if (state === AccountState.WARNING) {
      return t.status_warning();
    }
  }

  if (state !== AccountState.PAUSED) {
    const miners = activeMiners(account);

    if (miners.length > 0) {
      return miners.map((kind) => MINING_BADGE_TEXTS[kind]()).join(" · ");
    }

    return idleOnPurpose(account) ? t.overview_nothing_title() : STATUS_LABELS[account.status]();
  }

  const until = pausedUntil(account, now);

  if (!until) {
    return t.status_paused();
  }

  return t.pause_badge({
    resumeTime: strong(
      formatDate(until, true) === formatDate(now, true)
        ? formatClock(until)
        : formatShortDateTime(until),
    ),
  });
};

export const accountStateHint = (
  account: AccountSnapshotType,
  state: AccountState,
  now: number,
): string | string[] | undefined => {
  if (account.problem && account.status !== AccountStatus.LOGIN_REQUIRED) {
    return describeCode(account.problem);
  }

  if (state !== AccountState.PAUSED) {
    const miners = activeMiners(account);

    if (miners.length > 0) {
      return miners.map((kind) => MINING_BADGE_HINTS[kind]());
    }

    return idleOnPurpose(account)
      ? t.overview_farm_nothing({
          drops: strong(t.farm_master_drops()),
          badges: strong(t.farm_master_badges()),
          points: strong(t.farm_master_points()),
        })
      : STATUS_HINTS[account.status]?.();
  }

  const until = pausedUntil(account, now);

  return until ? t.pause_badge_hint() : t.badge_hint_paused();
};

export const PAUSE_LABELS: Record<PauseScope, () => string> = {
  [PauseScope.ACCOUNT]: () => t.action_pause(),
  [PauseScope.ALL]: () => t.pause_all_label(),
};

export const RESUME_LABELS: Record<PauseScope, () => string> = {
  [PauseScope.ACCOUNT]: () => t.action_resume(),
  [PauseScope.ALL]: () => t.pause_resume_all_label(),
};

// ! DropsAlerts' support is told by the one « Support » badge (`SupportBadge`), every other reason
// by its own label.
export type LabelledPointsReasonType = Exclude<PointsReason, PointsReason.SUPPORT>;

export const POINTS_REASON_LABELS: Record<LabelledPointsReasonType, () => string> = {
  [PointsReason.STREAK_BONUS]: () => t.channel_points_reason_streak_bonus(),
  [PointsReason.STREAK_AT_RISK]: () => t.channel_points_reason_streak_at_risk(),
  [PointsReason.SUBSCRIBED]: () => t.channel_points_reason_subscribed(),
  [PointsReason.LIST_ORDER]: () => t.channel_points_reason_list_order(),
  [PointsReason.MILESTONE_REACHED]: () => t.channel_points_reason_milestone_reached(),
  [PointsReason.FOLLOWED]: () => t.channel_points_reason_followed(),
};

export const isLabelledReason = (reason: PointsReason): reason is LabelledPointsReasonType =>
  Object.hasOwn(POINTS_REASON_LABELS, reason);

export const POINTS_REASON_HINTS: Record<LabelledPointsReasonType, () => string> = {
  [PointsReason.STREAK_BONUS]: () => t.channel_points_reason_streak_bonus_hint(),
  [PointsReason.STREAK_AT_RISK]: () => t.channel_points_reason_streak_at_risk_hint(),
  [PointsReason.SUBSCRIBED]: () => t.channel_points_reason_subscribed_hint(),
  [PointsReason.LIST_ORDER]: () => t.channel_points_reason_list_order_hint(),
  [PointsReason.MILESTONE_REACHED]: () => t.channel_points_reason_milestone_reached_hint(),
  [PointsReason.FOLLOWED]: () => t.channel_points_reason_followed_hint(),
};

export const POINTS_REASON_ICONS: Record<LabelledPointsReasonType, IconName> = {
  [PointsReason.STREAK_BONUS]: IconName.WATCH_STREAK,
  [PointsReason.STREAK_AT_RISK]: IconName.WATCH_STREAK,
  [PointsReason.SUBSCRIBED]: IconName.STAR,
  [PointsReason.LIST_ORDER]: IconName.LIST_ORDERED,
  [PointsReason.MILESTONE_REACHED]: IconName.TARGET,
  [PointsReason.FOLLOWED]: IconName.USERS,
};

export const POINTS_REASON_MEANINGS: Record<LabelledPointsReasonType, BadgeMeaning> = {
  [PointsReason.STREAK_BONUS]: BadgeMeaning.LABEL,
  [PointsReason.STREAK_AT_RISK]: BadgeMeaning.ATTENTION,
  [PointsReason.SUBSCRIBED]: BadgeMeaning.PREMIUM,
  [PointsReason.LIST_ORDER]: BadgeMeaning.LABEL,
  [PointsReason.MILESTONE_REACHED]: BadgeMeaning.LABEL,
  [PointsReason.FOLLOWED]: BadgeMeaning.LABEL,
};

export const cleanLogin = (value: string): string => {
  const text = value.trim().toLowerCase();
  const at = text.indexOf("twitch.tv/");

  if (at < 0) {
    return text.replace(/^@+/, "").split("?")[0].replace(/\/+$/, "");
  }

  const parts = text
    .slice(at + "twitch.tv/".length)
    .split(/[/?#]/)
    .filter(Boolean);
  const first = parts.at(0);

  return (first === "popout" || first === "moderator" ? parts.at(1) : first) ?? "";
};

// ! Same rules as `util::normalize_login` in the core.
export const normalizeLogin = (input: string): string | null => {
  const login = cleanLogin(input);

  return /^[a-z0-9_]{1,25}$/.test(login) ? login : null;
};

export const splitEntries = (value: string): string[] =>
  value
    .split(/[\s,;]+/)
    .map((entry) => entry.trim())
    .filter(Boolean);

// ! Every reason but `ORDERED` is the farm row that took the campaign: one text per row.
const byRow = <T>(pick: (row: FarmRowViewType) => T): Record<FarmRowKind, T> =>
  Object.fromEntries(
    Object.values(FarmRowKind).map((kind) => [kind, pick(PLATFORM_FARM_ROWS[kind])]),
  ) as Record<FarmRowKind, T>;

export const QUEUE_REASON_LABELS: Record<QueueReason, () => string> = {
  [QueueReason.ORDERED]: () => t.queue_reason_pinned(),
  ...byRow((row) => row.label),
};

export const QUEUE_REASON_HINTS: Record<QueueReason, () => string> = {
  [QueueReason.ORDERED]: () => t.badge_hint_reason_ordered(),
  ...byRow((row) => row.hint),
};

export const QUEUE_REASON_ICONS: Record<QueueReason, IconName> = {
  [QueueReason.ORDERED]: IconName.GRIP,
  ...byRow((row) => row.icon),
};

export const setAsideLabel = (until: string | null | undefined, now: number): string =>
  until ? t.dashboard_queue_blocked_set_aside({ retryTime: strong(relativeTime(until, now)) }) : "";

// ! `SlotsMode::SingleChannel` hysteresis: the « Why? » of whichever side keeps the
// channel first names the minutes left on it.
export const queueMiningHint = (item: QueueItemType): string =>
  item.single_channel_finish_in !== undefined
    ? t.queue_hint_single_channel_finishing({ minutes: strong(item.single_channel_finish_in) })
    : t.badge_hint_queue_mining();

const streakBonusFinishingHint = (item: QueueItemType): string =>
  item.streak_bonus_finish_in !== undefined
    ? t.queue_hint_single_channel_streak_bonus({ minutes: strong(item.streak_bonus_finish_in) })
    : "";

const QUEUE_BLOCK_LABELS: Record<QueueBlock, (item: QueueItemType, now: number) => string> = {
  [QueueBlock.NO_LIVE_CHANNEL]: () => t.dashboard_queue_blocked_no_live_channel(),
  [QueueBlock.ONE_CAMPAIGN_AT_A_TIME]: () => t.dashboard_queue_blocked_one_campaign_at_a_time(),
  [QueueBlock.SET_ASIDE]: (item, now) => setAsideLabel(item.set_aside_until, now),
  [QueueBlock.DROPS_HELD]: () => t.dashboard_queue_blocked_drops_held(),
  [QueueBlock.SINGLE_POINTS_PRIORITY]: () => t.dashboard_queue_blocked_single_points_priority(),
};

export const queueBlockLabel = (item: QueueItemType, now: number): string =>
  item.blocked ? QUEUE_BLOCK_LABELS[item.blocked](item, now) : "";

const QUEUE_BLOCK_HINTS: Record<QueueBlock, (item: QueueItemType, now: number) => string> = {
  [QueueBlock.NO_LIVE_CHANNEL]: () => t.badge_hint_blocked_no_live(),
  [QueueBlock.ONE_CAMPAIGN_AT_A_TIME]: () => t.badge_hint_blocked_one_at_a_time(),
  [QueueBlock.SET_ASIDE]: (item) =>
    t.queue_hint_blocked_set_aside({ minutes: strong(item.set_aside_stall_minutes ?? 0) }),
  [QueueBlock.DROPS_HELD]: () => t.badge_hint_blocked_drops_held(),
  [QueueBlock.SINGLE_POINTS_PRIORITY]: (item) =>
    streakBonusFinishingHint(item) || t.badge_hint_blocked_single_points_priority(),
};

export const queueBlockHint = (item: QueueItemType, now: number): string =>
  item.blocked ? QUEUE_BLOCK_HINTS[item.blocked](item, now) : "";

// ! A field's hint is never hidden like its text: the default proxy shown there keeps its credentials masked.
export const maskProxyCredentials = (proxy: string): string =>
  proxy.replace(
    /^([a-z][a-z0-9+.-]*:\/\/)?([^/]*)@/i,
    (_match, scheme: string | undefined, credentials: string) =>
      `${scheme ?? ""}${credentials
        .split(":")
        .slice(0, 2)
        .map(() => PROXY_CREDENTIALS_MASK)
        .join(":")}@`,
  );
