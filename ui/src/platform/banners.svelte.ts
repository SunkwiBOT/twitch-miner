import { fetchBanners } from "./client";
import { coreLimits } from "../lib/state/limits";

export const knownBanners: Partial<Record<string, string>> = $state({});
const bannersAsked = new Set<string>();

const fetchBannerBatches = async (logins: string[]): Promise<void> => {
  const lookupMax = coreLimits().channels_lookup_max;

  for (let from = 0; from < logins.length; from += lookupMax) {
    const batch = logins.slice(from, from + lookupMax);

    try {
      Object.assign(knownBanners, await fetchBanners(batch));
    } catch (e: unknown) {
      for (const login of batch) {
        bannersAsked.delete(login);
      }
    }
  }
};

export const ensureBanners = (logins: string[]): void => {
  const wanted = logins.filter((login) => !bannersAsked.has(login));

  if (wanted.length === 0) {
    return;
  }

  for (const login of wanted) {
    bannersAsked.add(login);
  }

  void fetchBannerBatches(wanted);
};
