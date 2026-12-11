import type { BinaryAssetType } from "../bindings/BinaryAssetType";
import { locale } from "../i18n/i18n.svelte";
import { REPO_URL } from "../partners.constants";
import {
  BINARY_PATH,
  BINARY_SERVICE,
  BYTES_PER_MEGABYTE,
  BrowserPermission,
  MEGABYTE_UNIT,
} from "./updates.constants";

type UpdateBannerInputType = {
  desktop: boolean;
  permission: BrowserPermission | null;
  enabled: boolean;
  dismissed: boolean;
};

// ! Only a browser still undecided is asked: a blocked one needs its site settings, the Settings page says so.
export const updateBannerShown = ({
  desktop,
  permission,
  enabled,
  dismissed,
}: UpdateBannerInputType): boolean =>
  !desktop && enabled && !dismissed && permission === BrowserPermission.DEFAULT;

export const megabytes = (bytes: number): string =>
  new Intl.NumberFormat(locale.current, {
    style: "unit",
    unit: MEGABYTE_UNIT,
    maximumFractionDigits: 1,
  }).format(bytes / BYTES_PER_MEGABYTE);

// ! The exact file for this server's own processor (`binary_asset` in the snapshot), of
// the version the update announces.
export const binaryUpdateCommands = (asset: BinaryAssetType, version: string): string[] => [
  `curl -LO ${REPO_URL}/releases/download/v${version}/${asset.prefix}${asset.arch}`,
  `sudo install -m 755 ${asset.prefix}${asset.arch} ${BINARY_PATH}`,
  `sudo systemctl restart ${BINARY_SERVICE}`,
];
