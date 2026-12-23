import { DEMO_FOLLOWED_CHANNELS } from "./demo-follow-sync";
import type { ChannelType } from "../bindings/ChannelType";
import { DEMO_REAL_CHANNELS, realChannelType } from "./demo-fixtures";
import { demo } from "./demo-state";

export const channelBook = (): Map<string, ChannelType> => {
  const book = new Map<string, ChannelType>();

  // ! The catalogue's live channels, with their pictures, as the core reads them from Twitch.
  for (const campaign of demo.catalogCampaigns) {
    for (const channel of campaign.live_channels) {
      book.set(channel.login, channel);
    }
  }

  for (const channel of DEMO_FOLLOWED_CHANNELS) {
    book.set(channel.login, { ...channel, drops_enabled: false });
  }

  for (const real of DEMO_REAL_CHANNELS) {
    book.set(real.login, realChannelType(real, { live: real.login !== "olga" || demo.olgaLive }));
  }

  for (const account of demo.accounts) {
    for (const slot of account.pointsSlots) {
      book.set(slot.channel.login, slot.channel);
    }

    for (const entry of account.staticStreamers) {
      book.set(entry.channel.login, entry.channel);
    }
  }

  return book;
};
