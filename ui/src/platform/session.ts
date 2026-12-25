import { EventKind } from "../lib/bindings/EventKind";
import type { SnapshotType } from "../lib/bindings/SnapshotType";
import { noteBurstProgress } from "../lib/spam/spam.svelte";
import { ToastKind } from "../lib/state/state.constants";

export const PLATFORM_EVENT_TOASTS = {
  [EventKind.CHAT_MENTION]: ToastKind.INFO,
  [EventKind.CREATOR_BADGE_OBTAINED]: ToastKind.SUCCESS,
  [EventKind.CREATOR_BADGE_READY]: ToastKind.INFO,
  [EventKind.SUPPORT_REDEEMED]: ToastKind.SUCCESS,
  [EventKind.SUPPORT_REDEEM_REFUSED]: ToastKind.ERROR,
};

// ! The push channel's own messages beside the shared ones: a spam burst's progress.
export const PLATFORM_LISTENERS = { onBurst: noteBurstProgress };

// ! The device code's flow: its progress shows at once, even behind twitch.tv's window.
export const platformSignIn = (snapshot: SnapshotType): unknown => snapshot.login?.status ?? null;
