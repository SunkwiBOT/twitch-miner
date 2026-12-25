import type { SiteNotificationSettingsType } from "../lib/bindings/SiteNotificationSettingsType";
import { t } from "../lib/i18n/i18n.svelte";

export const PLATFORM_NOTIFY_AFTER_CAMPAIGNS = {
  drop_unlinked: () => t.notify_drop_unlinked(),
  creator_badge_obtained: () => t.event_kind_creator_badge_obtained(),
  creator_badge_lost: () => t.event_kind_creator_badge_lost(),
  campaign_unlinked: () => t.notify_campaign_unlinked(),
  owned_unfinishable: () => t.notify_owned_unfinishable(),
  bonus_claimed: () => t.notify_bonus_claimed(),
  prediction_placed: () => t.notify_prediction_placed(),
  prediction_result: () => t.notify_prediction_result(),
  betting_stopped: () => t.notify_betting_stopped(),
};

export const PLATFORM_NOTIFY_AFTER_STREAMS = {
  raid: () => t.notify_raid(),
  moment: () => t.notify_moment(),
  chat_mention: () => t.notify_chat_mention(),
};

export const PLATFORM_NOTIFY_LAST = {};

// ! The site events Twitch Miner sends, in the order the Notifications settings list them.
export const PLATFORM_SITE_EVENTS: readonly (keyof SiteNotificationSettingsType)[] = [
  "badge_obtained",
  "campaign_finished",
  "action_needed",
  "points_gain",
  "prediction_started",
  "prediction_ended",
  "prediction_won",
  "prediction_lost",
];
