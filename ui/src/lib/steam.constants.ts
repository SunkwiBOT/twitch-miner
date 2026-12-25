import { SteamProblem } from "./bindings/SteamProblem";
import { SteamSource } from "./bindings/SteamSource";
import { t } from "./i18n/i18n.svelte";
import { siteHost } from "./site-account/site.utils";
import { linkMarker, strong, type TextLinkType } from "./text.utils";

export const STEAM_KEY_URL = "https://steamcommunity.com/dev/apikey";

// ! Steam's own shapes, as the core checks them.
export const STEAM_API_KEY_PATTERN = /^[0-9a-fA-F]{32}$/;
export const STEAM_ID_PATTERN = /^\d{17}$/;

// ! A few thousand games at most: the list grows by this many as it scrolls.
export const STEAM_GAMES_PAGE = 60;

// ! The « Advanced: your own Steam Web API key » card, as a section a warning brings into view.
export const STEAM_KEY_SECTION = "steam-key";

// ! Where a warning finds that card: just below on the Steam tab, else on another page, which
// opens that tab first.
export enum SteamKeyPlace {
  BELOW = "BELOW",
  TAB = "TAB",
}

// ! The fix link names its target directly (never a layout-dependent word like "below" or "in
// this tab"): the same phrase fits every sentence it is embedded in.
export const STEAM_KEY_LINK_LABEL = (): string => t.steam_key_label();

// ! `logged`: the technical logs say more, for what could not be reached.
export type SteamProblemTextType = { text: string; links: TextLinkType[]; logged: boolean };

// ! A problem with its other fix on the page: a private profile's games are read with the owner's
// own key (Steam's `GetOwnedGames` answers the key's owner even for a private profile), and a
// refused key is fixed in that same card. `key`: the link that brings that card into view.
export const steamProblemText = (
  problem: SteamProblem,
  source: SteamSource | undefined,
  key: TextLinkType,
): SteamProblemTextType => {
  const domain = strong(siteHost());
  const where = linkMarker(0);

  switch (problem) {
    case SteamProblem.KEY_REFUSED:
      return { text: t.steam_problem_key_refused({ where }), links: [key], logged: false };
    case SteamProblem.LIBRARY_PRIVATE:
      return source === SteamSource.KEY
        ? { text: t.steam_problem_key_library_private({ where }), links: [key], logged: false }
        : { text: t.steam_problem_library_private({ where }), links: [key], logged: false };
    case SteamProblem.STEAM_UNREACHABLE:
      return { text: t.steam_problem_steam_unreachable(), links: [], logged: true };
    case SteamProblem.MAP_UNREACHABLE:
      return { text: t.steam_problem_map_unreachable({ domain }), links: [], logged: true };
    case SteamProblem.MAP_SIGN_IN_NEEDED:
      return { text: t.steam_problem_map_sign_in_needed({ domain }), links: [], logged: false };
    case SteamProblem.SITE_UNREACHABLE:
      return { text: t.steam_problem_site_unreachable({ domain }), links: [], logged: true };
  }
};

export enum PlatformDropsTab {
  COLLECTION = "collection",
  STEAM = "steam",
}
