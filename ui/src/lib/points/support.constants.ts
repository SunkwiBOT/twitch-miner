import { PartnerId } from "../partner-ids.constants";
import { PARTNERS, UPCOMING_PRODUCTS } from "../partners.constants";

// ! Each bot's vote page on top.gg.
export const SUPPORT_VOTE_URLS: Record<PartnerId, string> = {
  [PartnerId.TWITCH_ALERTS]: "https://top.gg/bot/1041679706988228639/vote",
  [PartnerId.KICK_ALERTS]: "https://top.gg/bot/1074725940325793902/vote",
};

// ! The bots one premium pass covers at once: the live ones and those with no site yet.
export const SUPPORT_BOTS = PARTNERS.length + UPCOMING_PRODUCTS.length;

// ! Where a bot's premium days are placed on a server.
export const DASHBOARD_PATH = "/dashboard";
