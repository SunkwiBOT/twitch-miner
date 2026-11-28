import { getCurrentWindow } from "@tauri-apps/api/window";

import { isTauri } from "../api/tauri";

// ! Steam-account-switcher style: a background or minimized window spends far less, the mining
// itself never slows (that runs server-side, this store only throttles the UI that watches it).
export const ACTIVITY_SLOWDOWN_FACTOR = 10;

export const activity = $state({ isActive: true });

type ActivityListenerType = (isActive: boolean) => void;

const listeners = new Set<ActivityListenerType>();

// ! For code that cannot read `activity.isActive` reactively (outside a component or `$effect`,
// e.g. an imperative timer loop): the one place every such consumer plugs into instead of its
// own `visibilitychange`/focus listeners.
export const onActivityChange = (listener: ActivityListenerType): (() => void) => {
  listeners.add(listener);

  return () => {
    listeners.delete(listener);
  };
};

const computeActive = (): boolean => document.visibilityState === "visible" && document.hasFocus();

const setActive = (next: boolean): void => {
  if (activity.isActive === next) {
    return;
  }

  activity.isActive = next;

  if (next) {
    document.documentElement.removeAttribute("data-activity-idle");
  } else {
    document.documentElement.setAttribute("data-activity-idle", "");
  }

  for (const listener of listeners) {
    listener(next);
  }
};

const sync = (): void => setActive(computeActive());

document.addEventListener("visibilitychange", sync);
window.addEventListener("focus", sync);
window.addEventListener("blur", sync);

// ! The DOM events above already fire on most platforms when a Tauri window is minimized or
// loses focus, but not reliably on every OS: these two cover it directly.
if (isTauri()) {
  const win = getCurrentWindow();

  void win.onFocusChanged(({ payload: focused }) => {
    setActive(focused && computeActive());
  });

  void win.onResized(() => {
    void win.isMinimized().then((minimized) => {
      setActive(!minimized && computeActive());
    });
  });
}

// ! Every UI interval/poll reads its rate through this instead of its own ad hoc multiplier.
export const scaledInterval = (baseMs: number): number =>
  activity.isActive ? baseMs : baseMs * ACTIVITY_SLOWDOWN_FACTOR;
