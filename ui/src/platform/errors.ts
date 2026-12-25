import { BeaconHost } from "../lib/bindings/BeaconHost";
import { ErrorApiMessage } from "../lib/bindings/ErrorApiMessage";
import type { SharedErrorCodeType } from "../lib/errors/errors.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { code } from "../lib/text.utils";

// ! The error codes only Twitch Miner's core answers with, beside the shared ones.
export const PLATFORM_ERROR_MESSAGES: Record<
  Exclude<ErrorApiMessage, SharedErrorCodeType>,
  (code: ErrorApiMessage) => string
> = {
  [ErrorApiMessage.TWITCH_UNAVAILABLE]: () => t.error_twitch_unavailable(),
  [ErrorApiMessage.TWITCH_REJECTED]: () => t.error_twitch_rejected(),
  [ErrorApiMessage.INTEGRITY_CHECK_FAILED]: () => t.error_integrity_check_failed(),
  [ErrorApiMessage.DEVICE_CODE_EXPIRED]: () => t.error_device_code_expired(),
  [ErrorApiMessage.UNKNOWN_REWARD]: () => t.error_unknown_reward(),
  [ErrorApiMessage.REWARD_NOT_REDEEMABLE]: () => t.error_reward_not_redeemable(),
  [ErrorApiMessage.REWARD_PRICE_RAISED]: () => t.error_reward_price_raised(),
  [ErrorApiMessage.BURST_RUNNING]: () => t.error_burst_running(),
  [ErrorApiMessage.BEACON_BLOCKED]: () =>
    t.error_beacon_blocked({
      beaconHost: code(BeaconHost.SPADE_TWITCH_TV),
      beaconScienceHost: code(BeaconHost.SPADE_SCI_TWITCH_TV),
      beaconScienceEdgeHost: code(BeaconHost.SCIENCE_EDGE_EXTERNAL_PROD_ELB_AMAZONAWS_COM),
    }),
  [ErrorApiMessage.BEACON_UNREACHABLE]: () =>
    t.error_beacon_unreachable({ beaconHost: code(BeaconHost.SPADE_TWITCH_TV) }),
  [ErrorApiMessage.VIDEO_UNAVAILABLE]: () => t.error_video_unavailable(),
};

// ! A part of the platform fails on its side, or it answers and says no.
export const PLATFORM_FAILING = ErrorApiMessage.TWITCH_UNAVAILABLE;
export const PLATFORM_REFUSING = ErrorApiMessage.TWITCH_REJECTED;

// ! An account's problems that only signing it in again fixes: their notice has that button.
export const PLATFORM_SIGN_IN_ERRORS: readonly ErrorApiMessage[] = [
  ErrorApiMessage.INTEGRITY_CHECK_FAILED,
];

export const PLATFORM_LOGGED_ERRORS: readonly ErrorApiMessage[] = [
  PLATFORM_FAILING,
  PLATFORM_REFUSING,
  ErrorApiMessage.INTEGRITY_CHECK_FAILED,
  ErrorApiMessage.BEACON_UNREACHABLE,
  ErrorApiMessage.VIDEO_UNAVAILABLE,
];
