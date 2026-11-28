// Generic, host-agnostic contract: any host page embedding the demo (drops-web today, a future
// Kick demo tomorrow) may set `window.__DEMO_USER_READY__` to a promise of the visitor's display
// name and avatar, read same-origin in the browser from its own session. This module never knows
// which site or which endpoint supplied it: no URL, no provider name, hard-coded here.
export type DemoUserType = { displayName: string; avatarUrl: string };

declare global {
  // oxlint-disable-next-line typescript/consistent-type-definitions
  interface Window {
    __DEMO_USER_READY__?: Promise<DemoUserType | null>;
  }
}

const MAX_NAME_LENGTH = 32;
// Strips control characters only: display_name already renders as text, never `@html`, in every
// account view; still treated as untrusted input, length-capped, never HTML.
// oxlint-disable-next-line no-control-regex
const CONTROL_CHARS = /[\u0000-\u001f\u007f]/g;

const sanitizeName = (value: unknown): string | null => {
  if (typeof value !== "string") {
    return null;
  }

  const trimmed = value.replace(CONTROL_CHARS, "").trim().slice(0, MAX_NAME_LENGTH);

  return trimmed.length > 0 ? trimmed : null;
};

const sanitizeAvatar = (value: unknown): string | null => {
  if (typeof value !== "string") {
    return null;
  }

  try {
    const url = new URL(value, location.origin);

    return url.protocol === "https:" ? url.toString() : null;
  } catch {
    return null;
  }
};

export const readDemoUser = async (): Promise<DemoUserType | null> => {
  try {
    const raw = await window.__DEMO_USER_READY__;

    if (!raw) {
      return null;
    }

    const displayName = sanitizeName(raw.displayName);
    const avatarUrl = sanitizeAvatar(raw.avatarUrl);

    return displayName && avatarUrl ? { displayName, avatarUrl } : null;
  } catch {
    return null;
  }
};
