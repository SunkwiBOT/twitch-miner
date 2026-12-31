import type { OptionAccessType } from "../lib/accounts/options.types";
import type { StreamerSettingsType } from "../lib/bindings/StreamerSettingsType";

// ! A channel's own options on Twitch.
export enum StreamerOption {
  CLAIM_BONUS = "CLAIM_BONUS",
  WATCH_STREAK = "WATCH_STREAK",
  SAVE_STREAK = "SAVE_STREAK",
  STREAK_ONLY = "STREAK_ONLY",
  FOLLOW_RAIDS = "FOLLOW_RAIDS",
  CLAIM_MOMENTS = "CLAIM_MOMENTS",
  COMMUNITY_GOALS = "COMMUNITY_GOALS",
  CHAT = "CHAT",
}

type StreamerFieldType = keyof Omit<
  StreamerSettingsType,
  "login" | "enabled" | "milestones" | "strategies" | "record_predictions"
>;

const field = <K extends StreamerFieldType>(key: K): OptionAccessType => ({
  read: (streamer) => streamer[key],
  copy: (from, to) => {
    to[key] = from[key];
  },
});

export const STREAMER_OPTION_ACCESS: Record<StreamerOption, OptionAccessType> = {
  [StreamerOption.CLAIM_BONUS]: field("claim_bonus"),
  [StreamerOption.WATCH_STREAK]: field("watch_streak"),
  [StreamerOption.SAVE_STREAK]: field("save_streak"),
  [StreamerOption.STREAK_ONLY]: field("streak_only"),
  [StreamerOption.FOLLOW_RAIDS]: field("follow_raids"),
  [StreamerOption.CLAIM_MOMENTS]: field("claim_moments"),
  [StreamerOption.COMMUNITY_GOALS]: field("community_goals"),
  [StreamerOption.CHAT]: field("chat"),
};
