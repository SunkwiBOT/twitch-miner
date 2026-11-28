import { mount } from "svelte";

import "@fontsource-variable/inter";
import "./theme.css";

import App from "./components/layout/App.svelte";
import LockWarningToast from "./components/layout/LockWarningToast.svelte";
import ToastCard from "./components/layout/ToastCard.svelte";
import DemoBanner from "$demo-banner";
import { isTauri } from "./lib/api/tauri";
import { DEMO_MODE } from "./lib/demo/demo.constants";
import { prepareLanguage } from "./lib/i18n/i18n.svelte";
import { applySavedTheme } from "./lib/state/preferences.svelte";
import { start } from "./lib/state/session";
import { setLockWarningCard, setToastCard } from "./lib/state/toasts";
import { followUpdates } from "./lib/updates/updates.svelte";

setToastCard(ToastCard);
setLockWarningCard(LockWarningToast);
applySavedTheme();

if (isTauri()) {
  window.addEventListener("contextmenu", (event) => {
    const editable =
      event.target instanceof Element && event.target.closest("input, textarea, [contenteditable]");

    if (!editable && !window.getSelection()?.toString()) {
      event.preventDefault();
    }
  });
}

// ! Web dashboard only, where a browser allows a service worker (HTTPS or localhost), never the
// demo (no offline screen there, and `/sw.js` must not shadow the host site's own).
if (
  !DEMO_MODE &&
  !isTauri() &&
  import.meta.env.PROD &&
  window.isSecureContext &&
  "serviceWorker" in navigator
) {
  navigator.serviceWorker
    .register("/sw.js", { updateViaCache: "none" })
    .catch((e: unknown) => console.warn("the offline screen could not be set up", e));
}

const target = document.getElementById("app");

if (target) {
  prepareLanguage()
    .then(() => {
      // ! After `prepareLanguage()`, not before: the banner's text goes through `t.*()` too, and
      // the language chunk is not loaded yet at the top of this module.
      if (DEMO_MODE) {
        document.documentElement.classList.add("demo-mode");
        mount(DemoBanner, { target: document.body, anchor: target });
      }

      mount(App, { target });

      return start();
    })
    .then(followUpdates)
    .catch((e: unknown) => console.error("the interface could not start", e));
}
