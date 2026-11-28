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
import { ChatPresence } from "../bindings/ChatPresence";
import { ClockFormat } from "../bindings/ClockFormat";
import { CloseAction } from "../bindings/CloseAction";
import { DateFormat } from "../bindings/DateFormat";
import { DropsOrder } from "../bindings/DropsOrder";
import { DropsScope } from "../bindings/DropsScope";
import { BetTiming } from "../bindings/BetTiming";
import type { GameType } from "../bindings/GameType";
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

// ! Fictional handles only, the repo is public: never a real login (akvy, sunkwi, …).
export const DEMO_LOGIN_POOL = [
  "glimmershade",
  "duskrunner",
  "pixelwisp",
  "emberquill",
  "frostvale",
  "novacinder",
] as const;

const DEFAULT_AVATAR = (seed: string): string =>
  `https://static-cdn.jtvnw.net/user-default-pictures-uv/${seed.length % 4}f4c-profile_image-70x70.png`;

export const demoAvatar = (login: string): string => DEFAULT_AVATAR(login);

export const demoChannel = (id: string, login: string): ChannelRefType => ({
  id,
  login,
  display_name: login[0].toUpperCase() + login.slice(1),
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
  },
};

export const defaultAccountSettings = (proxy = ""): AccountSettingsType => ({
  enabled: true,
  mode: Mode.AUTO,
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
    priority_games: [],
    linked_first: true,
    order: DropsOrder.ENDING_SOONEST,
    exclude_games: [],
    exclude_names: [],
    exclude_campaign_ids: [],
    exclude_drop_ids: [],
    selection_only: false,
    selected_campaign_ids: [],
    auto_claim: true,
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
    streamers: [],
    streak_priority: true,
    subscriber_priority: true,
    streamer_defaults: streamerDefaults,
  },
});

export const defaultGlobalSettings = (): GlobalSettingsType => ({
  language: "en",
  default_proxy: "",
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
  quiet_window: { enabled: false, start_minutes: 0, end_minutes: 0, time_zone: "UTC" },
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
