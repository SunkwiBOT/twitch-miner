// ! The demo's Steam accounts, linked through the site: real games with their real Steam app ids,
// each on its Twitch game, and a made-up play time. The SteamID64s are the first ones Steam hands
// out, nobody's account; the third one keeps its game details private.
import type { CampaignType } from "../bindings/CampaignType";
import type { SteamLibraryResponseType } from "../bindings/SteamLibraryResponseType";
import type { SteamLinkViewType } from "../bindings/SteamLinkViewType";
import type { SteamOwnedGameType } from "../bindings/SteamOwnedGameType";
import { SteamProblem } from "../bindings/SteamProblem";
import { SteamSource } from "../bindings/SteamSource";
import type { SteamViewType } from "../bindings/SteamViewType";
import { SITE } from "../partners.constants";

// ! How long the demo takes to read a Steam account again, as the core answers once it is read.
export const DEMO_STEAM_READ_MS = 1_500;

// ! The core's `LIBRARY_REFRESH`.
const REFRESH_MINUTES = 6 * 60;

// ! Twitch's own game ids, for the owned games no campaign of the catalogue names.
type OwnedGameType = {
  app_id: number;
  name: string;
  twitch_game_id?: string;
  playtime_minutes: number;
};

export type DemoSteamLinkType = {
  steam_id: string;
  persona_name: string;
  games: SteamOwnedGameType[];
  read_at: string;
  problem?: SteamProblem;
};

const OWNED: Record<string, OwnedGameType[]> = {
  "76561197960265728": [
    { app_id: 730, name: "Counter-Strike 2", twitch_game_id: "32399", playtime_minutes: 61_200 },
    { app_id: 570, name: "Dota 2", twitch_game_id: "29595", playtime_minutes: 8_400 },
    { app_id: 761_890, name: "Albion Online", playtime_minutes: 2_310 },
    { app_id: 1_407_200, name: "World of Tanks", playtime_minutes: 5_620 },
    { app_id: 582_660, name: "Black Desert", playtime_minutes: 1_480 },
    { app_id: 552_990, name: "World of Warships", playtime_minutes: 940 },
    { app_id: 2_767_030, name: "Marvel Rivals", playtime_minutes: 3_270 },
  ],
  "76561197960265729": [
    { app_id: 730, name: "Counter-Strike 2", twitch_game_id: "32399", playtime_minutes: 2_040 },
    { app_id: 3_513_350, name: "Wuthering Waves", playtime_minutes: 610 },
    { app_id: 3_017_860, name: "DOOM: The Dark Ages", playtime_minutes: 1_150 },
    { app_id: 438_040, name: "Shakes and Fidget", playtime_minutes: 75 },
  ],
  "76561197960265730": [],
};

const PERSONAS: Record<string, string> = {
  "76561197960265728": "QuillMarsh",
  "76561197960265729": "Nightjar",
  "76561197960265730": "Saltmarsh",
};

// ! The Steam accounts the first demo account takes; a new one takes none.
export const DEMO_STEAM_CHOSEN = ["76561197960265728", "76561197960265729"];

// ! Each owned game on its Twitch game: its own id, else the catalogue's game of the same name.
export const demoSteamLinks = (
  campaigns: readonly CampaignType[],
  readAt: string,
): DemoSteamLinkType[] =>
  Object.entries(OWNED).map(([steamId, games]) => ({
    steam_id: steamId,
    persona_name: PERSONAS[steamId],
    read_at: readAt,
    problem: games.length === 0 ? SteamProblem.LIBRARY_PRIVATE : undefined,
    games: games.map((game) => {
      const twitchId =
        game.twitch_game_id ??
        campaigns.find((campaign) => campaign.category.name === game.name)?.category.id;

      return {
        app_id: game.app_id,
        name: game.name,
        playtime_minutes: game.playtime_minutes,
        twitch_game_id: twitchId,
        twitch_game_name: twitchId ? game.name : undefined,
      };
    }),
  }));

const linkView = (link: DemoSteamLinkType): SteamLinkViewType => ({
  steam_id: link.steam_id,
  source: SteamSource.SITE,
  persona_name: link.persona_name,
  owned: link.games.length,
  twitch_games: link.games.flatMap((game) =>
    game.twitch_game_id && game.twitch_game_name
      ? [
          {
            steam_app_id: game.app_id,
            twitch_game_id: game.twitch_game_id,
            twitch_game_name: game.twitch_game_name,
          },
        ]
      : [],
  ),
  read_at: link.read_at,
  problem: link.problem,
});

export const demoSteamView = (links: readonly DemoSteamLinkType[]): SteamViewType => ({
  links: links.map(linkView),
  refresh_minutes: REFRESH_MINUTES,
  connect_url: `${SITE.url}/account/steam/connect?intent=library`,
});

export const demoSteamLibrary = (
  links: readonly DemoSteamLinkType[],
): SteamLibraryResponseType => ({
  links: links.map((link) => ({ steam_id: link.steam_id, games: link.games })),
});
