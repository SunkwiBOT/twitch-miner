import type { BadgesResponseType } from "../lib/bindings/BadgesResponseType";
import type { ChannelBadgesQueryType } from "../lib/bindings/ChannelBadgesQueryType";
import type { ChannelBadgesResponseType } from "../lib/bindings/ChannelBadgesResponseType";
import type { ChannelBannersRequestType } from "../lib/bindings/ChannelBannersRequestType";
import type { LoginFlowViewType } from "../lib/bindings/LoginFlowViewType";
import type { RedeemRequestType } from "../lib/bindings/RedeemRequestType";
import type { RefreshCountType } from "../lib/bindings/RefreshCountType";
import type { SpamBalanceType } from "../lib/bindings/SpamBalanceType";
import type { SpamChannelQueryType } from "../lib/bindings/SpamChannelQueryType";
import type { SpamChannelViewType } from "../lib/bindings/SpamChannelViewType";
import type { SupportRedeemRequestType } from "../lib/bindings/SupportRedeemRequestType";
import type { SupportRedeemResponseType } from "../lib/bindings/SupportRedeemResponseType";
import type { SupportRewardQueryType } from "../lib/bindings/SupportRewardQueryType";
import type { SupportRewardViewType } from "../lib/bindings/SupportRewardViewType";
import type { SteamLibraryResponseType } from "../lib/bindings/SteamLibraryResponseType";
import { TauriCommand } from "../lib/api/api.constants";
import { openUrl, transport } from "../lib/api/client";
import { invoke, isTauri } from "../lib/api/tauri";

// ! This app's own requests, through the kit's transport (`lib/api/client.ts`).
export const requestBadgesRefresh = async (): Promise<RefreshCountType> =>
  (await transport(TauriCommand.REFRESH_BADGES, {})).refresh;

export const startLogin = async (): Promise<LoginFlowViewType> =>
  (await transport(TauriCommand.START_LOGIN, {})).login;

export const fetchBanners = async (logins: string[]): Promise<Record<string, string>> =>
  (
    await transport(
      TauriCommand.CHANNEL_BANNERS,
      { data: { logins } satisfies ChannelBannersRequestType },
      { logins },
    )
  ).banners;

export const fetchChannelBadges = (
  accountId: string,
  login: string,
): Promise<ChannelBadgesResponseType> =>
  transport(
    TauriCommand.CHANNEL_BADGES,
    { params: { account_id: accountId, login } satisfies ChannelBadgesQueryType },
    { accountId, login },
  );

export const fetchSpamChannel = async (
  accountId: string,
  login: string,
): Promise<SpamChannelViewType> =>
  (
    await transport(
      TauriCommand.SPAM_CHANNEL,
      { params: { account_id: accountId, login } satisfies SpamChannelQueryType },
      { accountId, login },
    )
  ).channel;

export const fetchSpamBalance = async (
  accountId: string,
  login: string,
): Promise<SpamBalanceType> =>
  (
    await transport(
      TauriCommand.SPAM_BALANCE,
      { params: { account_id: accountId, login } satisfies SpamChannelQueryType },
      { accountId, login },
    )
  ).balance;

export const redeemRewards = async (request: RedeemRequestType): Promise<string> =>
  (await transport(TauriCommand.REDEEM, { data: request }, { request })).burst_id;

export const fetchSupportReward = async (accountId: string): Promise<SupportRewardViewType> =>
  (
    await transport(
      TauriCommand.SUPPORT_REWARD,
      { params: { account_id: accountId } satisfies SupportRewardQueryType },
      { accountId },
    )
  ).reward;

export const redeemSupport = async (
  request: SupportRedeemRequestType,
): Promise<SupportRedeemResponseType> =>
  transport(TauriCommand.REDEEM_SUPPORT, { data: request }, { request });

export const fetchBadges = async (): Promise<BadgesResponseType> =>
  transport(TauriCommand.BADGES, {});

export const fetchSteamLibrary = async (): Promise<SteamLibraryResponseType> =>
  transport(TauriCommand.STEAM_LIBRARY, {});

export const openBadgeLink = async (badgeKey: string, url: string): Promise<void> => {
  if (isTauri()) {
    await invoke(TauriCommand.OPEN_BADGE_LINK, { badgeKey });

    return;
  }

  await openUrl(url);
};
