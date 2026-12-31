import type { FarmRowKind } from "../bindings/FarmRowKind";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSource } from "../bindings/AccountSource";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AccountStatus } from "../bindings/AccountStatus";
import type { AccountStatsType } from "../bindings/AccountStatsType";
import type { ChosenAvatarType } from "../bindings/ChosenAvatarType";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { BadgeCatalogViewType } from "../bindings/BadgeCatalogViewType";
import type { BadgesResponseType } from "../bindings/BadgesResponseType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CatalogViewType } from "../bindings/CatalogViewType";
import type { ChannelRefType } from "../bindings/ChannelRefType";
import type { ChannelType } from "../bindings/ChannelType";
import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import type { AccountViewType } from "../bindings/AccountViewType";
import type { ImportTokensFlowViewType } from "../bindings/ImportTokensFlowViewType";
import type { LoginFlowViewType } from "../bindings/LoginFlowViewType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { PointsPause } from "../bindings/PointsPause";
import type { PointsReason } from "../bindings/PointsReason";
import type { QuestType } from "../bindings/QuestType";
import { ProxyScheme } from "../bindings/ProxyScheme";
import { MINUTE_MS } from "../time/time.constants";
import type { SpamRewardType } from "../bindings/SpamRewardType";
import type { StreakSave } from "../bindings/StreakSave";
import type { WatchStreakType } from "../bindings/WatchStreakType";
import type { LocalApiTokenViewType } from "../bindings/LocalApiTokenViewType";
import type { WebhookViewType } from "../bindings/WebhookViewType";
import type { ListenersType } from "../api/client";
import { demoFixture } from "./demo-catalogue";
import { defaultGlobalSettings } from "./demo-fixtures";
import { liveBadges, liveCampaigns, liveQuests } from "./demo-live";
import { demoSteamLinks, type DemoSteamLinkType } from "./demo-steam";
import { requestedScenario } from "./demo-scenario";
import { DEMO_CATALOGUE_CADENCE_SECONDS } from "./catalogue-pace.constants";
import { DEMO_MINER_NAME, DEMO_SYNC_MINUTES } from "./demo.constants";
import { farmsCampaigns } from "../accounts/farm-switches";

export const DAY_MS = 86_400_000;
export const HOUR_MS = 3_600_000;
// ! Ample for the seeded history (~90 days across the richest accounts) plus a long live session.
export const JOURNAL_CAP = 4_000;

export type DropProgressState = {
  minutes: number;
  claimed: boolean;
  // ! Set once Twitch grants the drop (`tick`): it stops progressing, and waits to be claimed.
  instanceId?: string;
  periodsDone?: number;
  // ! When the drop was claimed: the inventory's claim date, like Twitch's own.
  claimedAt?: number;
};

export type PointsSlotType = { channel: ChannelType; reason: PointsReason };

// ! A streamer shown with "last known" numbers, not currently among the watched slots.
export type StaticStreamerType = {
  channel: ChannelType;
  balance: number;
  streak?: WatchStreakType;
  subscribed?: boolean;
  streakAtRisk?: boolean;
  streakSave?: StreakSave;
  paused?: PointsPause;
};

export type DemoAccountType = {
  id: string;
  login: string;
  display_name: string;
  nickname?: string;
  chosen_avatar?: ChosenAvatarType;
  rowsSetAside?: FarmRowKind[];
  avatar_url?: string;
  source: AccountSource;
  settings: AccountSettingsType;
  status: AccountStatus;
  problem?: AccountSnapshotType["problem"];
  failing_read?: AccountSnapshotType["failing_read"];
  stats: AccountStatsType;
  spam_channels: AccountSnapshotType["spam_channels"];
  owned_badges: AccountSnapshotType["owned_badges"];
  daily_watches: AccountSnapshotType["daily_watches"];
  drops_held?: number;
  // ! Channel points redeemed on DropsAlerts since the demo opened.
  supportSpent?: number;
  duplicate_elsewhere?: boolean;
  mining: boolean;
  progress: Map<string, DropProgressState>;
  watchSince: string;
  inventoryReadAt: number;
  // ! `SlotsMode.SINGLE_CHANNEL` with a streak bonus pending on the channel it watches for points:
  // like the core's single-channel hysteresis, that side keeps the one slot until then.
  streakBonusUntil?: number;
  pointsSlots: PointsSlotType[];
  staticStreamers: StaticStreamerType[];
  spamRewardsByLogin: Map<string, SpamRewardType[]>;
  // ! First campaign's first drops get a claimable one, an in-progress one and a claimed one.
  richInventory: boolean;
  // ! First campaign reads as not linked to this account yet: its claimable drop waits on that.
  waitingForLink: boolean;
  // ! A rich, multi-day Journal and Stats history is seeded for this account only.
  journalRich: boolean;
};

export const now = (): number => Date.now();
export const iso = (ms: number): string => new Date(ms).toISOString();

// ! Minutes left of the pending streak bonus that holds the single slot, once it has not ended.
export const streakBonusMinutes = (account: DemoAccountType): number | undefined =>
  account.streakBonusUntil !== undefined && account.streakBonusUntil > now()
    ? Math.ceil((account.streakBonusUntil - now()) / MINUTE_MS)
    : undefined;

// ! Only a mining account with a campaign switch on, and whose single slot no streak bonus holds.
export const minesDrop = (account: DemoAccountType): boolean =>
  account.mining && farmsCampaigns(account.settings) && streakBonusMinutes(account) === undefined;

export const CORE_LIMITS: CoreLimitsType = {
  nickname_max_length: 30,
  token_import_max: 25,
  token_line_max_chars: 4_000,
  accounts_file_kind: "twitch-miner/account-settings",
  accounts_file_version: 3,
  accounts_file_max_bytes: 8 * 1024 * 1024,
  accounts_file_password_min_chars: 12,
  channels_lookup_max: 25,
  search_min_chars: 2,
  passphrase_min_chars: 8,
  spam_burst_max: 10,
  spam_delay_min_ms: 250,
  spam_delay_max_ms: 5_000,
  spam_redeem_text_max_chars: 280,
  requests_bucket_minutes: 5,
  max_watched_channels: 2,
  channel_break_minutes: 30,
  report_lines_max: 4000,
  bet_percentage_min: 1,
  bet_percentage_max: 100,
  bet_points_min: 10,
  bet_points_max: 250_000,
  bet_delay_seconds_min: 0,
  bet_delay_seconds_max: 60,
  bet_timing_percent_min: 50,
  bet_timing_percent_max: 95,
  bet_gap_percent_min: 0,
  bet_gap_percent_max: 50,
  bet_min_bettors_min: 0,
  bet_min_bettors_max: 100_000,
  bet_min_odds_min_hundredths: 101,
  bet_min_odds_max: 1_000,
  bet_loss_limit_min: 10,
  bet_loss_limit_default: 100_000,
  bet_min_odds_default_hundredths: 150,
  bet_elapsed_seconds_max: 3_600,
  bet_title_max_length: 100,
  bet_rules_max: 20,
  bet_rule_stake_min_tenths: 1,
  bet_rule_stake_max: 100,
  bet_rule_chance_min: 1,
  bet_rule_chance_max: 99,
  bet_stake_min: 10,
  virtual_strategies_max: 5,
  strategy_name_max_length: 40,
  virtual_balance_min: 100,
  virtual_balance_max: 100_000_000,
  virtual_balance_default: 100_000,
  milestones_max: 10,
  milestone_points_max: 100_000_000,
  milestone_streak_max: 1_000,
  proxy_schemes: [
    ProxyScheme.HTTP,
    ProxyScheme.HTTPS,
    ProxyScheme.SOCKS4,
    ProxyScheme.SOCKS4A,
    ProxyScheme.SOCKS5,
    ProxyScheme.SOCKS5H,
  ],
  interface_scales: [80, 90, 100, 110, 125, 150],
  interface_scale_default: 100,
  notify_template_max_chars: 300,
  ntfy_topic_max_chars: 64,
  drop_milestones_max: 20,
  drop_ready_reminder_hours: 24,
  notify_preview_samples_max: 8,
  snapshot_push_ms: 700,
};

type DemoStateType = {
  // ! The `?scenario=` the demo opened with (`demo-scenarios.ts`), else `null`.
  scenario: string | null;
  listeners: ListenersType | null;
  tickHandle: ReturnType<typeof setInterval> | null;
  liveHandle: ReturnType<typeof setInterval> | null;
  eventSeq: number;
  catalogCampaigns: CampaignType[];
  liveChannelsByCampaignId: Map<string, ChannelRefType[]>;
  badgesList: BadgesResponseType["badges"];
  questsList: QuestType[];
  steamLinks: DemoSteamLinkType[];
  liveAccountsSeeded: boolean;
  catalogMeta: CatalogViewType;
  badgesMeta: BadgeCatalogViewType;
  starPrompt: boolean;
  vaultUnlocked: boolean;
  journal: MinerEventType[];
  login: LoginFlowViewType | null;
  loginTimer: ReturnType<typeof setTimeout> | undefined;
  pendingImport: ImportTokensFlowViewType | null;
  site_account: AccountViewType<ErrorApiMessage>;
  globalSettings: GlobalSettingsType;
  accounts: DemoAccountType[];
  specialEventTicks: number;
  olgaLive: boolean;
  outageTimer: ReturnType<typeof setTimeout> | undefined;
  demoTokens: LocalApiTokenViewType[];
  demoWebhooks: WebhookViewType[];
};

const fixture = demoFixture(now());
const fixtureCampaigns = liveCampaigns(fixture, now());

export const demo: DemoStateType = {
  scenario: requestedScenario(),
  listeners: null,
  tickHandle: null,
  liveHandle: null,
  eventSeq: 1,
  catalogCampaigns: fixtureCampaigns.campaigns,
  liveChannelsByCampaignId: fixtureCampaigns.liveChannelsByCampaignId,
  badgesList: liveBadges(fixture),
  questsList: liveQuests(fixture),
  steamLinks: demoSteamLinks(fixtureCampaigns.campaigns, iso(now() - HOUR_MS)),
  // ! Each account's priority categories and mining order are seeded once, the first time the live
  // catalogue reads (`loadLiveData`): past that, a visitor's own edits in the Catalogue dialog stay
  // put, never overwritten by the next periodic refresh.
  liveAccountsSeeded: false,
  catalogMeta: {
    read_at: iso(now()),
    updated_at: iso(now()),
    fetched_at: iso(now()),
    interval_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
    cadence_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
  },
  badgesMeta: {
    read_at: iso(now()),
    updated_at: iso(now()),
    fetched_at: iso(now()),
    interval_seconds: 300,
    next_manual_refresh_at: iso(now()),
  },
  // ! A first-time prompt or notice would cover a visitor who only means to look around.
  starPrompt: false,
  vaultUnlocked: true,
  journal: [],
  login: null,
  loginTimer: undefined,
  pendingImport: null,
  site_account: {
    connection: { type: "CONNECTED" },
    sync_minutes: DEMO_SYNC_MINUTES,
    profile: { display_name: "Demo Viewer" },
    miner_name: DEMO_MINER_NAME,
  },
  globalSettings: defaultGlobalSettings(now()),
  accounts: [],
  specialEventTicks: 0,
  olgaLive: false,
  outageTimer: undefined,
  // ! The local API's tokens and webhooks, in memory like the rest of the demo:
  // the secrets are made up, no server ever reads them and no delivery leaves.
  demoTokens: [],
  demoWebhooks: [],
};
