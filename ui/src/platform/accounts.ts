import { newStreamer } from "../lib/accounts/import.svelte";
import type { AccountRemovalType } from "../lib/accounts/removal.types";
import type { SetupStreamersSwitchType } from "../lib/accounts/streamer-slots.types";
import { AccountSource } from "../lib/bindings/AccountSource";
import type { AccountAlertType } from "../lib/accounts/account-alert.types";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import { BesideFallback } from "../lib/bindings/BesideFallback";
import { CommandName } from "../lib/bindings/CommandName";
import { peopleMarkers } from "../lib/format.utils";
import { PointsReason } from "../lib/bindings/PointsReason";
import type { SlotViewType } from "../lib/bindings/SlotViewType";
import { WatchSignals } from "../lib/bindings/WatchSignals";
import { liveCount, number } from "../lib/format.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { app } from "../lib/state/app.svelte";
import { ticker } from "../lib/state/ticker.svelte";
import { code, type LiveTextType, personMarker, strong } from "../lib/text.utils";
import { liveAgo } from "../lib/time/time.utils";
import { TWITCH_ACTIVATE_ADDRESS } from "./platform.constants";
import { supportChannelOf } from "./support";

// ! Drops Twitch holds back on this account, or its two points channels next to the Drop
// given up until the next broadcast, said wherever the account shows.
export const accountAlert = (account: AccountSnapshotType): AccountAlertType | null => {
  if (account.drops_held) {
    return { text: t.account_drops_hold({ count: strong(account.drops_held) }), logged: true };
  }

  const fallback = account.beside_fallback;

  if (!fallback) {
    return null;
  }

  return {
    text:
      fallback.reason === BesideFallback.POINTS_FLAT && fallback.channel
        ? t.beside_fallback_points({ channel: strong(fallback.channel) })
        : t.beside_fallback_drop(),
    logged: false,
  };
};

const BONUS_DIGITS = 5;

export const accountStats = ({ stats }: AccountSnapshotType): LiveTextType[] => [
  ...(stats.bonuses_claimed > 0
    ? [
        liveCount(stats.bonuses_claimed, BONUS_DIGITS, (bonusCount) =>
          t.accounts_stats_bonuses({ bonusCount }),
        ),
      ]
    : []),
  ...(stats.predictions_won + stats.predictions_lost > 0
    ? [
        {
          text: t.accounts_stats_bets({
            won: strong(number(stats.predictions_won)),
            lost: strong(number(stats.predictions_lost)),
          }),
          widest: [],
        },
      ]
    : []),
];

// ! A session signed in with a code is always revoked on Twitch; one from an imported token only
// when the user asks.
export const accountRemoval: AccountRemovalType = {
  revocable: (account) => account.source === AccountSource.IMPORTED_TOKEN,
  revokeLabel: (count) =>
    count === 1 ? t.account_remove_revoke_label() : t.accounts_remove_revoke_many_label(),
  command: (account, revoke) => ({
    command: CommandName.REMOVE_ACCOUNT,
    account_id: account.id,
    revoke_token: account.source !== AccountSource.IMPORTED_TOKEN || revoke,
  }),
  text: (accounts) => {
    if (accounts.length > 1) {
      return t.accounts_remove_many_text({ account: peopleMarkers(0, accounts.length) });
    }

    return accounts[0]?.source === AccountSource.IMPORTED_TOKEN
      ? t.accounts_remove_text_imported_token({ account: personMarker(0) })
      : t.accounts_remove_text({ account: personMarker(0) });
  },
};

export const noAccountsText = (): string =>
  t.dashboard_no_accounts_text({ activateAddress: code(TWITCH_ACTIVATE_ADDRESS) });

// ! When Twitch last counted a watched minute on this slot.
// ! Why a channel is watched when it is not plain to see, in the Journal's own words.
export const slotReason = ({ purpose }: SlotViewType): string | null => {
  if (purpose.kind !== "POINTS") {
    return null;
  }

  switch (purpose.reason) {
    case PointsReason.FOLLOWED:
      return t.ev_watch_points_followed_short();
    case PointsReason.SUPPORT:
      return t.ev_watch_points_support_short();
    case PointsReason.DAILY_WATCH:
      return t.ev_watch_points_daily_watch_short();
    default:
      return null;
  }
};

export const slotLastMinute = (slot: SlotViewType): LiveTextType | null =>
  slot.last_beacon_at
    ? liveAgo(slot.last_beacon_at, ticker.now, (lastMinuteTime) =>
        t.slot_last_minute({ lastMinuteTime }),
      )
    : null;

const SEGMENT_DIGITS = 4;

// ! How many video segments Twitch was asked for on this slot, and a Drop's stream that only
// gets the video says so: its channel earns no points.
export const slotSegments = (slot: SlotViewType): LiveTextType | null => {
  switch (slot.signals) {
    case WatchSignals.BEACON_ONLY:
      return null;
    case WatchSignals.VIDEO_ONLY:
      return liveCount(slot.segments_requested, SEGMENT_DIGITS, (segmentCount) =>
        t.slot_video_only({ segmentCount }),
      );
    case WatchSignals.FULL:
      return liveCount(slot.segments_requested, SEGMENT_DIGITS, (segmentCount) =>
        t.slot_segments({ segmentCount }),
      );
  }
};

// ! « Support DropsAlerts » in the setup wizard's streamers step: on for accounts just added, kept
// out of the chips (it always sits at the end of the list, switched on or off).
export const PLATFORM_SETUP_STREAMERS_SWITCH: SetupStreamersSwitchType | null = {
  title: () => t.support_title(),
  hint: () => t.support_setup_hint(),
  offered: (account) => supportChannelOf(account) !== null,
  fresh: true,
  current: (streamers) =>
    streamers.some(
      (streamer) => streamer.login === app.snapshot?.support_channel && streamer.enabled,
    ),
  hides: (login) => login === app.snapshot?.support_channel,
  apply: (streamers, on) => {
    const login = app.snapshot?.support_channel;

    if (!login) {
      return streamers;
    }

    return streamers.some((streamer) => streamer.login === login)
      ? streamers.map((streamer) =>
          streamer.login === login ? { ...streamer, enabled: on } : streamer,
        )
      : [...streamers, { ...newStreamer(login), enabled: on }];
  },
};
