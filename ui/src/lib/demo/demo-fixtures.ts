// Fictional sample data for the public demo (`npm run build:demo`): no real login, token or id.
// Shapes follow the generated bindings; `demo-backend.ts` ticks the numbers at runtime.
import { APP_ICON_URL } from "../partners.constants";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { BadgeSource } from "../bindings/BadgeSource";
import { AutoLock } from "../bindings/AutoLock";
import { BenefitKind } from "../bindings/BenefitKind";
import type { BenefitType } from "../bindings/BenefitType";
import type { CampaignType } from "../bindings/CampaignType";
import { CampaignKind } from "../bindings/CampaignKind";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { ChannelRefType } from "../bindings/ChannelRefType";
import type { ChannelType } from "../bindings/ChannelType";
import { ChatPresence } from "../bindings/ChatPresence";
import { ClockFormat } from "../bindings/ClockFormat";
import { CloseAction } from "../bindings/CloseAction";
import { DateFormat } from "../bindings/DateFormat";
import { DropsOrder } from "../bindings/DropsOrder";
import { DropsScope } from "../bindings/DropsScope";
import { BetTiming } from "../bindings/BetTiming";
import type { GameType } from "../bindings/GameType";
import type { GameEntryType } from "../bindings/GameEntryType";
import type { GlobalBadgeType } from "../bindings/GlobalBadgeType";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import { HistoryRetention } from "../bindings/HistoryRetention";
import { MiningLaneKind } from "../bindings/MiningLaneKind";
import { Mode } from "../bindings/Mode";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { EventCategory } from "../bindings/EventCategory";
import type { EventKind } from "../bindings/EventKind";
import { Strategy } from "../bindings/Strategy";
import type { TimedDropType } from "../bindings/TimedDropType";
import { Theme } from "../bindings/Theme";
import { UpdateInterval } from "../bindings/UpdateInterval";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { SpamRewardType } from "../bindings/SpamRewardType";

// ! Fictional handles only, the repo is public: never a real login (akvy, sunkwi, …).
export const DEMO_LOGIN_POOL = [
  "glimmershade",
  "duskrunner",
  "pixelwisp",
  "emberquill",
  "frostvale",
  "novacinder",
  "cinderwing",
  "mossveil",
] as const;

// ! No remote avatar for a fictional account: a fabricated id is never a real Twitch picture
// (CSP/ORB would refuse it anyway). `AvatarImage` falls back to the name's initial.
export const demoAvatar = (): undefined => undefined;

export const demoChannel = (id: string, login: string): ChannelRefType => ({
  id,
  login,
  display_name: login[0].toUpperCase() + login.slice(1),
});

export type RealChannelType = { id: string; login: string; displayName: string; avatarUrl: string };

// ! Real Twitch channels, chosen because Twitch Miner's own README and demo recordings already
// show them (`docs/media/en/*.avif`, `tools/miner-videos`): their avatars (fetched once from
// Twitch's public CDN, `static-cdn.jtvnw.net`, already in drops-web's CSP `img-src`) load for
// real. Everything beside them (points, viewers, progress) stays fake.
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

/** A real channel (`DEMO_REAL_CHANNELS`) as the slots and streamer list draw it. */
export const realChannelType = (
  real: RealChannelType,
  overrides: Partial<Pick<ChannelType, "live" | "viewers" | "game" | "drops_enabled">> = {},
): ChannelType => ({
  id: real.id,
  login: real.login,
  display_name: real.displayName,
  avatar_url: real.avatarUrl,
  live: overrides.live ?? true,
  drops_enabled: overrides.drops_enabled ?? false,
  viewers: overrides.viewers,
  game: overrides.game,
});

export const realChannelRef = (real: RealChannelType): ChannelRefType => ({
  id: real.id,
  login: real.login,
  display_name: real.displayName,
});

const streamerDefaults: StreamerSettingsType = {
  login: "",
  enabled: true,
  claim_bonus: true,
  follow_raids: false,
  claim_moments: true,
  watch_streak: true,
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
  },
};

export const defaultAccountSettings = ({
  proxy = "",
  mode = Mode.AUTO,
  autoClaim = true,
  priorityGames = [],
  streamers = [],
}: {
  proxy?: string;
  mode?: Mode;
  autoClaim?: boolean;
  priorityGames?: GameEntryType[];
  streamers?: StreamerSettingsType[];
} = {}): AccountSettingsType => ({
  enabled: true,
  mode,
  slots: 2,
  proxy,
  drops: {
    scope: DropsScope.ALL,
    mining_order: [
      { kind: MiningLaneKind.PRIORITY_GAMES, enabled: true },
      { kind: MiningLaneKind.BADGES, enabled: true },
      { kind: MiningLaneKind.OTHER_CAMPAIGNS, enabled: true },
    ],
    campaign_order: [],
    priority_games: priorityGames,
    linked_first: true,
    order: DropsOrder.ENDING_SOONEST,
    exclude_games: [],
    exclude_names: [],
    exclude_campaign_ids: [],
    exclude_drop_ids: [],
    selection_only: false,
    selected_campaign_ids: [],
    auto_claim: autoClaim,
    skip_unfinishable: true,
    mine_points: true,
    points_followed_only: false,
    streamers_first: false,
    reward_priority: [BenefitKind.BADGE, BenefitKind.IN_GAME_ITEM, BenefitKind.EMOTE],
  },
  badges: {
    scope: DropsScope.ALL,
    linked_first: true,
    order: DropsOrder.ENDING_SOONEST,
    exclude_games: [],
    exclude_names: [],
    selection_only: false,
    evolutions: true,
  },
  points: {
    streamers,
    streak_priority: true,
    subscriber_priority: true,
    skip_drops_streams: true,
    prediction_history: false,
    streamer_defaults: streamerDefaults,
  },
});

/** Minutes of day `now` falls in, for a quiet window that already covers the current instant. */
const minutesOfDay = (at: number): number => {
  const date = new Date(at);

  return date.getHours() * 60 + date.getMinutes();
};

export const defaultGlobalSettings = (now = Date.now()): GlobalSettingsType => ({
  language: "en",
  default_proxy: "",
  dropsalerts_proxy: "",
  notifications: {
    discord: { enabled: false, webhook_url: "" },
    telegram: { enabled: false, bot_token: "", chat_id: "" },
    webhook: { enabled: false, url: "", authorization: "" },
    // ! Neither makes sense in a demo: no real OS notifications, no real version to check for.
    system: false,
    system_update: false,
    events: {
      drop_claimed: true,
      drop_progress: false,
      campaign_set_aside: true,
      bonus_claimed: false,
      prediction_placed: false,
      prediction_result: false,
      stream_online: false,
      stream_offline: false,
      raid: false,
      moment: false,
      chat_mention: false,
      session_expired: true,
      errors: true,
      update_available: true,
    },
    language: "en",
  },
  close_action: CloseAction.ASK,
  start_minimized: false,
  update_interval: UpdateInterval.HOURS6,
  auto_lock: AutoLock.NEVER,
  theme: Theme.DARK,
  time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  date_format: DateFormat.AUTO,
  clock_format: ClockFormat.AUTO,
  history_retention: HistoryRetention.DAYS90,
  spam_points: { show_disabled: false, show_out_of_stock: false, delay_ms: 650 },
  // ! A window that already started an hour ago and runs for four more: the demo's own quiet
  // window badge and the two accounts built around it (`emberquill`, `frostvale`) show right away.
  quiet_window: {
    enabled: true,
    start_minutes: (minutesOfDay(now) - 60 + 1440) % 1440,
    end_minutes: (minutesOfDay(now) + 240) % 1440,
    time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  },
});

const demoBenefit = (id: string, name: string, imageUrl?: string): BenefitType => ({
  id,
  name,
  kind: BenefitKind.IN_GAME_ITEM,
  image_url: imageUrl,
  badges: [],
});

const demoDrop = (
  id: string,
  name: string,
  requiredMinutes: number,
  startsAt: string,
  endsAt: string,
  imageUrl?: string,
): TimedDropType => ({
  id,
  name,
  starts_at: startsAt,
  ends_at: endsAt,
  required_minutes: requiredMinutes,
  required_subs: 0,
  current_subs: 0,
  current_minutes: 0,
  claimed: false,
  preconditions_met: true,
  precondition_drop_ids: [],
  benefits: [demoBenefit(`${id}-benefit`, name, imageUrl)],
  badge_owned: false,
  after_all: false,
  periods_done: 0,
});

// ! Only used while the live read of `/api/twitch/drops` has not resolved yet (or failed): fictional
// games and channels so the demo is never empty, never a real streamer or campaign.
export const fallbackCampaigns = (now: number): CampaignType[] => {
  const starts = new Date(now - 3 * 86_400_000).toISOString();
  const ends = new Date(now + 4 * 86_400_000).toISOString();
  const auroraGame: GameType = { id: "demo-game-1", name: "Aurora Drift", slug: "aurora-drift" };
  const emberGame: GameType = { id: "demo-game-2", name: "Ember & Iron", slug: "ember-and-iron" };

  return [
    {
      id: "demo-campaign-aurora",
      name: "Aurora Drift Launch Drops",
      kind: CampaignKind.DROPS,
      game: auroraGame,
      categories: [auroraGame],
      sitewide: false,
      status: CampaignStatus.ACTIVE,
      image_url: APP_ICON_URL,
      starts_at: starts,
      ends_at: ends,
      allowed_channels: [
        demoChannel("demo-channel-1", "aurorastudio"),
        demoChannel("demo-channel-2", "driftqueen"),
      ],
      live_channels: [],
      drops: [
        demoDrop("demo-drop-1", "Starter Glider Skin", 20, starts, ends),
        demoDrop("demo-drop-2", "Nebula Badge", 60, starts, ends),
        demoDrop("demo-drop-3", "Comet Trail Emote", 120, starts, ends),
      ],
      in_inventory: false,
    },
    {
      id: "demo-campaign-ember",
      name: "Ember & Iron Siege Pass",
      kind: CampaignKind.DROPS,
      game: emberGame,
      categories: [emberGame],
      sitewide: false,
      status: CampaignStatus.ACTIVE,
      image_url: APP_ICON_URL,
      starts_at: starts,
      ends_at: ends,
      allowed_channels: [demoChannel("demo-channel-3", "ironforgelive")],
      live_channels: [],
      drops: [
        demoDrop("demo-drop-4", "Forge Hammer Charm", 30, starts, ends),
        demoDrop("demo-drop-5", "Siege Banner", 90, starts, ends),
      ],
      in_inventory: false,
    },
  ];
};

export const fallbackBadges = (now: number): GlobalBadgeType[] => {
  const seen = new Date(now - 10 * 86_400_000).toISOString();

  return [
    {
      set_id: "demo-badge-aurora",
      version_id: "1",
      title: "Aurora Drift Fan",
      description: "Awarded for watching Aurora Drift during its launch week.",
      image_url: APP_ICON_URL,
      first_seen_at: seen,
      requirement: {
        source: BadgeSource.DROPS,
        watch_time_only: true,
        required_minutes: 180,
        required_subs: 0,
        game_name: "Aurora Drift",
        channels: [],
        channel_count: 0,
        live_channels: [],
        campaign_id: "demo-campaign-aurora",
        campaign_name: "Aurora Drift Launch Drops",
        categories: [],
      },
    },
    {
      set_id: "demo-badge-ember",
      version_id: "1",
      title: "Siege Veteran",
      description: "Awarded for watching Ember & Iron's siege event.",
      image_url: APP_ICON_URL,
      first_seen_at: seen,
      requirement: {
        source: BadgeSource.DROPS,
        watch_time_only: true,
        required_minutes: 240,
        required_subs: 0,
        game_name: "Ember & Iron",
        channels: [],
        channel_count: 0,
        live_channels: [],
        campaign_id: "demo-campaign-ember",
        campaign_name: "Ember & Iron Siege Pass",
        categories: [],
      },
    },
  ];
};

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
});

export const emptyAccountExtras: Pick<
  AccountSnapshotType,
  | "left_out"
  | "other_campaigns"
  | "quests"
  | "owned_badges"
  | "owned_badge_dates"
  | "drop_dates"
  | "refused_claims"
  | "spam_channels"
> = {
  left_out: [],
  other_campaigns: [],
  quests: [],
  owned_badges: [],
  owned_badge_dates: {},
  drop_dates: {},
  refused_claims: [],
  spam_channels: [],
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
