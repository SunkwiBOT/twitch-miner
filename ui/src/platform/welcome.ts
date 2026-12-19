import type { SnapshotType } from "../lib/bindings/SnapshotType";
import { t } from "../lib/i18n/i18n.svelte";
import type { PlatformWelcomeType } from "../lib/site-account/site-account.types";

// ! Twitch Miner opens on no welcome: the dashboard is the first thing shown.
export const welcomeDone: (snapshot: SnapshotType) => boolean = () => true;

export const PLATFORM_WELCOME: PlatformWelcomeType | null = null;

// ! What the twitch-alerts.com sign-in brings beyond the shared list: its Steam games mapping.
export const PLATFORM_SITE_BENEFITS: (() => string)[] = [() => t.account_benefit_steam()];
