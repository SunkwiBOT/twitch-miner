import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";

export const channelUrl = (login: string): string => `https://www.twitch.tv/${login}`;
// ! The channels the account signed in to Twitch follows, on Twitch.
export const FOLLOWED_CHANNELS_URL = "https://www.twitch.tv/directory/following/channels";
export const campaignUrl = (campaignId: string): string =>
  `https://www.twitch.tv/drops/campaigns?dropID=${encodeURIComponent(campaignId)}`;

// ! A Twitch account's id is its own channel's.
export const ownChannel = (account: AccountSnapshotType): string => account.id;
