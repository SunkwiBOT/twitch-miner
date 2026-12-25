import type { BadgesResponseType } from "../lib/bindings/BadgesResponseType";
import type { BurstProgressType } from "../lib/bindings/BurstProgressType";
import type { ChannelBadgesResponseType } from "../lib/bindings/ChannelBadgesResponseType";
import type { ChannelBannersResponseType } from "../lib/bindings/ChannelBannersResponseType";
import type { DesktopEvent } from "../lib/bindings/DesktopEvent";
import type { LoginFlowResponseType } from "../lib/bindings/LoginFlowResponseType";
import type { RedeemRequestType } from "../lib/bindings/RedeemRequestType";
import type { RedeemResponseType } from "../lib/bindings/RedeemResponseType";
import type { RefreshResponseType } from "../lib/bindings/RefreshResponseType";
import type { SpamBalanceResponseType } from "../lib/bindings/SpamBalanceResponseType";
import type { SpamChannelResponseType } from "../lib/bindings/SpamChannelResponseType";
import type { SupportRedeemRequestType } from "../lib/bindings/SupportRedeemRequestType";
import type { SupportRedeemResponseType } from "../lib/bindings/SupportRedeemResponseType";
import type { SupportRewardResponseType } from "../lib/bindings/SupportRewardResponseType";
import type { SteamLibraryResponseType } from "../lib/bindings/SteamLibraryResponseType";

export const PLATFORM_TAURI_COMMANDS = {
  REFRESH_BADGES: "refresh_badges",
  START_LOGIN: "start_login",
  CHANNEL_BANNERS: "channel_banners",
  CHANNEL_BADGES: "channel_badges",
  SPAM_CHANNEL: "spam_channel",
  SPAM_BALANCE: "spam_balance",
  REDEEM: "redeem",
  SUPPORT_REWARD: "support_reward",
  REDEEM_SUPPORT: "redeem_support",
  BADGES: "badges",
  STEAM_LIBRARY: "steam_library",
  OPEN_BADGE_LINK: "open_badge_link",
} as const;

// ! This app's own commands, their arguments and answers, beside the kit's (`lib/api/tauri.ts`).
export type PlatformTauriCommandsType = {
  [PLATFORM_TAURI_COMMANDS.REFRESH_BADGES]: { args: undefined; result: RefreshResponseType };
  [PLATFORM_TAURI_COMMANDS.START_LOGIN]: { args: undefined; result: LoginFlowResponseType };
  [PLATFORM_TAURI_COMMANDS.CHANNEL_BANNERS]: {
    args: { logins: string[] };
    result: ChannelBannersResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.CHANNEL_BADGES]: {
    args: { accountId: string; login: string };
    result: ChannelBadgesResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.SPAM_CHANNEL]: {
    args: { accountId: string; login: string };
    result: SpamChannelResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.SPAM_BALANCE]: {
    args: { accountId: string; login: string };
    result: SpamBalanceResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.REDEEM]: {
    args: { request: RedeemRequestType };
    result: RedeemResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.SUPPORT_REWARD]: {
    args: { accountId: string };
    result: SupportRewardResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.REDEEM_SUPPORT]: {
    args: { request: SupportRedeemRequestType };
    result: SupportRedeemResponseType;
  };
  [PLATFORM_TAURI_COMMANDS.BADGES]: { args: undefined; result: BadgesResponseType };
  [PLATFORM_TAURI_COMMANDS.STEAM_LIBRARY]: { args: undefined; result: SteamLibraryResponseType };
  [PLATFORM_TAURI_COMMANDS.OPEN_BADGE_LINK]: { args: { badgeKey: string }; result: null };
};

export type PlatformDesktopEventsType = { [DesktopEvent.BURST_PROGRESS]: BurstProgressType };
