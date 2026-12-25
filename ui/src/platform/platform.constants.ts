import { name as packageName } from "../../../package.json";
import { DataHost } from "../lib/bindings/DataHost";
import { ProxyTestTarget } from "../lib/bindings/ProxyTestTarget";
import { TwitchPage } from "../lib/bindings/TwitchPage";
import { PartnerId } from "../lib/partner-ids.constants";
import type { SubPointsMultipliersType } from "../lib/points/points.utils";
import type { NamedToolType, OwnChannelType } from "../lib/brands/brands.constants";
import dropsAlertsPicture from "../lib/brands/logos/dropsalerts.svg";

export const APP_TITLE = "Twitch Miner";
// ! The package's name: the README's systemd section installs `/usr/local/bin/<name>` as the
// `<name>` service, and the build writes the boot scripts' storage keys from it (`vite.config.js`).
export const BINARY_NAME = packageName;
export const REPO_URL = "https://github.com/SunkwiBOT/twitch-miner";
export const BRAND_TEXT_CLASS = "text-brand-twitch";
// ! The proxy test's target for the platform itself, beside ttv-alerts.com.
export const PROXY_TARGET = ProxyTestTarget.TWITCH;
// ! The address every read of an account goes to, which some networks alone block.
export const DATA_HOST = DataHost.GQL_TWITCH_TV;
export const PARTNER_IDS: readonly PartnerId[] = [PartnerId.TWITCH_ALERTS, PartnerId.KICK_ALERTS];
// ! Our own streaming channels a text may name, drawn as brands.
export const OWN_CHANNELS: readonly OwnChannelType[] = [
  { name: "DropsAlerts", login: "dropsalerts", picture: dropsAlertsPicture },
];
// ! The tools a text names, drawn as brands: none here.
export const NAMED_TOOLS: readonly NamedToolType[] = [];
export const SITE_PARTNER = PartnerId.TWITCH_ALERTS;

export const TWITCH_CATEGORY_URL = "https://www.twitch.tv/directory/category";
export const TWITCH_SEARCH_URL = "https://www.twitch.tv/search";
export const TWITCH_CONNECTIONS_URL = "https://www.twitch.tv/settings/connections";
const ACTIVATE_URL = new URL(TwitchPage.HTTPS_WWW_TWITCH_TV_ACTIVATE);
export const TWITCH_ACTIVATE_ADDRESS = `${ACTIVATE_URL.host}${ACTIVATE_URL.pathname}`;

// ! Twitch's own channel points rule: a subscribed channel gives this much more per minute, by tier.
export const SUB_POINTS_MULTIPLIERS: SubPointsMultipliersType = { min: 1.2, max: 2 };
