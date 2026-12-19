import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { DailyWatchGoalType } from "../bindings/DailyWatchGoalType";
import type { RepeatType } from "../bindings/RepeatType";
import { DAY_HOURS } from "../time/time.constants";
import { badgeKey } from "./badges.utils";

export enum DailyWatchState {
  WATCHING = "WATCHING",
  WAITING = "WAITING",
  LOCKED = "LOCKED",
  UNKNOWN = "UNKNOWN",
  OFF = "OFF",
}

// ! The journal's `reason` for a day counted or out of reach, or for a daily watch badge held
// back, as the core sends it.
export enum DailyWatchReason {
  DAY_WATCHED = "DAY_WATCHED",
  DAY_MISSED = "DAY_MISSED",
  BADGE_NOT_OWNED = "BADGE_NOT_OWNED",
  BADGE_ON_TWITCH = "BADGE_ON_TWITCH",
  BADGE_UNKNOWN = "BADGE_UNKNOWN",
}

// ! Same order as the core's `DailyWatchGoal::watching`: the badge to own first, the evolutions
// setting, then today's minutes.
export const dailyWatchState = (goal: DailyWatchGoalType, evolutions: boolean): DailyWatchState => {
  if (goal.evolution && !goal.evolution.from) {
    return DailyWatchState.UNKNOWN;
  }

  if (goal.evolution && !goal.evolution.owned) {
    return DailyWatchState.LOCKED;
  }

  if (goal.evolution && !evolutions) {
    return DailyWatchState.OFF;
  }

  return goal.next_day_at ? DailyWatchState.WAITING : DailyWatchState.WATCHING;
};

export const dailyRepeat = (goal: DailyWatchGoalType): RepeatType => ({
  times: goal.days,
  every_hours: DAY_HOURS,
});

// ! `key` is the badge to own first: its link is resolved by the backend from that key.
export type UnlockNoticeType = { key: string; badge: string; next: string; url: string };

// ! One per badge to own first that Twitch gives on its own page, not for watching.
export const unlockNotices = (account: AccountSnapshotType): UnlockNoticeType[] => {
  const notices = new Map<string, UnlockNoticeType>();

  for (const goal of account.daily_watches) {
    const from = goal.evolution?.from;

    if (from && goal.unlock_url && !goal.evolution?.owned) {
      const key = badgeKey(from.set_id, from.version);

      notices.set(key, { key, badge: from.title, next: goal.badge.title, url: goal.unlock_url });
    }
  }

  return [...notices.values()];
};
