import { Theme } from "../lib/bindings/Theme";
import { t } from "../lib/i18n/i18n.svelte";
import { app } from "../lib/state/app.svelte";
import {
  applyTheme,
  perViewer,
  setPreference,
  viewerPreferences,
} from "../lib/state/preferences.svelte";

export const toggleTheme = (): Promise<void> =>
  setPreference({ theme: app.snapshot?.settings.theme === Theme.LIGHT ? Theme.DARK : Theme.LIGHT });

export const applySavedTheme = (): void => {
  const theme = perViewer() ? viewerPreferences().theme : undefined;

  if (theme) {
    applyTheme(theme);
  }
};

// ! The theme setting's label, for the hint naming what App settings › General holds.
export const themeSettingLabel = (): string | null => t.settings_theme();

export const toasterTheme = (): "light" | "dark" =>
  app.snapshot?.settings.theme === Theme.LIGHT ? "light" : "dark";
