import {
  TWITCH_AVERAGE_POINTS_PER_HOUR,
  TWITCH_BONUS_CHEST_MINUTES,
  TWITCH_BONUS_CHEST_POINTS,
  TWITCH_WATCH_POINTS,
  TWITCH_WATCH_POINTS_MINUTES,
} from "./points.constants";

const MINUTES_PER_HOUR = 60;
const HOURS_PER_DAY = 24;

export type SupportSpanType = { fast: number; slow: number };

// ! Every bonus chest claimed: the watch points and the chests of one hour.
export const SUPPORT_FAST_POINTS_PER_HOUR =
  (MINUTES_PER_HOUR / TWITCH_WATCH_POINTS_MINUTES) * TWITCH_WATCH_POINTS +
  (MINUTES_PER_HOUR / TWITCH_BONUS_CHEST_MINUTES) * TWITCH_BONUS_CHEST_POINTS;

// ! The watch hours a reward's cost takes, with every bonus chest claimed and on Twitch's own average.
export const supportHours = (cost: number): SupportSpanType => ({
  fast: Math.round(cost / SUPPORT_FAST_POINTS_PER_HOUR),
  slow: Math.round(cost / TWITCH_AVERAGE_POINTS_PER_HOUR),
});

// ! Those hours on a channel live around the clock, in whole days.
export const supportDays = (hours: SupportSpanType): SupportSpanType => ({
  fast: Math.round(hours.fast / HOURS_PER_DAY),
  slow: Math.round(hours.slow / HOURS_PER_DAY),
});
