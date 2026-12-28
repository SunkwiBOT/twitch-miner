import type { Component } from "svelte";

import SupportBanner from "../components/account/points/SupportBanner.svelte";
import SupportRewards from "../components/account/points/SupportRewards.svelte";
import { type CountedType, FreeReason } from "../lib/accounts/places.utils";
import { streamerExcluded } from "../lib/accounts/exclusions.utils";
import { t } from "../lib/i18n/i18n.svelte";
import type { AccountSettingsType } from "../lib/bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type {
  PointsBannerPropsType,
  SupportBadgeType,
  SupportOfferOfType,
  SupportSlotType,
} from "../lib/points/points.utils";
import { setSupportEnabled, supportOn } from "../lib/points/support.svelte";
import { updateAccountSettings } from "../lib/state/account-settings.svelte";
import { app } from "../lib/state/app.svelte";
import { accountChange, changedWhenSaved } from "../lib/state/bulk.svelte";
import { ChangeKind } from "../lib/state/state.constants";
import { openSupportInfo } from "../lib/points/support-info.svelte";

// ! The same switch as the Points settings' « Support » one: saved, told and offered alike.
const enableSupport = (account: AccountSnapshotType, login: string): Promise<boolean> => {
  const apply = (settings: AccountSettingsType): void => setSupportEnabled(settings, login, true);

  return changedWhenSaved(
    updateAccountSettings(account.id, apply),
    account.id,
    accountChange(ChangeKind.SETTINGS),
    apply,
  );
};

const FREE_WITH_SUPPORT: Record<FreeReason, (count: CountedType) => string> = {
  [FreeReason.EMPTY_LIST]: (count) => t.overview_free_empty_support(count),
  [FreeReason.PAUSED]: (count) => t.overview_free_paused_support(count),
  [FreeReason.OFFLINE]: (count) => t.overview_free_offline_support(count),
};

export const supportChannelOf = (account: AccountSnapshotType): string | null =>
  app.snapshot && account.id !== app.snapshot.support_channel_id
    ? app.snapshot.support_channel
    : null;

export const PLATFORM_SUPPORT_SLOT: SupportSlotType | null = {
  hint: (follows) => (follows ? t.support_slot_hint_follows() : t.support_slot_hint()),
  keep: () => t.support_slot_keep(),
};

export const PLATFORM_POINTS_BANNERS: Component<PointsBannerPropsType>[] = [SupportBanner];

// ! Its popover: what DropsAlerts' points earn, with each bot's dashboard and vote.
export const PLATFORM_SUPPORT_BADGE: SupportBadgeType | null = {
  label: () => t.support_badge(),
  title: () => t.support_title(),
  details: SupportRewards,
};

// ! An account that does not watch DropsAlerts: the tip of an idle points slot offers it.
export const supportOffer: SupportOfferOfType | null = (account: AccountSnapshotType) => {
  const login = supportChannelOf(account);

  return login && !supportOn(account, login) && !streamerExcluded(account, login)
    ? {
        free: (reason, count) => FREE_WITH_SUPPORT[reason](count),
        label: () => t.activity_support_enable(),
        title: () => t.support_title(),
        hint: () => t.farm_viewing_support(),
        login,
        enable: () => enableSupport(account, login),
        more: () => openSupportInfo(account.id),
      }
    : null;
};
