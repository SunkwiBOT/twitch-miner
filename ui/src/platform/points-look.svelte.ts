import { SvelteMap } from "svelte/reactivity";

import type { ChannelPointsLookType } from "../lib/points/points-look.types";
import { app } from "../lib/state/app.svelte";

// ! Read with the rewards of a channel outside every account's list (Channel points spam).
const read = new SvelteMap<string, ChannelPointsLookType>();

const listed = $derived(
  new Map(
    (app.snapshot?.accounts ?? []).flatMap((account) =>
      account.streamers.flatMap(({ login, points }) =>
        points.look ? [[login, points.look] as const] : [],
      ),
    ),
  ),
);

// ! A Twitch channel may name its points and draw their icon: told by the read of its balance.
export const pointsLook = (login: string): ChannelPointsLookType | undefined =>
  listed.get(login) ?? read.get(login);

export const rememberPointsLook = (
  login: string,
  look: ChannelPointsLookType | undefined,
): void => {
  if (look) {
    read.set(login, look);
  } else {
    read.delete(login);
  }
};
