import type { Component } from "svelte";

import SteamLinksPicker from "../components/account/farm/SteamLinksPicker.svelte";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import { FarmRowKind } from "../lib/bindings/FarmRowKind";

// ! A farm row's own choice under its description, apart from the rows' data (`farm.ts`): a module
// that reads the rows outside a page (the demo's previews) never loads a component.
export const PLATFORM_FARM_ROW_EXTRAS: Partial<
  Record<FarmRowKind, Component<{ account: AccountSnapshotType }>>
> = {
  [FarmRowKind.STEAM_GAMES]: SteamLinksPicker,
};
