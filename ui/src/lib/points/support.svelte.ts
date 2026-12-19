import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";

export const supportOn = (account: AccountSnapshotType, login: string): boolean =>
  account.settings.channel_points.streamers.some(
    (streamer) => streamer.login === login && streamer.enabled,
  );

// ! The core keeps DropsAlerts in every list it sends: only its switch changes.
export const setSupportEnabled = (
  settings: AccountSettingsType,
  login: string,
  enabled: boolean,
): void => {
  const entry = settings.channel_points.streamers.find((streamer) => streamer.login === login);

  if (entry) {
    entry.enabled = enabled;
  }
};
