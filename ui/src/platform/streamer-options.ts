import type { OptionAccessType } from "../lib/accounts/predictions.utils";
import type { StreamerSettingsType } from "../lib/bindings/StreamerSettingsType";

// ! A channel's own options on Twitch, before the bet ones (`StreamerOption`): the enum order is
// the copy order.
export enum PlatformStreamerOption {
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
  "login" | "enabled" | "predictions" | "milestones" | "virtual_strategies"
>;

const field = <K extends StreamerFieldType>(key: K): OptionAccessType => ({
  read: (streamer) => streamer[key],
  copy: (from, to) => {
    to[key] = from[key];
  },
});

export const PLATFORM_STREAMER_OPTIONS: Record<PlatformStreamerOption, OptionAccessType> = {
  [PlatformStreamerOption.CLAIM_BONUS]: field("claim_bonus"),
  [PlatformStreamerOption.WATCH_STREAK]: field("watch_streak"),
  [PlatformStreamerOption.SAVE_STREAK]: field("save_streak"),
  [PlatformStreamerOption.STREAK_ONLY]: field("streak_only"),
  [PlatformStreamerOption.FOLLOW_RAIDS]: field("follow_raids"),
  [PlatformStreamerOption.CLAIM_MOMENTS]: field("claim_moments"),
  [PlatformStreamerOption.COMMUNITY_GOALS]: field("community_goals"),
  [PlatformStreamerOption.CHAT]: field("chat"),
};
