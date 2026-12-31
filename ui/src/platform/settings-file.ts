import type { SettingsFileKey, SettingsPart } from "../lib/accounts/settings-file";
import { AccountSettingsSection } from "../lib/state/routes.constants";

// ! The part of a settings file each setting goes with: the section of the account's settings page
// it is found in, or that its own page belongs to.
export const PLATFORM_SETTINGS_PARTS: Record<SettingsFileKey, SettingsPart> = {
  farm: AccountSettingsSection.DROPS,
  drops: AccountSettingsSection.DROPS,
  badges: AccountSettingsSection.DROPS,
  channel_points: AccountSettingsSection.POINTS,
  exclusions: AccountSettingsSection.EXCLUSIONS,
  steam_links: AccountSettingsSection.DROPS,
  slots_mode: AccountSettingsSection.SLOTS,
  single_priority: AccountSettingsSection.SLOTS,
  sync_account: AccountSettingsSection.ACCOUNT,
};

// ! Each renewal of a Twitch sign-in ends the one before it: two computers never share one.
export const SIGN_IN_ON_ONE_COMPUTER: boolean = true;
