import type { SheetType } from "../lib/state/app.svelte";

export type PlatformAppStateType = { badgeSheet: SheetType | null };

export const PLATFORM_APP_STATE: PlatformAppStateType = { badgeSheet: null };
