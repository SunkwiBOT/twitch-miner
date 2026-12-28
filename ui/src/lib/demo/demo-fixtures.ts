import { BalanceOrder } from "../bindings/BalanceOrder";
// ! Sample data for the public demo (`npm run build:demo`): invented accounts, public channels, no
// token. Shapes follow the generated bindings; `demo-backend.ts` ticks the numbers at runtime.
import { DEMO_BET_OPTIONS } from "./demo-betting";
import { DropReadyNotice } from "../bindings/DropReadyNotice";
import { FollowSyncInterval } from "../bindings/FollowSyncInterval";
import type { FollowSyncOptionsType } from "../bindings/FollowSyncOptionsType";
import { asOptions } from "../points/follow-sync.utils";
import { APP_ICON_URL } from "../partners.constants";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { AutoLock } from "../bindings/AutoLock";
import type { ChannelRefType } from "../bindings/ChannelRefType";
import type { ChannelType } from "../bindings/ChannelType";
import { ChatPresence } from "../bindings/ChatPresence";
import { ClockFormat } from "../bindings/ClockFormat";
import { CloseAction } from "../bindings/CloseAction";
import { DateFormat } from "../bindings/DateFormat";
import { BonusChests } from "../bindings/BonusChests";
import { FarmRowKind } from "../bindings/FarmRowKind";
import { FarmSort } from "../bindings/FarmSort";
import { BetTiming } from "../bindings/BetTiming";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import { MilestoneStep } from "../bindings/MilestoneStep";
import { SummaryFormat } from "../bindings/SummaryFormat";
import { SummaryStyle } from "../bindings/SummaryStyle";
import { NotificationMode } from "../bindings/NotificationMode";
import { HistoryRetention } from "../bindings/HistoryRetention";
import { PointsRule } from "../bindings/PointsRule";
import { SlotPurposeKind } from "../bindings/SlotPurposeKind";
import { SlotsMode } from "../bindings/SlotsMode";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { EventCategory } from "../bindings/EventCategory";
import type { EventKind } from "../bindings/EventKind";
import { LocalApiReach } from "../bindings/LocalApiReach";
import type { PointsLookType } from "../bindings/PointsLookType";
import { Strategy } from "../bindings/Strategy";
import { Theme } from "../bindings/Theme";
import { UpdateInterval } from "../bindings/UpdateInterval";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { SpamRewardType } from "../bindings/SpamRewardType";
import { Language } from "../i18n/i18n.constants";
import { readDemoLocale } from "./demo-locale";
import demoAccountChannels from "./demo-account-channels.json";

// ! The demo's own accounts: invented handles, no Twitch or Kick channel by those names, each
// with a picture drawn from its login (`demo-avatar.ts`). Real channels only ever show as watched
// streamers (`DEMO_REAL_CHANNELS`). A file of their own: the notification previews' export names
// them too (`npm run demo:previews`).
export const DEMO_ACCOUNT_CHANNELS: readonly { login: string; displayName: string }[] =
  demoAccountChannels;

// ! The channel the core offers in every account's channel list, last and off until turned on
// (`SUPPORT_LOGIN`).
export const DEMO_SUPPORT_CHANNEL = "dropsalerts";
export const DEMO_SUPPORT_COST = 30_000;
export const DEMO_SUPPORT_CHANNEL_ID = "1613659323";

export const demoChannel = (id: string, login: string): ChannelRefType => ({
  id,
  login,
  display_name: login[0].toUpperCase() + login.slice(1),
});

export type RealChannelType = { id: string; login: string; displayName: string; avatarUrl: string };

// ! Real Twitch channels, chosen because Twitch Miner's own README and demo recordings already
// show them (`docs/media/en/*.avif`): their avatars, from Twitch's public CDN
// (`static-cdn.jtvnw.net`), load for real. Everything beside them (points, viewers, progress)
// stays fake.
export const DEMO_REAL_CHANNELS: readonly RealChannelType[] = [
  {
    id: "real-kaicenat",
    login: "kaicenat",
    displayName: "KaiCenat",
    avatarUrl:
      "https://static-cdn.jtvnw.net/jtv_user_pictures/bf6a04cf-3f44-4986-8eed-5c36bfad542b-profile_image-300x300.png",
  },
  {
    id: "real-laerezh",
    login: "laerezh",
    displayName: "Laerezh",
    avatarUrl:
      "https://static-cdn.jtvnw.net/jtv_user_pictures/83d6670f-4dc0-4eba-b7e9-a57e782f712c-profile_image-300x300.png",
  },
  {
    id: "real-encoore",
    login: "encoore",
    displayName: "Encoore",
    avatarUrl:
      "https://static-cdn.jtvnw.net/jtv_user_pictures/8eee858a-379d-4062-b7df-e30997b09832-profile_image-300x300.png",
  },
  {
    id: "real-counfouzz",
    login: "counfouzz",
    displayName: "COUNFOUZZ",
    avatarUrl:
      "https://static-cdn.jtvnw.net/jtv_user_pictures/963b3fa4-fba8-469a-b0b3-8700d8752fd9-profile_image-300x300.png",
  },
  {
    id: "real-redkhey",
    login: "redkhey",
    displayName: "RedKhey",
    avatarUrl:
      "https://static-cdn.jtvnw.net/jtv_user_pictures/580d1b5f-941b-4067-891e-8ffe039f3a4f-profile_image-300x300.png",
  },
  {
    id: "real-stableronaldo",
    login: "stableronaldo",
    displayName: "stableronaldo",
    avatarUrl:
      "https://static-cdn.jtvnw.net/jtv_user_pictures/020d2ed3-c2f2-4d33-805f-92cf966a9c43-profile_image-300x300.png",
  },
  {
    id: "real-olga",
    login: "olga",
    displayName: "Olga",
    avatarUrl:
      "https://static-cdn.jtvnw.net/user-default-pictures-uv/13e5fa74-defa-11e9-809c-784f43822e80-profile_image-300x300.png",
  },
] as const;

// ! A channel that named its points and drew their icon: fake, as every number beside the channels.
export const DEMO_POINTS_LOOKS: Partial<Record<string, PointsLookType>> = {
  olga: {
    name: "Stars",
    icon_url: `data:image/svg+xml,${encodeURIComponent(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 1.6l3.2 6.9 7.5.9-5.5 5.2 1.4 7.4L12 18.3 5.4 22l1.4-7.4L1.3 9.4l7.5-.9z" fill="#f5b301"/></svg>',
    )}`,
  },
};

// ! A real channel (`DEMO_REAL_CHANNELS`) as the slots and streamer list draw it.
export const realChannelType = (
  real: RealChannelType,
  overrides: Partial<Pick<ChannelType, "live" | "viewers" | "category" | "drops_enabled">> = {},
): ChannelType => ({
  id: real.id,
  login: real.login,
  display_name: real.displayName,
  avatar_url: real.avatarUrl,
  live: overrides.live ?? true,
  drops_enabled: overrides.drops_enabled ?? false,
  viewers: overrides.viewers,
  category: overrides.category,
});

export const demoNewStreamer: StreamerSettingsType = {
  login: "",
  enabled: true,
  claim_bonus: true,
  follow_raids: false,
  claim_moments: true,
  watch_streak: true,
  save_streak: true,
  streak_only: false,
  community_goals: true,
  chat: ChatPresence.NEVER,
  predictions: {
    enabled: false,
    strategy: Strategy.SMART,
    percentage: 10,
    max_points: 10_000,
    min_points: 10,
    timing: BetTiming.BEFORE_CLOSE,
    delay_seconds: 30,
    timing_percent: 80,
    stealth: false,
    percentage_gap: 5,
    min_bettors: 20,
    ...DEMO_BET_OPTIONS,
  },
  milestones: [],
  virtual_strategies: [],
};

// ! As the core's: what spends channel points is off until it is turned on.
const defaultFollowOptions = (): FollowSyncOptionsType => ({
  ...asOptions(structuredClone(demoNewStreamer)),
  community_goals: false,
});

export const defaultAccountSettings = ({
  proxy = "",
  campaigns = true,
  creatorBadges = false,
  points = true,
  autoClaim = true,
  priorityCategories = [],
  streamers = [],
}: {
  proxy?: string;
  // ! The master switches: both campaign sides, the creators' badges, and channel points.
  campaigns?: boolean;
  creatorBadges?: boolean;
  points?: boolean;
  autoClaim?: boolean;
  priorityCategories?: CategoryEntryType[];
  streamers?: StreamerSettingsType[];
} = {}): AccountSettingsType => ({
  enabled: true,
  slots_mode: SlotsMode.TWO_POINTS_CHANNELS,
  single_priority: [SlotPurposeKind.DROP, SlotPurposeKind.POINTS],
  proxy,
  farm: {
    masters: { drops: campaigns, badges: campaigns, creator_badges: creatorBadges },
    rows: Object.values(FarmRowKind).map((kind) => ({
      kind,
      enabled: true,
      pinned_only: false,
      ...(kind === FarmRowKind.UNLINKED && { priority_only: true }),
    })),
    sort: FarmSort.ENDING_SOONEST,
    campaign_order: [],
    pinned_campaign_ids: [],
    priority_categories: priorityCategories,
    skip_unfinishable: true,
    rescue_ending: true,
  },
  drops: {
    auto_claim: autoClaim,
    bonus_chests: BonusChests.ALWAYS,
    streamers_first: false,
    followed_first: false,
  },
  badges: { evolutions: true },
  channel_points: {
    enabled: points,
    streamers,
    rule_order: [
      PointsRule.STREAK,
      PointsRule.GOAL,
      PointsRule.SUBSCRIBED,
      PointsRule.BALANCE,
      PointsRule.LIST_ORDER,
      PointsRule.MILESTONE_REACHED,
    ],
    streak_priority: true,
    goal_priority: true,
    subscriber_priority: true,
    balance_priority: false,
    balance_order: BalanceOrder.FEWEST_FIRST,
    prediction_history: false,
    prediction_details: false,
    follow_sync: {
      enabled: false,
      interval: FollowSyncInterval.HOURS6,
      options: defaultFollowOptions(),
      revision: 0,
    },
    follows: { enabled: false, claim_bonus: true, follow_raids: false, claim_moments: true },
    support_redeem: false,
  },
  exclusions: { ignored: [], categories: [], words: [], channels: [] },
  steam_links: [],
  sync_account: true,
});

// ! Minutes of day `now` falls in, for a quiet window that already covers the current instant.
const minutesOfDay = (at: number): number => {
  const date = new Date(at);

  return date.getHours() * 60 + date.getMinutes();
};

export const defaultGlobalSettings = (now = Date.now()): GlobalSettingsType => ({
  language: readDemoLocale() ?? Language.AUTO,
  default_proxy: "",
  account_proxy: "",
  notifications: {
    discord: { enabled: false, webhook_url: "", identity: true },
    telegram: { enabled: false, bot_token: "", chat_id: "" },
    ntfy: { enabled: false, server: "", topic: "", token: "", allow_local: false },
    webhook: { enabled: false, url: "", authorization: "", allow_local: false },
    // ! Neither makes sense in a demo: no real OS notifications, no real version to check for.
    system: false,
    system_update: false,
    browser: false,
    site: {
      badge_obtained: true,
      campaign_finished: true,
      action_needed: true,
      points_gain: true,
      prediction_started: true,
      prediction_ended: true,
      prediction_won: true,
      prediction_lost: true,
    },
    events: {
      drop_claimed: true,
      drop_ready: true,
      drop_progress: false,
      campaign_set_aside: true,
      creator_badge_obtained: true,
      creator_badge_lost: false,
      drop_unlinked: true,
      campaign_unlinked: true,
      owned_unfinishable: true,
      bonus_claimed: false,
      prediction_placed: false,
      prediction_result: false,
      betting_stopped: true,
      stream_online: false,
      stream_offline: false,
      raid: false,
      moment: false,
      chat_mention: false,
      session_expired: true,
      errors: true,
      update_available: true,
    },
    language: Language.AUTO,
    format: { mode: NotificationMode.NORMAL, show_image: false, templates: {} },
    drop_ready: DropReadyNotice.EACH,
    drop_milestones: { step: MilestoneStep.EVERY25, custom: [50, 90, 100] },
    summary: {
      enabled: true,
      minutes: 21 * 60,
      time_zone: "UTC",
      format: SummaryFormat.PICTURE,
      style: SummaryStyle.APP,
    },
    muted_accounts: [],
  },
  close_action: CloseAction.ASK,
  start_minimized: false,
  keep_awake: { enabled: true, not_on_battery: true },
  interface_scale: 100,
  update_interval: UpdateInterval.HOURS6,
  auto_lock: AutoLock.NEVER,
  theme: Theme.DARK,
  time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  date_format: DateFormat.AUTO,
  clock_format: ClockFormat.AUTO,
  history_retention: HistoryRetention.DAYS90,
  spam_points: { show_disabled: true, show_out_of_stock: true, delay_ms: 50 },
  // ! A window that already started an hour ago and runs for four more: the demo's own quiet
  // window badge and the two accounts built around it (`brindlekite`, `fernquasar`) show right away.
  quiet_window: {
    enabled: true,
    start_minutes: (minutesOfDay(now) - 60 + 1440) % 1440,
    end_minutes: (minutesOfDay(now) + 240) % 1440,
    time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  },
  steam: { api_key: "", steam_id: "" },
  local_api: { enabled: true, port: 8090, reach: LocalApiReach.THIS_COMPUTER },
});

export const demoJournalEvent = (
  id: number,
  at: string,
  accountId: string,
  accountLogin: string,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: MinerEventType["context"] = {},
): MinerEventType => ({
  id,
  at,
  account_id: accountId,
  account_login: accountLogin,
  kind,
  category,
  title,
  context,
  silent: false,
});

export const emptyAccountExtras: Pick<
  AccountSnapshotType,
  | "left_out"
  | "other_campaigns"
  | "owned_badges"
  | "owned_badge_dates"
  | "drop_dates"
  | "refused_claims"
  | "spam_channels"
  | "daily_watches"
  | "duplicate_elsewhere"
> = {
  left_out: [],
  other_campaigns: [],
  owned_badges: [],
  owned_badge_dates: {},
  drop_dates: {},
  refused_claims: [],
  spam_channels: [],
  daily_watches: [],
  duplicate_elsewhere: false,
};

export const demoSpamReward = (
  id: string,
  title: string,
  cost: number,
  cooldownSeconds?: number,
): SpamRewardType => ({
  id,
  title,
  cost,
  background_color: "#9147FF",
  image_url: APP_ICON_URL,
  is_enabled: true,
  is_paused: false,
  is_in_stock: true,
  is_user_input_required: false,
  cooldown_seconds: cooldownSeconds,
});
