// Generic, host-agnostic contract: any host page embedding the demo (drops-web today, a future
// Kick demo tomorrow) may set `window.__DEMO_CATALOGUE_READY__` to a promise of the catalogue it
// already cached server-side, in the shape its own public `/api/twitch/drops` and
// `/api/twitch/badges` answer. This module never fetches anything itself, never knows which site
// or which key supplied the data, and spends no visitor's own anonymous quota: `null`, a missing
// part, or a rejected promise falls back to the bundled fictional data (`demo-live.ts`).
export type DemoCatalogueType = {
  drops: unknown;
  badges: unknown;
};

declare global {
  // oxlint-disable-next-line typescript/consistent-type-definitions
  interface Window {
    __DEMO_CATALOGUE_READY__?: Promise<DemoCatalogueType | null>;
  }
}

export const readDemoCatalogue = async (): Promise<DemoCatalogueType | null> => {
  try {
    return (await window.__DEMO_CATALOGUE_READY__) ?? null;
  } catch {
    return null;
  }
};
