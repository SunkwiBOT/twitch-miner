import { CommandName } from "./bindings/CommandName";
import type { SnapshotType } from "./bindings/SnapshotType";
import type { SteamLinkViewType } from "./bindings/SteamLinkViewType";
import { t } from "./i18n/i18n.svelte";
import { app } from "./state/app.svelte";
import { refresh, run } from "./state/session";
import { ToastKind } from "./state/state.constants";
import { toast } from "./state/toasts";
import { steamLinkName } from "./steam.utils";
import { strong } from "./text.utils";

// ! What the Steam pages do, apart from the data helpers of `steam.utils.ts` that the rows' data
// (`platform/farm.ts`) and the demo read outside a page.
// ! The site's list read again, once the user linked one more Steam account there: `false`
// when none joined, `null` when the read failed (already told).
export const readSteamLinks = async (before: SnapshotType): Promise<boolean | null> => {
  const known = new Set(before.steam.links.map((link) => link.steam_id));

  if (!(await run({ command: CommandName.READ_STEAM_LINKS }))) {
    return null;
  }

  await refresh();

  return (app.snapshot?.steam.links ?? []).some((link) => !known.has(link.steam_id));
};

// ! Answers once the read is over: its outcome is in the snapshot.
export const refreshSteamLink = async (link: SteamLinkViewType): Promise<boolean> => {
  const done = await run({ command: CommandName.REFRESH_STEAM_LINK, steam_id: link.steam_id });

  if (done) {
    toast(ToastKind.SUCCESS, t.steam_library_read(), {
      description: t.steam_link_refreshed({ steam: strong(steamLinkName(link)) }),
    });
  }

  return done;
};

export const unlinkSteamLink = async (link: SteamLinkViewType): Promise<boolean> => {
  const done = await run({ command: CommandName.UNLINK_STEAM_LINK, steam_id: link.steam_id });

  if (done) {
    toast(ToastKind.SUCCESS, t.steam_unlinked(), {
      description: t.steam_link_unlinked({ steam: strong(steamLinkName(link)) }),
    });
  }

  return done;
};
