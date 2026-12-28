import type { CategoryEntryType } from "./bindings/CategoryEntryType";
import type { SnapshotType } from "./bindings/SnapshotType";
import type { SteamGameType } from "./bindings/SteamGameType";
import type { SteamLinkViewType } from "./bindings/SteamLinkViewType";
import type { SteamSettingsType } from "./bindings/SteamSettingsType";
import { CategorySet } from "./catalogue/categories.utils";
import { t } from "./i18n/i18n.svelte";
import { requestSection } from "./state/address.svelte";
import { navigateTab } from "./state/router";
import { RouteParam } from "./state/routes.constants";
import { Page } from "./state/state.constants";
import type { TabGroupType } from "./state/tabs.utils";
import {
  PlatformDropsTab,
  STEAM_KEY_LINK_LABEL,
  STEAM_KEY_SECTION,
  SteamKeyPlace,
} from "./steam.constants";
import type { TextLinkType } from "./text.utils";

const STEAM_TAB_PARAM: TabGroupType<PlatformDropsTab> = {
  param: RouteParam.TAB,
  slugs: {
    [PlatformDropsTab.COLLECTION]: PlatformDropsTab.COLLECTION,
    [PlatformDropsTab.STEAM]: PlatformDropsTab.STEAM,
  },
};

// ! The link a Steam warning names the own key with: it brings the « Advanced: your own
// Steam Web API key » card into view and focuses its key, opening the account's Steam tab first when
// the warning sits elsewhere.
export const steamKeyLink = (accountId: string, place: SteamKeyPlace): TextLinkType => ({
  label: STEAM_KEY_LINK_LABEL(),
  open: () => {
    // ! A same-page jump to a precise place uses the spotlight too: the card is dimmed and
    // outlined even when the user already sees it scroll there.
    if (place === SteamKeyPlace.TAB) {
      navigateTab(Page.ACCOUNT_DROPS, STEAM_TAB_PARAM, PlatformDropsTab.STEAM, accountId);
    }

    requestSection(STEAM_KEY_SECTION, true, true);
  },
});

export const steamCategory = (game: SteamGameType): CategoryEntryType => ({
  id: game.twitch_game_id,
  name: game.twitch_game_name,
});

export const ownSteamKey = (settings: SteamSettingsType): boolean =>
  settings.api_key !== "" && settings.steam_id !== "";

// ! Its Steam name, else its SteamID64.
export const steamLinkName = (link: SteamLinkViewType): string =>
  link.persona_name ?? link.steam_id;

// ! The Steam accounts an account's `steam_links` name, in the app's order.
export const steamLinksOf = (
  snapshot: SnapshotType,
  steamLinks: readonly string[],
): SteamLinkViewType[] => snapshot.steam.links.filter((link) => steamLinks.includes(link.steam_id));

// ! Why an account whose `steam_links` name no linked account takes the games of none.
export const noSteamAccount = (snapshot: SnapshotType): string =>
  snapshot.steam.links.length > 0 ? t.steam_games_no_link() : t.steam_games_none_linked();

// ! The core's `OwnedGames::of_account`: the Twitch games of an account's Steam accounts, each
// once, by name.
export const steamOwnedGames = (
  snapshot: SnapshotType,
  steamLinks: readonly string[],
): CategoryEntryType[] => {
  const games: CategoryEntryType[] = [];
  const known = new CategorySet();

  for (const link of steamLinksOf(snapshot, steamLinks)) {
    for (const entry of link.twitch_games.map(steamCategory)) {
      if (!known.has(entry)) {
        known.add(entry);
        games.push(entry);
      }
    }
  }

  return games.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
};
