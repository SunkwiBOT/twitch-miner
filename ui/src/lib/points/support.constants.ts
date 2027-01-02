import { PartnerId } from "../partner-ids.constants";
import { PREMIUM_BOTS } from "../partners.constants";

// ! Each bot's vote page on top.gg.
export const SUPPORT_VOTE_URLS: Record<PartnerId, string> = {
  [PartnerId.TWITCH_ALERTS]: "https://top.gg/bot/1041679706988228639/vote",
  [PartnerId.KICK_ALERTS]: "https://top.gg/bot/1074725940325793902/vote",
};

// ! The bots Premium covers at once.
export const SUPPORT_BOTS = PREMIUM_BOTS.length;

// ! Where a bot's premium days are placed on a server.
export const DASHBOARD_PATH = "/dashboard";
