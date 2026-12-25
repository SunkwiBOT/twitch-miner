import type { AccountSwitchType } from "../lib/accounts/account-switches";
import { t } from "../lib/i18n/i18n.svelte";
import { AccountField } from "../lib/state/state.constants";
import { EVOLUTIONS_SETTING_ROW } from "./campaign-states";

// ! What an account farms besides its master switches: nothing more on Twitch.
export const PLATFORM_FARM_SWITCHES: readonly AccountSwitchType[] = [];

export const PLATFORM_DROPS_SWITCHES: readonly AccountSwitchType[] = [
  {
    key: EVOLUTIONS_SETTING_ROW,
    field: AccountField.BADGE_EVOLUTIONS,
    title: () => t.badges_evolutions_title(),
    hint: () => t.badges_evolutions_hint(),
    on: (settings) => settings.badges.evolutions,
    set: (settings, on) => {
      settings.badges.evolutions = on;
    },
  },
];
