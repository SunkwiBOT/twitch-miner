import { BadgeMeaning } from "../badge-meanings.constants";
import { IconName } from "../icons.constants";
import type { BurstResultType } from "../bindings/BurstResultType";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { SpamPointsSettingsType } from "../bindings/SpamPointsSettingsType";
import type { SpamRewardType } from "../bindings/SpamRewardType";
import { describeCode } from "../errors/errors.utils";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { MINUTE_MS, SECOND_MS } from "../time/time.constants";
import { relativeTime } from "../time/time.utils";
import { personMarker, strong } from "../text.utils";
import { coreLimits } from "../state/limits";
import { BalanceTracking, RewardStatus, SPAM_POLL_MS } from "./spam.constants";

// ! Keyed on Twitch's own codes (RedeemCustomReward's `error.code`), as Twitch sends them.
const REFUSAL_LABELS: Partial<Record<string, () => string>> = {
  NOT_ENOUGH_POINTS: () => t.spam_reason_not_enough_points(),
  MAX_PER_STREAM: () => t.spam_reason_max_per_stream(),
  MAX_PER_USER_PER_STREAM: () => t.spam_reason_max_per_stream(),
  GLOBAL_COOLDOWN: () => t.spam_reason_cooldown(),
  DISABLED: () => t.spam_reason_disabled(),
  PAUSED: () => t.spam_reason_paused(),
  OUT_OF_STOCK: () => t.spam_reason_out_of_stock(),
  NO_REWARD: () => t.support_redeem_missing(),
  PROPERTIES_MISMATCH: () => t.spam_reason_text_required(),
};

const refusalLabel = (code: string): string =>
  REFUSAL_LABELS[code]?.() ?? t.spam_reason_unknown({ refusalCode: strong(code) });

export const reasonsLabel = (
  refusals: readonly string[],
  failures: readonly ErrorApiMessage[],
): string =>
  [...new Set([...refusals.map(refusalLabel), ...failures.map(describeCode)])].join(", ");

// ! A burst's toast: one sentence naming the account and the channel (the toast's people 0 and 1:
// avatar inline, the channel linked to its page), the reward, and why any of it was not sent.
export const burstSentence = (count: number, result: BurstResultType, reward: string): string => {
  const { sent, cancelled } = result;
  const reason = [
    reasonsLabel(result.refusals, result.failures),
    cancelled > 0
      ? t.spam_cancelled({ count: cancelled, formattedCount: strong(number(cancelled)) })
      : "",
  ]
    .filter(Boolean)
    .join(", ");

  if (sent === count) {
    return t.spam_toast_all({
      account: personMarker(0),
      rewardCount: strong(number(count)),
      reward: strong(reward),
      channel: personMarker(1),
    });
  }

  return sent > 0
    ? t.spam_toast_partial({
        account: personMarker(0),
        reward: strong(reward),
        sent: strong(number(sent)),
        totalCount: strong(number(count)),
        channel: personMarker(1),
        reason,
      })
    : t.spam_toast_none({
        account: personMarker(0),
        reward: strong(reward),
        channel: personMarker(1),
        reason,
      });
};

export const BALANCE_HINTS: Record<BalanceTracking, () => string> = {
  [BalanceTracking.LIVE]: () =>
    t.spam_balance_live_hint({ seconds: strong(number(SPAM_POLL_MS / SECOND_MS)) }),
  [BalanceTracking.FAILING]: () =>
    t.spam_balance_failing_hint({ seconds: strong(number(SPAM_POLL_MS / SECOND_MS)) }),
};

export const rewardStatus = (reward: SpamRewardType, now: number): RewardStatus => {
  if (!reward.is_enabled) {
    return RewardStatus.DISABLED;
  }

  if (reward.is_paused) {
    return RewardStatus.PAUSED;
  }

  if (!reward.is_in_stock) {
    return RewardStatus.OUT_OF_STOCK;
  }

  return reward.cooldown_expires_at && Date.parse(reward.cooldown_expires_at) > now
    ? RewardStatus.COOLDOWN
    : RewardStatus.AVAILABLE;
};

// ! A reward both paused and out of stock needs both filters on.
export const shownUnavailable = (
  reward: SpamRewardType,
  settings: SpamPointsSettingsType,
): boolean =>
  (settings.show_disabled || (reward.is_enabled && !reward.is_paused)) &&
  (settings.show_out_of_stock || reward.is_in_stock);

export const UNAVAILABLE_BADGES: Partial<
  Record<
    RewardStatus,
    { label: () => string; hint: () => string; meaning: BadgeMeaning; icon: IconName }
  >
> = {
  [RewardStatus.DISABLED]: {
    label: () => t.spam_reward_disabled(),
    hint: () => t.spam_hint_disabled(),
    meaning: BadgeMeaning.OFF,
    icon: IconName.EYE_OFF,
  },
  [RewardStatus.PAUSED]: {
    label: () => t.spam_reward_paused(),
    hint: () => t.spam_hint_paused(),
    meaning: BadgeMeaning.PAUSED,
    icon: IconName.PAUSE,
  },
  [RewardStatus.OUT_OF_STOCK]: {
    label: () => t.spam_reward_out_of_stock(),
    hint: () => t.spam_hint_out_of_stock(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.PACKAGE,
  },
};

export const maxCount = (cost: number, balance: number): number => {
  const burstMax = coreLimits().spam_burst_max;

  return cost <= 0 ? burstMax : Math.min(burstMax, Math.floor(balance / cost));
};

export const changedAgo = (iso: string, now: number): string => {
  const ms = now - Date.parse(iso);

  return ms < MINUTE_MS
    ? t.spam_seconds_ago({ secondsCount: Math.max(1, Math.round(ms / SECOND_MS)) })
    : relativeTime(iso, now);
};

// ! Not `crypto.randomUUID()`: it needs a secure context, and a dashboard on the local network is plain HTTP.
export const newBurstId = (): string =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) =>
    byte.toString(16).padStart(2, "0"),
  ).join("");
