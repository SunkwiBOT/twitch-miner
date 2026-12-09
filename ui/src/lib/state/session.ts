import {
  fetchAppInfo,
  fetchAuthStatus,
  fetchSnapshot,
  fetchStartupProblem,
  onCloseRequested,
  requestBadgesRefresh,
  sendCommand,
  subscribe,
} from "../api/client";
import { isTauri } from "../api/tauri";
import type { UnsubscribeType } from "../api/tauri";
import type { CommandType } from "../bindings/CommandType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { EventKind } from "../bindings/EventKind";
import { forgetChannelLookups } from "../channels/channels.svelte";
import type { SnapshotType } from "../bindings/SnapshotType";
import { describeError, toApiError } from "../errors/errors.utils";
import { eventText } from "../events/event-text.utils";
import { EVENT_KIND_LABELS } from "../events/labels.utils";
import { number } from "../format.utils";
import { IconName } from "../icons.constants";
import { t } from "../i18n/i18n.svelte";
import { noteBurstProgress } from "../spam/spam.svelte";
import { strong } from "../text.utils";
import { notifyUpdate } from "../updates/update-notification.utils";
import {
  forgetSavedSettings,
  keepPendingSettings,
  settingsPending,
  settleSettings,
} from "./account-settings.svelte";
import { app } from "./app.svelte";
import { overlay } from "./overlay.svelte";
import { keepPendingPreferences, preferencesPending, showPreferences } from "./preferences.svelte";
import { followSnapshotAccounts, startRouting } from "./router";
import { closeSheets } from "./sheets";
import { LIVE_EVENTS_MAX, RELOAD_WAIT_MS, ToastKind } from "./state.constants";
import { accountImage, dismissToasts, toast } from "./toasts";

export const isDashboardLocked = (): boolean => !isTauri() && !app.auth.authorized;

export const isVaultLocked = (): boolean => app.snapshot?.vault.unlocked === false;

export const isLocked = (): boolean => isDashboardLocked() || isVaultLocked();

let pageBuild: string | null = null;
let reloadWait: ReturnType<typeof setInterval> | undefined;
let unsubscribe: UnsubscribeType | null = null;

const busy = (): boolean =>
  overlay.unsaved ||
  settingsPending() ||
  preferencesPending() ||
  document.querySelector('[role="dialog"]') !== null;

// ! A dashboard tab open through an update keeps the old interface: it reloads once nothing is edited or saved, a toast offers it meanwhile.
const followServerBuild = (snapshot: SnapshotType): void => {
  const build = snapshot.build ?? snapshot.version;

  if (isTauri() || build === pageBuild) {
    return;
  }

  if (pageBuild === null) {
    pageBuild = build;

    return;
  }

  pageBuild = build;

  if (!busy()) {
    location.reload();

    return;
  }

  toast(ToastKind.INFO, t.dashboard_updated_title(), {
    description: t.dashboard_updated({ version: strong(snapshot.version) }),
    key: "dashboard-updated",
    action: { label: t.dashboard_reload(), icon: IconName.REFRESH, run: () => location.reload() },
  });

  clearInterval(reloadWait);
  reloadWait = setInterval(() => {
    if (!busy()) {
      location.reload();
    }
  }, RELOAD_WAIT_MS);
};

const applySnapshot = (snapshot: SnapshotType): void => {
  followServerBuild(snapshot);
  keepPendingPreferences(snapshot);
  keepPendingSettings(snapshot);
  app.snapshot = snapshot;
  showPreferences(snapshot.settings);
  followSnapshotAccounts(snapshot);
  notifyUpdate(snapshot.update_available?.version);
};

export const refresh = async (): Promise<void> => {
  try {
    applySnapshot(await fetchSnapshot());
  } catch (e: any) {
    reportFailure(e);
  }
};

// ! The toasts go too: a toast may name an account or reopen a dialog.
export const sessionEnded = (): void => {
  app.auth = { ...app.auth, authorized: false, checked: true };
  unsubscribe?.();
  unsubscribe = null;
  app.snapshot = null;
  forgetChannelLookups();
  app.liveEvents = [];
  app.logsAccount = null;
  app.statsCurveTarget = null;
  app.loginDialog = false;
  app.feedbackDialog = false;
  closeSheets();
  app.navDrawer = false;
  dismissToasts();
};

export const sessionEndedBy = (e: unknown): boolean => {
  if (toApiError(e).code !== ErrorApiMessage.UNAUTHORIZED) {
    return false;
  }

  sessionEnded();

  return true;
};

// ! False when a 401 ended the session instead: nothing is left to refresh.
export const reportFailure = (e: unknown): boolean => {
  if (sessionEndedBy(e)) {
    return false;
  }

  toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });

  return true;
};

// ! An account command waits for the pending save, then drops the copy kept: some (`SET_ACCOUNT_SETTINGS`) change the settings.
export const run = async (command: CommandType, success?: string): Promise<boolean> => {
  try {
    if ("account_id" in command) {
      await settleSettings(command.account_id);
    }

    await sendCommand(command);

    if ("account_id" in command && forgetSavedSettings(command.account_id)) {
      await refresh();
    }

    if (success) {
      toast(ToastKind.SUCCESS, success);
    }

    return true;
  } catch (e: any) {
    reportFailure(e);

    return false;
  }
};

const refreshFeed = async (
  request: () => Promise<number>,
  title: () => string,
  description: (args: { count: number; formattedCount: string }) => string,
): Promise<void> => {
  try {
    const count = await request();

    toast(ToastKind.SUCCESS, title(), {
      description: description({ count, formattedCount: strong(number(count)) }),
    });
  } catch (e: unknown) {
    if (!reportFailure(e)) {
      return;
    }
  }

  await refresh();
};

export const refreshBadges = (): Promise<void> =>
  refreshFeed(
    async () => (await requestBadgesRefresh()).count,
    t.badges_refreshed_title,
    t.badges_refreshed,
  );

export const checkSession = async (): Promise<boolean> => {
  try {
    const status = await fetchAuthStatus();

    if (!status.authorized) {
      sessionEnded();
    }

    return true;
  } catch {
    // ! A header session is re-checked on every reconnect (its own short
    // TTL forces one every few minutes): once the proxy can no longer
    // vouch for it, every retry fails the same way forever, so show the
    // lock or password screen instead of "Reconnecting…" with no way out.
    // A cookie or bearer session keeps retrying through an ordinary network
    // blip without ending early: only via_header distinguishes the two.
    if (app.auth.via_header) {
      sessionEnded();
    }

    return false;
  }
};

const TOAST_EVENT_KINDS: Partial<Record<EventKind, ToastKind>> = {
  [EventKind.DROP_CLAIMED]: ToastKind.SUCCESS,
  [EventKind.DROP_UNLINKED]: ToastKind.INFO,
  [EventKind.LOGIN_COMPLETED]: ToastKind.SUCCESS,
  [EventKind.SESSION_EXPIRED]: ToastKind.ERROR,
  [EventKind.CHAT_MENTION]: ToastKind.INFO,
};

export const connect = async (): Promise<void> => {
  await refresh();
  unsubscribe?.();
  unsubscribe = await subscribe({
    onSnapshot: applySnapshot,
    onEvent: (event) => {
      app.liveEvents = [event, ...app.liveEvents].slice(0, LIVE_EVENTS_MAX);

      if (event.kind === EventKind.UPDATE_AVAILABLE) {
        notifyUpdate(event.context.version);
      }

      const kind = TOAST_EVENT_KINDS[event.kind];

      if (kind === undefined) {
        return;
      }

      const known = accountImage(event.account_id, event.account_login);
      const account = {
        url: event.context.account_avatar ?? known.url,
        name: event.context.account_name ?? known.name,
        channel: null,
      };

      toast(kind, EVENT_KIND_LABELS[event.kind](), {
        description:
          event.kind === EventKind.LOGIN_COMPLETED
            ? undefined
            : eventText(event, { channelShown: false, linked: false }).text,
        account,
      });
    },
    onBurst: noteBurstProgress,
    onSessionEnded: sessionEnded,
    onConnection: (connected) => {
      app.connected = connected;

      if (connected) {
        void refresh();
      } else {
        void checkSession();
      }
    },
  });
};

export const start = async (): Promise<void> => {
  app.startupProblem = await fetchStartupProblem();

  if (app.startupProblem) {
    return;
  }

  startRouting();

  try {
    app.info = await fetchAppInfo();
    await onCloseRequested(() => {
      app.closeDialog = true;
    });
  } catch (e: any) {
    console.warn("desktop details unavailable", e);
  }

  try {
    const status = await fetchAuthStatus();

    app.auth = { ...status, checked: true };
  } catch (e: any) {
    app.auth = { ...app.auth, checked: true };
    toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
  }

  if (app.auth.authorized) {
    await connect();
  }
};
