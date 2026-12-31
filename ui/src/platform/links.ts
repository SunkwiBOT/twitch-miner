import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";

export const channelUrl = (login: string): string => `https://www.twitch.tv/${login}`;

export const campaignUrl = (campaignId: string): string =>
  `https://www.twitch.tv/drops/campaigns?dropID=${encodeURIComponent(campaignId)}`;

// ! A Twitch account's id is its own channel's.
export const ownChannel = (account: Pick<AccountSnapshotType, "id">): string => account.id;
