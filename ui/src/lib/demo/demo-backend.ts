// The demo's fake server: holds an in-memory snapshot, answers every call the UI makes through
// `api/client.ts`, and ticks minutes/points on its own so the interface feels alive. Dynamically
// imported only when `DEMO_MODE` is true (`demo.constants.ts`): never bundled in the real app.
import type { AccountSettingsPatchType } from "../bindings/AccountSettingsPatchType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { AccountSource } from "../bindings/AccountSource";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountStatsType } from "../bindings/AccountStatsType";
import type { AuthStatusType } from "../bindings/AuthStatusType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { BadgeCatalogViewType } from "../bindings/BadgeCatalogViewType";
import type { BadgesResponseType } from "../bindings/BadgesResponseType";
import type { CampaignProgressType } from "../bindings/CampaignProgressType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CatalogResponseType } from "../bindings/CatalogResponseType";
import type { CatalogViewType } from "../bindings/CatalogViewType";
import type { ChannelQueryType } from "../bindings/ChannelQueryType";
import type { ChannelRefType } from "../bindings/ChannelRefType";
import type { ChannelsLookupResponseType } from "../bindings/ChannelsLookupResponseType";
import type { ChannelType } from "../bindings/ChannelType";
import { ChatPresence } from "../bindings/ChatPresence";
import { BetTiming } from "../bindings/BetTiming";
import { BetResult } from "../bindings/BetResult";
import { ClientPersonaType } from "../bindings/ClientPersonaType";
import type { CommandType } from "../bindings/CommandType";
import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import type { DropProgressViewType } from "../bindings/DropProgressViewType";
import type { DropsByCategoryType } from "../bindings/DropsByCategoryType";
import type { DropStateType } from "../bindings/DropStateType";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import type { HistoryExportResponseType } from "../bindings/HistoryExportResponseType";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { HistoryResponseType } from "../bindings/HistoryResponseType";
import type { HistoryCurveQueryType } from "../bindings/HistoryCurveQueryType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { HistoryCurveResponseType } from "../bindings/HistoryCurveResponseType";
import type { ImportTokensFlowViewType } from "../bindings/ImportTokensFlowViewType";
import { ImportTokensFlowStatus } from "../bindings/ImportTokensFlowStatus";
import type { ImportTokensRequestType } from "../bindings/ImportTokensRequestType";
import { InstallKind } from "../bindings/InstallKind";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import { LogLevel } from "../bindings/LogLevel";
import type { LoginFlowViewType } from "../bindings/LoginFlowViewType";
import { LoginFlowStatus } from "../bindings/LoginFlowStatus";
import type { MinerEventType } from "../bindings/MinerEventType";
import { MinerKind } from "../bindings/MinerKind";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import { NotificationTarget } from "../bindings/NotificationTarget";
import type { PointsByDayType } from "../bindings/PointsByDayType";
import { ExportFormat } from "../bindings/ExportFormat";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { PredictionExportResponseType } from "../bindings/PredictionExportResponseType";
import { Mode } from "../bindings/Mode";
import { PointsPause } from "../bindings/PointsPause";
import { PointsReason } from "../bindings/PointsReason";
import { Strategy } from "../bindings/Strategy";
import { ProxyScheme } from "../bindings/ProxyScheme";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import type { RequestEntryType } from "../bindings/RequestEntryType";
import { RequestKind } from "../bindings/RequestKind";
import { RequestOutcome } from "../bindings/RequestOutcome";
import { RequestSource } from "../bindings/RequestSource";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import type { SlotViewType } from "../bindings/SlotViewType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { SpamBalanceType } from "../bindings/SpamBalanceType";
import type { SpamChannelViewType } from "../bindings/SpamChannelViewType";
import type { SpamRewardType } from "../bindings/SpamRewardType";
import type { StreamerPointsType } from "../bindings/StreamerPointsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { StreamerViewType } from "../bindings/StreamerViewType";
import type { WatchStreakType } from "../bindings/WatchStreakType";
import { TauriCommand } from "../api/api.constants";
import type { ListenersType, RoutedCommandType } from "../api/client";
import { VaultMode } from "../bindings/VaultMode";
import { DEMO_LIVE_REFRESH_MS, DEMO_SPEED_MULTIPLIER, DEMO_TICK_MS } from "./demo.constants";
import {
  DEMO_LOGIN_POOL,
  DEMO_REAL_CHANNELS,
  defaultAccountSettings,
  defaultGlobalSettings,
  demoAvatar,
  demoChannel,
  demoJournalEvent,
  demoSpamReward,
  emptyAccountExtras,
  fallbackBadges,
  fallbackCampaigns,
  realChannelType,
  type RealChannelType,
} from "./demo-fixtures";
import { fetchLiveBadges, fetchLiveCampaigns } from "./demo-live";
import { readDemoUser } from "./demo-user";

const DAY_MS = 86_400_000;
const HOUR_MS = 3_600_000;
/** Ample for the seeded history (~90 days across the richest accounts) plus a long live session. */
const JOURNAL_CAP = 4_000;

type DropProgressState = {
  minutes: number;
  claimed: boolean;
  /** Set once Twitch grants the drop (`tick`): it stops progressing, and waits to be claimed. */
  instanceId?: string;
  periodsDone?: number;
};

type PointsSlotType = { channel: ChannelType; reason: PointsReason };

/** A streamer shown with "last known" numbers, not currently among the watched slots. */
type StaticStreamerType = {
  channel: ChannelType;
  balance: number;
  streak?: WatchStreakType;
  subscribed?: boolean;
  streakAtRisk?: boolean;
  paused?: PointsPause;
};

type DemoAccountType = {
  id: string;
  login: string;
  display_name: string;
  avatar_url?: string;
  source: AccountSource;
  settings: AccountSettingsType;
  status: AccountStatus;
  problem?: AccountSnapshotType["problem"];
  stats: AccountStatsType;
  spam_channels: AccountSnapshotType["spam_channels"];
  owned_badges: AccountSnapshotType["owned_badges"];
  drops_held?: number;
  mining: boolean;
  progress: Map<string, DropProgressState>;
  watchSince: string;
  /** Points-only accounts (`Mode.POINTS`) never pick up a Drop slot. */
  wantsDrop: boolean;
  pointsSlots: PointsSlotType[];
  staticStreamers: StaticStreamerType[];
  spamRewardsByLogin: Map<string, SpamRewardType[]>;
  /** First campaign's first drops get a claimable one, an in-progress one and a claimed one. */
  richInventory: boolean;
  /** First campaign reads as not linked to this account yet: its claimable drop waits on that. */
  waitingForLink: boolean;
  /** A rich, multi-day Journal and Stats history is seeded for this account only. */
  journalRich: boolean;
};

const now = (): number => Date.now();
const iso = (ms: number): string => new Date(ms).toISOString();

let listeners: ListenersType | null = null;
let tickHandle: ReturnType<typeof setInterval> | null = null;
let liveHandle: ReturnType<typeof setInterval> | null = null;
let eventSeq = 1;

let catalogCampaigns: CampaignType[] = fallbackCampaigns(now());
let liveChannelsByCampaignId = new Map<string, ChannelRefType[]>();
let badgesList: BadgesResponseType["badges"] = fallbackBadges(now());
// ! Each account's priority categories and mining order are seeded once, the first time the live
// catalogue reads (`loadLiveData`): past that, a visitor's own edits in the Catalogue dialog stay
// put, never overwritten by the next periodic refresh.
let liveAccountsSeeded = false;
let catalogMeta: CatalogViewType = {
  read_at: iso(now()),
  updated_at: iso(now()),
  fetched_at: iso(now()),
  interval_seconds: 120,
};
let badgesMeta: BadgeCatalogViewType = {
  read_at: iso(now()),
  updated_at: iso(now()),
  fetched_at: iso(now()),
  interval_seconds: 300,
  next_manual_refresh_at: iso(now()),
};

// ! A first-time prompt or notice would cover a visitor who only means to look around.
let starPrompt = false;
let vaultUnlocked = true;
let journal: MinerEventType[] = [];

let login: LoginFlowViewType | null = null;
let loginTimer: ReturnType<typeof setTimeout> | undefined = undefined;
let pendingImport: ImportTokensFlowViewType | null = null;

const usedLogins = new Set<string>();

const nextLogin = (): string => {
  const free = DEMO_LOGIN_POOL.find((login_) => !usedLogins.has(login_));
  const login_ = free ?? `${DEMO_LOGIN_POOL[0]}${usedLogins.size}`;

  usedLogins.add(login_);

  return login_;
};

// ! "Last known" numbers next to a real channel: never ticked unless the channel is one of an
// account's actively watched slots (`pointsSlots`), which tick from the account's own counter.
const REAL_BALANCE: Record<string, number> = {
  kaicenat: 12_540,
  laerezh: 6_730,
  encoore: 48_210,
  counfouzz: 3_120,
  redkhey: 2_250,
  stableronaldo: 21_004,
  olga: 0,
};

const realChannel = (login_: string): RealChannelType =>
  DEMO_REAL_CHANNELS.find((channel) => channel.login === login_) ?? DEMO_REAL_CHANNELS[0];

const staticStreamer = (
  login_: string,
  overrides: Partial<StaticStreamerType> = {},
): StaticStreamerType => ({
  channel: realChannelType(realChannel(login_), { live: login_ !== "olga", drops_enabled: false }),
  balance: REAL_BALANCE[login_] ?? 0,
  ...overrides,
});

const pointsSlot = (
  login_: string,
  reason: PointsReason = PointsReason.LIST_ORDER,
): PointsSlotType => ({
  channel: realChannelType(realChannel(login_), { live: true, drops_enabled: false }),
  reason,
});

const configuredStreamers = (watchingLogins: readonly string[]): StreamerSettingsType[] =>
  [
    ...watchingLogins,
    ...DEMO_REAL_CHANNELS.map((channel) => channel.login).filter(
      (login_) => !watchingLogins.includes(login_),
    ),
  ].map((login_) => ({
    login: login_,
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
  }));

type DemoAccountOptionsType = {
  status?: AccountStatus;
  problem?: AccountSnapshotType["problem"];
  dropsHeld?: number;
  pausedUntil?: string;
  mode?: Mode;
  autoClaim?: boolean;
  pointsLogins?: readonly string[];
  staticStreamers?: StaticStreamerType[];
  spamLogins?: readonly string[];
  richInventory?: boolean;
  waitingForLink?: boolean;
  journalRich?: boolean;
  predictionHistory?: boolean;
};

// ! One game can carry several campaigns (two Drops reward tiers, a points drop and a sitewide
// one…): a game already picked never shows twice in "Priority categories" (a `SortableList`
// keyed by game id, which a duplicate crashes).
const topPriorityGames = (
  campaigns: readonly CampaignType[],
): { id: string; name: string; box_art_url: string | undefined }[] => {
  const seen = new Set<string>();
  const games: { id: string; name: string; box_art_url: string | undefined }[] = [];

  for (const campaign of campaigns) {
    if (seen.has(campaign.game.id)) {
      continue;
    }

    seen.add(campaign.game.id);
    games.push({
      id: campaign.game.id,
      name: campaign.game.name,
      box_art_url: campaign.game.box_art_url,
    });

    if (games.length === 2) {
      break;
    }
  }

  return games;
};

const newAccount = (
  status: AccountStatus,
  options: DemoAccountOptionsType = {},
): DemoAccountType => {
  const login_ = nextLogin();
  const pointsLogins = options.pointsLogins ?? [];
  const priorityGames = topPriorityGames(catalogCampaigns);
  const defaults = defaultAccountSettings({
    mode: options.mode ?? Mode.AUTO,
    autoClaim: options.autoClaim ?? true,
    priorityGames,
    streamers: configuredStreamers(pointsLogins),
  });

  return {
    id: `demo-${login_}`,
    login: login_,
    display_name: login_[0].toUpperCase() + login_.slice(1),
    avatar_url: demoAvatar(),
    source: AccountSource.DEVICE_CODE,
    settings: {
      ...defaults,
      enabled: status !== AccountStatus.PAUSED,
      paused_until: options.pausedUntil,
      drops: {
        ...defaultAccountSettings({ priorityGames }).drops,
        campaign_order: catalogCampaigns.map((campaign) => campaign.id),
      },
      points: { ...defaults.points, prediction_history: options.predictionHistory ?? false },
    },
    status,
    problem: options.problem,
    stats: {
      drops_claimed: 0,
      points_earned: 0,
      minutes_watched: 0,
      bonuses_claimed: 0,
      predictions_won: 0,
      predictions_lost: 0,
    },
    spam_channels: (options.spamLogins ?? []).map((spamLogin) => ({
      login: spamLogin,
      in_points: pointsLogins.includes(spamLogin),
      balance: REAL_BALANCE[spamLogin] ?? 1_000,
    })),
    owned_badges: [],
    drops_held: options.dropsHeld,
    mining: status === AccountStatus.MINING,
    progress: new Map(),
    watchSince: iso(now()),
    wantsDrop: (options.mode ?? Mode.AUTO) !== Mode.POINTS,
    pointsSlots: pointsLogins.map((pointsLogin) => pointsSlot(pointsLogin)),
    staticStreamers: options.staticStreamers ?? [],
    spamRewardsByLogin: new Map(
      (options.spamLogins ?? []).map((spamLogin) => [
        spamLogin,
        [
          demoSpamReward(`${spamLogin}-hydrate`, "Hydrate!", 50),
          demoSpamReward(`${spamLogin}-shoutout`, "Shoutout", 200),
          demoSpamReward(`${spamLogin}-message`, "Highlight my message", 500, 300),
        ],
      ]),
    ),
    richInventory: options.richInventory ?? false,
    waitingForLink: options.waitingForLink ?? false,
    journalRich: options.journalRich ?? false,
  };
};

let globalSettings = defaultGlobalSettings(now());

// ! A window that already started an hour ago and runs four more (`demo-fixtures.ts`): it is
// active right now, and the two accounts built around it reflect that.
const quietWindowEndsAt = (): string => {
  const window = globalSettings.quiet_window;
  const start = new Date(now());

  start.setHours(0, window.end_minutes, 0, 0);

  const end = start.getTime();

  return iso(end > now() ? end : end + DAY_MS);
};

let accounts: DemoAccountType[] = [
  // Mining Drops and points: her own drop, and `olga` watched for points alongside it.
  newAccount(AccountStatus.MINING, {
    autoClaim: false,
    pointsLogins: ["olga"],
    staticStreamers: [
      staticStreamer("kaicenat", { subscribed: true, streak: { count: 14, missed_streams: 0 } }),
      staticStreamer("laerezh", { streak: { count: 5, missed_streams: 1 } }),
      staticStreamer("stableronaldo", { paused: PointsPause.DROPS_SESSION }),
    ],
    spamLogins: ["kaicenat", "encoore", "redkhey"],
    richInventory: true,
    journalRich: true,
    predictionHistory: true,
  }),
  // Points only (`Mode.POINTS`): Twitch's own two-channel limit, both watched for points.
  newAccount(AccountStatus.MINING, {
    mode: Mode.POINTS,
    pointsLogins: ["encoore", "counfouzz"],
    staticStreamers: [
      staticStreamer("stableronaldo", {
        streakAtRisk: true,
        streak: { count: 2, missed_streams: 1, expires_at: iso(now() + 2 * HOUR_MS) },
      }),
      staticStreamer("kaicenat", { subscribed: true }),
    ],
    spamLogins: ["encoore", "counfouzz"],
    predictionHistory: true,
  }),
  // Simply paused: the account's own switch, "until I resume".
  newAccount(AccountStatus.PAUSED),
  // On the daily schedule, the quiet window already running: paused until it ends.
  newAccount(AccountStatus.PAUSED, { pausedUntil: quietWindowEndsAt() }),
  // On the same schedule, still running: the window has not reached it yet.
  newAccount(AccountStatus.MINING, {
    pointsLogins: ["kaicenat"],
  }),
  // Sign-in required: the session Twitch ended needs a fresh code.
  newAccount(AccountStatus.LOGIN_REQUIRED, ErrorApiMessage.SESSION_EXPIRED as never),
  // A claimable drop waiting on this account's own publisher link, never granted by Twitch.
  newAccount(AccountStatus.MINING, {
    autoClaim: false,
    pointsLogins: ["redkhey"],
    staticStreamers: [staticStreamer("olga")],
    waitingForLink: true,
    journalRich: true,
    predictionHistory: true,
  }),
  // Twitch is holding some of her claims back (`drops_held`).
  newAccount(AccountStatus.MINING, {
    dropsHeld: 2,
    pointsLogins: ["laerezh"],
    journalRich: true,
  }),
];

// The sign-in required account above passed its problem through a cast (`newAccount`'s second
// positional use predates the options object): set it the normal way instead.
accounts[5].problem = ErrorApiMessage.SESSION_EXPIRED;
accounts[5].status = AccountStatus.LOGIN_REQUIRED;

// The signed-in visitor, if any (`demo-user.ts`): takes over the first (mining) account's name
// and avatar only, same-origin, in the browser; fictional accounts otherwise.
void readDemoUser().then((user) => {
  if (user) {
    accounts[0].display_name = user.displayName;
    accounts[0].avatar_url = user.avatarUrl;
    push();
  }
});

const CORE_LIMITS: CoreLimitsType = {
  token_import_max: 25,
  token_line_max_chars: 4_000,
  channels_lookup_max: 25,
  search_min_chars: 2,
  passphrase_min_chars: 8,
  spam_burst_max: 10,
  spam_delay_min_ms: 250,
  spam_delay_max_ms: 5_000,
  spam_redeem_text_max_chars: 280,
  requests_bucket_minutes: 5,
  max_watched_channels: 2,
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
  proxy_schemes: [
    ProxyScheme.HTTP,
    ProxyScheme.HTTPS,
    ProxyScheme.SOCKS4,
    ProxyScheme.SOCKS4A,
    ProxyScheme.SOCKS5,
    ProxyScheme.SOCKS5H,
  ],
};

const progressFor = (account: DemoAccountType, dropId: string): DropProgressState => {
  let state = account.progress.get(dropId);

  if (!state) {
    state = { minutes: 0, claimed: false };
    account.progress.set(dropId, state);
  }

  return state;
};

const addJournalEvent = (
  accountId: string,
  accountLogin: string,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: MinerEventType["context"] = {},
): MinerEventType => {
  const event = demoJournalEvent(
    eventSeq,
    iso(now()),
    accountId,
    accountLogin,
    kind,
    category,
    title,
    context,
  );

  eventSeq += 1;
  journal = [event, ...journal].slice(0, JOURNAL_CAP);

  return event;
};

const buildAccountProgress = (account: DemoAccountType): CampaignProgressType[] =>
  catalogCampaigns.map((campaign, campaignIndex) => {
    const isFirst = campaignIndex === 0;
    const linked = account.waitingForLink && isFirst ? false : undefined;
    const inInventory = account.richInventory && isFirst;

    return {
      id: campaign.id,
      linked,
      in_inventory: inInventory,
      drops: campaign.drops.map((drop, dropIndex): DropStateType => {
        const state = progressFor(account, drop.id);

        // ! Seeded once (`instanceId`/`claimed` stay put once set): a claimable drop (the publisher
        // link one included), an in-progress one, and an already-claimed one, every reload.
        if (isFirst && (account.richInventory || account.waitingForLink)) {
          if (dropIndex === 0 && !state.claimed && !state.instanceId) {
            state.instanceId = `demo-instance-${account.id}-${drop.id}`;
            state.minutes = drop.required_minutes;
          } else if (account.richInventory && dropIndex === 1 && state.minutes === 0) {
            state.minutes = Math.max(1, Math.floor(drop.required_minutes / 2));
          } else if (account.richInventory && dropIndex === 2 && !state.claimed) {
            state.claimed = true;
            state.periodsDone = drop.repeat ? drop.repeat.times : 1;
            account.stats.drops_claimed += 1;
          }
        }

        return {
          id: drop.id,
          current_minutes: state.minutes,
          instance_id: state.instanceId,
          claimed: state.claimed,
          preconditions_met: true,
          badge_owned: false,
          current_subs: 0,
          periods_done: state.periodsDone ?? (state.claimed ? 1 : 0),
        };
      }),
    };
  });

// ! Skips a drop Twitch already granted (`instanceId` set): it stops progressing and waits to be
// claimed, exactly like a real account with auto-claim off.
const firstUnclaimedDrop = (
  account: DemoAccountType,
): { campaign: CampaignType; dropId: string } | null => {
  for (const campaign of catalogCampaigns) {
    for (const drop of campaign.drops) {
      const state = progressFor(account, drop.id);

      if (!state.claimed && !state.instanceId) {
        return { campaign, dropId: drop.id };
      }
    }
  }

  return null;
};

const campaignRemainingMinutes = (account: DemoAccountType, campaign: CampaignType): number =>
  campaign.drops.reduce((sum, drop) => {
    const state = progressFor(account, drop.id);

    return state.claimed ? sum : sum + Math.max(0, drop.required_minutes - state.minutes);
  }, 0);

// ! The account's own queue (`account.queue` on the snapshot, never left `[]`): every live
// campaign, the one this account is actually mining first (same pick as `dropSlot`, so the
// "Mining order" panel and the home page always agree), the rest queued behind it. A sitewide
// campaign with no live channel right now blocks on `NO_LIVE_CHANNEL`; any other queued one
// blocks on `ONE_CAMPAIGN_AT_A_TIME`, Twitch's own real limit (the account overview already
// states it): no fictional game ever stays on an account's queue once the live catalogue read.
const queueFor = (account: DemoAccountType): QueueItemType[] => {
  if (!account.mining || catalogCampaigns.length === 0) {
    return [];
  }

  const mining = firstUnclaimedDrop(account)?.campaign ?? null;
  const priorityIds = new Set(account.settings.drops.priority_games.map((game) => game.id));

  const ordered = mining
    ? [mining, ...catalogCampaigns.filter((campaign) => campaign.id !== mining.id)]
    : catalogCampaigns;

  return ordered.map((campaign): QueueItemType => {
    const noLiveChannel = campaign.sitewide && campaign.live_channels.length === 0;

    return {
      campaign_id: campaign.id,
      reason: priorityIds.has(campaign.game.id) ? QueueReason.PRIORITY : QueueReason.ORDERED,
      live_channels: campaign.live_channels.length,
      remaining_minutes: campaignRemainingMinutes(account, campaign),
      ends_at: campaign.ends_at,
      linked: null,
      blocked:
        campaign.id === mining?.id
          ? undefined
          : noLiveChannel
            ? QueueBlock.NO_LIVE_CHANNEL
            : QueueBlock.ONE_CAMPAIGN_AT_A_TIME,
    };
  });
};

const dropSlot = (account: DemoAccountType): SlotViewType | null => {
  if (!account.mining || !account.wantsDrop) {
    return null;
  }

  const active = firstUnclaimedDrop(account);

  if (!active) {
    return null;
  }

  const drop = active.campaign.drops.find((d) => d.id === active.dropId);

  if (!drop) {
    return null;
  }

  const ref =
    active.campaign.allowed_channels.at(0) ??
    liveChannelsByCampaignId.get(active.campaign.id)?.at(0) ??
    demoChannel(`demo-${account.id}-channel`, `${account.login}stream`);
  const channel: ChannelType = {
    id: ref.id,
    login: ref.login,
    display_name: ref.display_name,
    live: true,
    drops_enabled: true,
    game: active.campaign.game,
    viewers: 100 + (eventSeq % 900),
  };
  const state = progressFor(account, active.dropId);
  const dropView: DropProgressViewType = {
    campaign_id: active.campaign.id,
    campaign_name: active.campaign.name,
    game: active.campaign.game.name,
    drop_id: drop.id,
    drop_name: drop.name,
    current_minutes: state.minutes,
    required_minutes: drop.required_minutes,
    image_url: active.campaign.image_url,
  };

  return {
    channel,
    purpose: { kind: "DROP", campaign_id: active.campaign.id, drop_id: drop.id },
    miner: MinerKind.DROPS,
    since: account.watchSince,
    segments_requested: 1,
    drop: dropView,
    points: {
      balance: 1_000 + account.stats.points_earned,
      enabled: true,
      earned_session: account.stats.points_earned,
      subscribed: false,
    },
  };
};

const pointsSlotView = (account: DemoAccountType, slot: PointsSlotType): SlotViewType => ({
  channel: slot.channel,
  purpose: { kind: "POINTS", reason: slot.reason },
  miner: MinerKind.POINTS,
  since: account.watchSince,
  segments_requested: 1,
  points: {
    balance: (REAL_BALANCE[slot.channel.login] ?? 0) + account.stats.points_earned,
    enabled: true,
    earned_session: account.stats.points_earned,
    subscribed: slot.channel.login === "kaicenat",
  },
});

const slotsFor = (account: DemoAccountType): SlotViewType[] => {
  if (!account.mining) {
    return [];
  }

  const drop = dropSlot(account);
  const pointsViews = account.pointsSlots.map((slot) => pointsSlotView(account, slot));

  return [...(drop ? [drop] : []), ...pointsViews].slice(0, account.settings.slots);
};

const streamersFor = (account: DemoAccountType): StreamerViewType[] => {
  if (!account.mining) {
    return [];
  }

  const watching = account.pointsSlots.map((slot): StreamerViewType => ({
    login: slot.channel.login,
    channel: slot.channel,
    points: {
      balance: (REAL_BALANCE[slot.channel.login] ?? 0) + account.stats.points_earned,
      enabled: true,
      earned_session: account.stats.points_earned,
      subscribed: slot.channel.login === "kaicenat",
    },
    watching: true,
    streak_at_risk: false,
  }));

  const watchingLogins = new Set(watching.map((view) => view.login));
  // ! A paused channel streams the category of another campaign than the mined one.
  const mined = firstUnclaimedDrop(account)?.campaign.id;
  const otherGame = catalogCampaigns.find((campaign) => campaign.id !== mined)?.game;
  const last = account.staticStreamers
    .filter((entry) => !watchingLogins.has(entry.channel.login))
    .map((entry): StreamerViewType => ({
      login: entry.channel.login,
      channel: entry.paused && otherGame ? { ...entry.channel, game: otherGame } : entry.channel,
      points: {
        balance: entry.balance,
        enabled: true,
        earned_session: 0,
        streak: entry.streak,
        subscribed: entry.subscribed ?? false,
      },
      watching: false,
      streak_at_risk: entry.streakAtRisk ?? false,
      paused: entry.paused,
    }));

  return [...watching, ...last];
};

const buildAccountSnapshot = (account: DemoAccountType): AccountSnapshotType => ({
  id: account.id,
  login: account.login,
  display_name: account.display_name,
  source: account.source,
  avatar_url: account.avatar_url,
  settings: account.settings,
  status: account.status,
  problem: account.problem,
  slots: slotsFor(account),
  queue: queueFor(account),
  streamers: streamersFor(account),
  progress: buildAccountProgress(account),
  stats: account.stats,
  updated_at: iso(now()),
  badges_read_at: iso(now()),
  drops_held: account.drops_held,
  ...emptyAccountExtras,
  spam_channels: account.spam_channels,
  owned_badges: account.owned_badges,
});

const buildSnapshot = (): SnapshotType => ({
  version: `${__APP_VERSION__} · demo`,
  install_kind: InstallKind.BINARY,
  star_prompt: starPrompt,
  accounts: accounts.map(buildAccountSnapshot),
  catalog: catalogMeta,
  badges: badgesMeta,
  settings: globalSettings,
  history_retention_days: 90,
  quiet_window_active: globalSettings.quiet_window.enabled,
  vault: { mode: VaultMode.KEY_FILE, unlocked: vaultUnlocked },
  recent_events: journal.slice(0, 20),
  login: login ?? undefined,
  import: pendingImport ?? undefined,
  limits: CORE_LIMITS,
  import_default_patch: { proxy: "" } satisfies AccountSettingsPatchType,
});

const push = (): void => listeners?.onSnapshot(buildSnapshot());

const emit = (
  accountId: string,
  accountLogin: string,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: MinerEventType["context"] = {},
): void => {
  const event = addJournalEvent(accountId, accountLogin, kind, category, title, context);

  listeners?.onEvent(event);
};

// ! Distinct, toast-worthy live events beyond the constant points hum above: a channel points
// bonus, a followed streamer going live, a prediction won — one every `SPECIAL_EVENT_TICKS`
// ticks (minutes apart at the demo's own speed), rotated so two never land on the same tick.
const SPECIAL_EVENT_TICKS = 6;
let specialEventTicks = 0;
let olgaLive = false;

const emitSpecialEvent = (): void => {
  const account = accounts.find((a) => a.mining && a.settings.enabled) ?? accounts[0];

  const kind = Math.floor(specialEventTicks / SPECIAL_EVENT_TICKS) % 3;

  if (kind === 0) {
    const channel = account.pointsSlots.at(0)?.channel ?? realChannelType(realChannel("kaicenat"));

    emit(
      account.id,
      account.login,
      EventKind.BONUS_CLAIMED,
      EventCategory.POINTS,
      channel.display_name,
      {
        channel: channel.login,
        channel_name: channel.display_name,
        avatar: channel.avatar_url,
      },
    );
  } else if (kind === 1) {
    // ! `olga` starts offline (`channelBook`): the demo flips her live once, as a followed
    // streamer going live, then leaves her live for the rest of the visit.
    const channel = realChannelType(realChannel("olga"), { live: true });

    olgaLive = true;
    emit(
      account.id,
      account.login,
      EventKind.STREAM_ONLINE,
      EventCategory.OTHER,
      channel.display_name,
      {
        channel: channel.login,
        channel_name: channel.display_name,
        avatar: channel.avatar_url,
      },
    );
  } else {
    const channel = account.pointsSlots.at(0)?.channel ?? realChannelType(realChannel("laerezh"));
    const staked = 100 + (eventSeq % 400);

    emit(
      account.id,
      account.login,
      EventKind.PREDICTION_RESULT,
      EventCategory.OTHER,
      channel.display_name,
      {
        channel: channel.login,
        channel_name: channel.display_name,
        avatar: channel.avatar_url,
        bet_result: BetResult.WIN,
        points_won: Math.round(staked * 1.8),
        staked,
      },
    );
  }
};
const tick = (): void => {
  let changed = false;

  for (const account of accounts) {
    if (!account.mining || !account.settings.enabled) {
      continue;
    }

    // Drop progress: every tick, `DEMO_SPEED_MULTIPLIER` times faster than a real account.
    const active = account.wantsDrop ? firstUnclaimedDrop(account) : null;

    if (active) {
      const drop = active.campaign.drops.find((d) => d.id === active.dropId);

      if (drop) {
        const state = progressFor(account, active.dropId);
        const step = Math.max(1, Math.ceil(drop.required_minutes / 40)) * DEMO_SPEED_MULTIPLIER;

        state.minutes = Math.min(drop.required_minutes, state.minutes + step);
        account.stats.minutes_watched += step;
        changed = true;

        if (state.minutes >= drop.required_minutes && !state.instanceId) {
          // ! Twitch grants the drop here, whether or not auto-claim takes it right away.
          state.instanceId = `demo-instance-${account.id}-${drop.id}`;

          if (account.settings.drops.auto_claim) {
            state.claimed = true;
            account.stats.drops_claimed += 1;
            emit(
              account.id,
              account.login,
              EventKind.DROP_CLAIMED,
              EventCategory.DROPS,
              drop.name,
              {
                campaign_id: active.campaign.id,
                campaign_name: active.campaign.name,
                drop_id: drop.id,
                drop_name: drop.name,
                game: active.campaign.game.name,
              },
            );
          } else {
            emit(
              account.id,
              account.login,
              EventKind.DROP_PROGRESS,
              EventCategory.DROPS,
              drop.name,
              {
                campaign_id: active.campaign.id,
                campaign_name: active.campaign.name,
                drop_id: drop.id,
                drop_name: drop.name,
                current: state.minutes,
                required: drop.required_minutes,
              },
            );
          }
        }
      }
    }

    // Points: every tick (`DEMO_SPEED_MULTIPLIER`'s visible cadence), on the account's own
    // watched channel so the Journal's Channel column is never empty for this event.
    const earningSlot = account.pointsSlots.at(0) ?? (active ? null : null);
    const earningChannel = earningSlot?.channel ?? dropSlot(account)?.channel;

    if (earningChannel) {
      const earned = (5 + (eventSeq % 20)) * DEMO_SPEED_MULTIPLIER;

      account.stats.points_earned += earned;
      emit(
        account.id,
        account.login,
        EventKind.POINTS_EARNED,
        EventCategory.POINTS,
        earningChannel.display_name,
        {
          channel: earningChannel.login,
          channel_name: earningChannel.display_name,
          avatar: earningChannel.avatar_url,
          reason: "WATCH",
          earned,
          balance: (REAL_BALANCE[earningChannel.login] ?? 1_000) + account.stats.points_earned,
        },
      );
      changed = true;
    }
  }

  specialEventTicks += 1;

  if (specialEventTicks % SPECIAL_EVENT_TICKS === 0) {
    emitSpecialEvent();
  }

  if (changed) {
    push();
  }
};

const loadLiveData = async (): Promise<void> => {
  const readAt = iso(now());

  try {
    const [live, badges] = await Promise.all([fetchLiveCampaigns(now()), fetchLiveBadges()]);

    catalogCampaigns = live.campaigns;
    liveChannelsByCampaignId = live.liveChannelsByCampaignId;
    badgesList = badges;

    if (!liveAccountsSeeded) {
      liveAccountsSeeded = true;

      const priorityGames = topPriorityGames(catalogCampaigns);

      for (const account of accounts) {
        account.settings.drops.priority_games = priorityGames;
        // ! Drops the fictional order the account was built with: `queueFor` (the account's own
        // live queue) now supplies the natural order, `miningOrder()` falls back to it untouched.
        account.settings.drops.campaign_order = [];
      }
    }
  } catch {
    // Network unavailable, unexpected shape, or no live campaign/badge right now: keep the
    // fictional fallback already loaded, never an error banner in the demo.
  } finally {
    catalogMeta = {
      read_at: readAt,
      updated_at: readAt,
      fetched_at: readAt,
      interval_seconds: 120,
    };
    badgesMeta = {
      read_at: readAt,
      updated_at: readAt,
      fetched_at: readAt,
      interval_seconds: 300,
      next_manual_refresh_at: readAt,
    };
    push();
  }
};

export const demoSubscribe = (l: ListenersType): (() => void) => {
  listeners = l;
  l.onConnection(true);
  push();

  if (!tickHandle) {
    tickHandle = setInterval(tick, DEMO_TICK_MS);
  }

  if (!liveHandle) {
    void loadLiveData();
    liveHandle = setInterval(() => void loadLiveData(), DEMO_LIVE_REFRESH_MS);
  }

  return () => {
    listeners = null;
  };
};

// ! The banner's « Simulate… » menu calls these directly (never through `demoTransport`'s
// `CommandType`: no such command exists in the real core, these are demo-only shortcuts):
// each puts the real app into the exact state a live account would reach on its own.
const SIMULATED_STREAM_START_LOGIN = "redkhey";

export const simulateDropFinish = (): void => {
  const account = accounts.find((a) => a.mining && a.wantsDrop && a.settings.enabled);
  const active = account ? firstUnclaimedDrop(account) : null;
  const drop = active?.campaign.drops.find((d) => d.id === active.dropId);

  if (!account || !active || !drop) {
    return;
  }

  const state = progressFor(account, active.dropId);

  state.minutes = drop.required_minutes;
  state.instanceId = `demo-instance-${account.id}-${drop.id}`;
  state.claimed = true;
  account.stats.drops_claimed += 1;
  emit(account.id, account.login, EventKind.DROP_CLAIMED, EventCategory.DROPS, drop.name, {
    campaign_id: active.campaign.id,
    campaign_name: active.campaign.name,
    drop_id: drop.id,
    drop_name: drop.name,
    game: active.campaign.game.name,
  });
  push();
};

export const simulateStreamStart = (): void => {
  const account = accounts.find((a) => a.mining) ?? accounts[0];
  const channel = realChannelType(realChannel(SIMULATED_STREAM_START_LOGIN), { live: true });

  emit(
    account.id,
    account.login,
    EventKind.STREAM_ONLINE,
    EventCategory.OTHER,
    channel.display_name,
    {
      channel: channel.login,
      channel_name: channel.display_name,
      avatar: channel.avatar_url,
    },
  );
  push();
};

let outageTimer: ReturnType<typeof setTimeout> | undefined;

/** The app's own offline indicator, then its recovery, a few seconds later. */
export const simulateTwitchOutage = (): void => {
  clearTimeout(outageTimer);
  listeners?.onConnection(false);
  outageTimer = setTimeout(() => listeners?.onConnection(true), 4_000);
};

const settleLogin = (accountId: string): void => {
  if (!login) {
    return;
  }

  login = { ...login, status: LoginFlowStatus.COMPLETED, account_id: accountId };
  push();

  setTimeout(() => {
    login = null;
    push();
  }, 2_000);
};

const addMiningAccount = (): string => {
  const account = newAccount(AccountStatus.MINING);

  accounts = [...accounts, account];

  return account.id;
};

const randomCode = (): string =>
  Array.from(
    { length: 8 },
    () => "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"[Math.floor(Math.random() * 32)],
  ).join("");

const handleCommand = (command: CommandType): void => {
  switch (command.command) {
    case "CANCEL_LOGIN": {
      clearTimeout(loginTimer);
      loginTimer = undefined;
      login = null;
      break;
    }

    case "CANCEL_IMPORT_TOKENS":
    case "DISMISS_IMPORT_TOKENS": {
      pendingImport = null;
      break;
    }

    case "REMOVE_ACCOUNT": {
      accounts = accounts.filter((a) => a.id !== command.account_id);
      break;
    }

    case "SET_ACCOUNT_SETTINGS": {
      const account = accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.settings = command.settings;
        account.mining =
          account.settings.enabled && account.status !== AccountStatus.LOGIN_REQUIRED;
      }

      break;
    }

    case "REORDER_ACCOUNTS": {
      const byId = new Map(accounts.map((a) => [a.id, a]));

      accounts = [
        ...command.account_ids.flatMap((id) => {
          const found = byId.get(id);

          return found ? [found] : [];
        }),
        ...accounts.filter((a) => !command.account_ids.includes(a.id)),
      ];
      break;
    }

    case "SET_GLOBAL_SETTINGS": {
      globalSettings = command.settings;
      break;
    }

    case "REFRESH_ACCOUNT": {
      break;
    }

    case "CLAIM_DROP": {
      const account = accounts.find((a) => a.id === command.account_id);

      if (!account) {
        break;
      }

      const state = progressFor(account, command.drop_instance_id);

      if (!state.claimed) {
        state.claimed = true;
        account.stats.drops_claimed += 1;
      }

      break;
    }

    case "SET_PASSPHRASE": {
      break;
    }

    case "UNLOCK": {
      vaultUnlocked = true;
      break;
    }

    case "LOCK": {
      vaultUnlocked = false;
      break;
    }

    case "ADD_SPAM_CHANNEL": {
      const account = accounts.find((a) => a.id === command.account_id);

      if (account && !account.spam_channels.some((c) => c.login === command.login)) {
        account.spam_channels = [
          ...account.spam_channels,
          { login: command.login, in_points: true },
        ];
      }

      break;
    }

    case "FORGET_SPAM_CHANNEL": {
      const account = accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.spam_channels = account.spam_channels.filter((c) => c.login !== command.login);
      }

      break;
    }

    case "CANCEL_BURST": {
      break;
    }

    case "DISMISS_STAR_PROMPT": {
      starPrompt = false;
      break;
    }

    case "PAUSE_ACCOUNT": {
      const account = accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.settings = { ...account.settings, paused_until: command.until };
      }

      break;
    }

    case "PAUSE_ALL_ACCOUNTS": {
      accounts = accounts.map((account) => ({
        ...account,
        settings: { ...account.settings, paused_until: command.until },
      }));
      break;
    }
  }

  push();
};

const channelBook = (): Map<string, ChannelType> => {
  const book = new Map<string, ChannelType>();

  for (const real of DEMO_REAL_CHANNELS) {
    book.set(real.login, realChannelType(real, { live: real.login !== "olga" || olgaLive }));
  }

  for (const account of accounts) {
    for (const slot of account.pointsSlots) {
      book.set(slot.channel.login, slot.channel);
    }

    for (const entry of account.staticStreamers) {
      book.set(entry.channel.login, entry.channel);
    }
  }

  return book;
};

const bucketKey = (at: string): string => at.slice(0, 10);

const inRange = (event: MinerEventType, sinceMs: number, untilMs: number): boolean => {
  const at = Date.parse(event.at);

  return at >= sinceMs && at <= untilMs;
};

// ! The demo's predictions are the journal's results of the accounts recording them, each given
// two sides with made-up numbers, shaped like the core's export records.
const demoPredictions = (query: PredictionExportQueryType) => {
  const sinceMs = query.since ? Date.parse(query.since) : -Infinity;
  const untilMs = query.until ? Date.parse(query.until) : Infinity;
  const recording = new Set(
    accounts
      .filter((account) => account.settings.points.prediction_history)
      .map((account) => account.id),
  );

  return journal
    .filter(
      (event) =>
        event.kind === EventKind.PREDICTION_RESULT &&
        recording.has(event.account_id) &&
        inRange(event, sinceMs, untilMs) &&
        (!query.account_ids || query.account_ids.includes(event.account_id)) &&
        (!query.channels || query.channels.includes(event.context.channel ?? "")),
    )
    .map((event) => {
      const won = event.context.bet_result === BetResult.WIN;
      const createdMs = Date.parse(event.at) - 180_000;
      const poolPoints = 15_000;
      const snapshot = (points: number, users: number, scale: number) => ({
        points: points * scale,
        users: users * scale,
        odds: Number((poolPoints / points).toFixed(2)),
      });
      const side = (id: string, title: string, points: number, users: number) => ({
        id,
        title,
        at_bet: snapshot(points, users, 1),
        at_close: snapshot(points, users, 2),
      });

      return {
        id: `demo-${event.id}`,
        account_id: event.account_id,
        account: event.account_login,
        channel: event.context.channel ?? "",
        title: "Will we win this round?",
        created_at: iso(createdMs),
        window_seconds: 120,
        locked_at: iso(createdMs + 120_000),
        ended_at: event.at,
        status: "RESOLVED",
        winning_outcome_id: won ? "yes" : "no",
        bet_at: iso(createdMs + 110_000),
        strategy: Strategy.SMART,
        picked_outcome_id: "yes",
        pick_reason: null,
        stake: event.context.staked ?? null,
        result: event.context.bet_result ?? null,
        payout: event.context.points_won ?? 0,
        skip_reason: null,
        outcomes: [side("yes", "Yes", 6_000, 40), side("no", "No", 9_000, 25)],
      };
    });
};

const csvCell = (value: string | number | null): string => {
  const text = value === null ? "" : String(value);

  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
};

// ! The same columns, in the same order, as the real export (`prediction_history.rs`).
const PREDICTIONS_CSV_HEADER = [
  "Prediction ID",
  "Account",
  "Channel",
  "Title",
  "Created",
  "Locked",
  "Ended",
  "Status",
  "Outcome ID",
  "Outcome",
  "Winner",
  "Bet-time points",
  "Bet-time users",
  "Bet-time odds",
  "Closing points",
  "Closing users",
  "Closing odds",
  "Bet time",
  "Strategy",
  "Picked",
  "Pick reason",
  "Stake",
  "Result",
  "Payout",
  "Skip reason",
];

const demoPredictionsCsv = (records: ReturnType<typeof demoPredictions>): string => {
  const rows = records.flatMap((record) =>
    record.outcomes.map((outcome) => [
      record.id,
      record.account,
      record.channel,
      record.title,
      record.created_at,
      record.locked_at,
      record.ended_at,
      record.status,
      outcome.id,
      outcome.title,
      String(record.winning_outcome_id === outcome.id),
      outcome.at_bet.points,
      outcome.at_bet.users,
      outcome.at_bet.odds,
      outcome.at_close.points,
      outcome.at_close.users,
      outcome.at_close.odds,
      record.bet_at,
      record.strategy,
      String(record.picked_outcome_id === outcome.id),
      record.pick_reason,
      record.stake,
      record.result,
      record.payout,
      record.skip_reason,
    ]),
  );

  return `\uFEFF${[PREDICTIONS_CSV_HEADER, ...rows]
    .map((cells) => cells.map(csvCell).join(","))
    .join("\r\n")}\r\n`;
};

export const demoTransport = async (
  command: RoutedCommandType,
  request: { params?: object; data?: unknown },
): Promise<unknown> => {
  switch (command) {
    case TauriCommand.SNAPSHOT:
      return { snapshot: buildSnapshot() };

    case TauriCommand.COMMAND: {
      // ! `sendCommand` sends the command itself as the body (`{ data: command }`), the same body
      // the web server's `POST /api/command` reads.
      handleCommand(request.data as CommandType);

      return {};
    }

    case TauriCommand.REFRESH_BADGES:
      return { refresh: { count: badgesList.length } };

    case TauriCommand.START_LOGIN: {
      clearTimeout(loginTimer);

      const flowId = randomCode();

      login = {
        flow_id: flowId,
        // ! Demo-only, never a real Twitch address: `LoginCode.svelte` reads `DEMO_MODE` and
        // never turns this into a clickable link, with a note saying so instead.
        user_code: randomCode(),
        verification_uri: "https://www.twitch.tv/activate",
        issued_at: iso(now()),
        expires_at: iso(now() + 5 * 60_000),
        status: LoginFlowStatus.PENDING,
      };
      push();
      loginTimer = setTimeout(() => settleLogin(addMiningAccount()), 4_000);

      return { login };
    }

    case TauriCommand.CHECK_PASTED_TOKEN: {
      const login_ = nextLogin();

      usedLogins.delete(login_);

      return {
        check: {
          login: login_,
          display_name: login_[0].toUpperCase() + login_.slice(1),
          avatar_url: demoAvatar(),
          already_added: false,
          persona: ClientPersonaType.WEB,
          scopes_ok: true,
        },
      };
    }

    case TauriCommand.IMPORT_TOKENS: {
      const body = request.data as ImportTokensRequestType;
      const lines = body.tokens
        .map((token) => token.trim())
        .filter(Boolean)
        .map(() => {
          const account = newAccount(AccountStatus.MINING);

          accounts = [...accounts, account];

          return { status: "IMPORTED" as const, account_id: account.id };
        });

      pendingImport = { flow_id: randomCode(), lines, status: ImportTokensFlowStatus.COMPLETED };
      push();

      return { import: pendingImport };
    }

    case TauriCommand.LOOKUP_CHANNEL: {
      const query = request.params as ChannelQueryType;
      const known = channelBook().get(query.login);
      const match =
        known ??
        catalogCampaigns.flatMap((c) => c.allowed_channels).find((c) => c.login === query.login);
      const ref = match ?? demoChannel(`demo-lookup-${query.login}`, query.login);

      return {
        channel:
          known ??
          ({
            id: ref.id,
            login: ref.login,
            display_name: ref.display_name,
            live: false,
            drops_enabled: false,
          } satisfies ChannelType),
      };
    }

    case TauriCommand.CHANNEL_BANNERS:
      return { banners: {} };

    case TauriCommand.SEARCH:
      return { games: [], channels: [] } satisfies SearchResponseType;

    case TauriCommand.LOOKUP_CHANNELS: {
      const body = request.data as { logins: string[] };
      const book = channelBook();
      const channels = body.logins.flatMap((login_) => {
        const found = book.get(login_);

        return found ? [found] : [];
      });
      const missing = body.logins.filter((login_) => !book.has(login_));

      return { channels, missing, unchecked: [] } satisfies ChannelsLookupResponseType;
    }

    case TauriCommand.FOLLOWS:
      return { channels: [] };

    case TauriCommand.SPAM_CHANNEL: {
      const query = request.params as { login: string };
      const account = accounts.find((a) => a.spam_channels.some((c) => c.login === query.login));
      const entry = account?.spam_channels.find((c) => c.login === query.login);
      const rewards = account?.spamRewardsByLogin.get(query.login) ?? [
        demoSpamReward(`${query.login}-hydrate`, "Hydrate!", 50),
        demoSpamReward(`${query.login}-shoutout`, "Shoutout", 200),
      ];

      return {
        channel: {
          login: query.login,
          balance: {
            balance: entry?.balance ?? 1_000,
            changed_at: iso(now()),
          } satisfies SpamBalanceType,
          rewards,
        } satisfies SpamChannelViewType,
      };
    }

    case TauriCommand.SPAM_BALANCE: {
      const query = request.params as { login: string };
      const account = accounts.find((a) => a.spam_channels.some((c) => c.login === query.login));
      const entry = account?.spam_channels.find((c) => c.login === query.login);

      return {
        balance: {
          balance: entry?.balance ?? 1_000,
          changed_at: iso(now()),
        } satisfies SpamBalanceType,
      };
    }

    case TauriCommand.REDEEM:
      return { burst_id: randomCode() };

    case TauriCommand.TEST_NOTIFICATION: {
      const testRequest = request.data as NotificationTestRequestType;
      const target = NotificationTarget[testRequest.target];

      return { target, problem: undefined } satisfies NotificationTestType;
    }

    case TauriCommand.TEST_PROXY:
      return { latency_ms: 80 };

    case TauriCommand.HISTORY: {
      const query = request.params as HistoryQueryType;
      const filtered = journal.filter(
        (event) =>
          (!query.account_ids || query.account_ids.includes(event.account_id)) &&
          (!query.category || event.category === query.category) &&
          (!query.kinds || query.kinds.includes(event.kind)),
      );

      return { events: filtered.slice(0, query.limit ?? 50) } satisfies HistoryResponseType;
    }

    case TauriCommand.HISTORY_EXPORT:
      return {
        csv: "id,at,account,kind,title\n",
        counts: [],
        truncated: false,
      } satisfies HistoryExportResponseType;

    case TauriCommand.PREDICTIONS_EXPORT: {
      const query = request.params as PredictionExportQueryType;
      const records = demoPredictions(query);

      return {
        content:
          query.format === ExportFormat.JSON
            ? JSON.stringify(records, null, 2)
            : demoPredictionsCsv(records),
        predictions: records.length,
        truncated: false,
      } satisfies PredictionExportResponseType;
    }

    case TauriCommand.HISTORY_STATS: {
      const query = request.params as HistoryStatsQueryType;
      const sinceMs = Date.parse(query.since);
      const untilMs = Date.parse(query.until);
      const scoped = journal.filter(
        (event) =>
          inRange(event, sinceMs, untilMs) &&
          (!query.account_ids || query.account_ids.includes(event.account_id)),
      );

      const pointsEvents = scoped.filter((event) => event.kind === EventKind.POINTS_EARNED);
      const dropsEvents = scoped.filter((event) => event.kind === EventKind.DROP_CLAIMED);
      const predictionsWon = scoped.filter(
        (event) =>
          event.kind === EventKind.PREDICTION_RESULT && event.context.bet_result === BetResult.WIN,
      );

      const byDay = new Map<string, number>();

      for (const event of pointsEvents) {
        const key = bucketKey(event.at);

        byDay.set(key, (byDay.get(key) ?? 0) + (event.context.earned ?? 0));
      }

      const pointsByDay: PointsByDayType[] = [...byDay.entries()]
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([day, points]) => ({ day_start: `${day}T00:00:00.000Z`, reason: "WATCH", points }));

      const byCategory = new Map<string, number>();

      for (const event of dropsEvents) {
        const category = event.context.game ?? "Other";

        byCategory.set(category, (byCategory.get(category) ?? 0) + 1);
      }

      const dropsByCategory: DropsByCategoryType[] = [...byCategory.entries()].map(
        ([category, count]) => ({
          category,
          count,
        }),
      );

      const pointsByStreamer = new Map<string, number>();
      const minutesByStreamer = new Map<string, number>();
      const predictionsWonByStreamer = new Map<string, number>();

      for (const event of pointsEvents) {
        if (event.context.channel) {
          pointsByStreamer.set(
            event.context.channel,
            (pointsByStreamer.get(event.context.channel) ?? 0) + (event.context.earned ?? 0),
          );
        }
      }

      for (const event of scoped) {
        if (event.kind === EventKind.WATCH_STARTED && event.context.channel) {
          minutesByStreamer.set(
            event.context.channel,
            (minutesByStreamer.get(event.context.channel) ?? 0) + 30,
          );
        }
      }

      for (const event of predictionsWon) {
        if (event.context.channel) {
          predictionsWonByStreamer.set(
            event.context.channel,
            (predictionsWonByStreamer.get(event.context.channel) ?? 0) + 1,
          );
        }
      }

      const topStreamers: StreamerPointsType[] = [...pointsByStreamer.entries()]
        .sort(([, a], [, b]) => b - a)
        .map(([streamerLogin, points]) => ({ login: streamerLogin, points }));

      return {
        points_by_day: pointsByDay,
        drops_by_category: dropsByCategory,
        top_streamers_by_points: topStreamers,
        points_total: pointsEvents.reduce((sum, event) => sum + (event.context.earned ?? 0), 0),
        drops_claimed_total: dropsEvents.length,
        minutes_watched_total: accounts.reduce((sum, a) => sum + a.stats.minutes_watched, 0),
        predictions_won_total: predictionsWon.length,
        top_points_streamer: topStreamers.at(0),
        top_category: dropsByCategory.at(0),
        top_watched_streamer: [...minutesByStreamer.entries()]
          .sort(([, a], [, b]) => b - a)
          .map(([streamerLogin, minutes]) => ({ login: streamerLogin, minutes }))
          .at(0),
        top_predictions_streamer: [...predictionsWonByStreamer.entries()]
          .sort(([, a], [, b]) => b - a)
          .map(([streamerLogin, won]) => ({ login: streamerLogin, won }))
          .at(0),
      } satisfies HistoryStatsResponseType;
    }

    case TauriCommand.HISTORY_CURVE: {
      const query = request.params as HistoryCurveQueryType;
      const sinceMs = Date.parse(query.since);
      const untilMs = Date.parse(query.until);
      const events = journal.filter(
        (event) =>
          event.account_id === query.account_id &&
          event.context.channel === query.channel &&
          inRange(event, sinceMs, untilMs),
      );

      return { events, since: query.since, until: query.until } satisfies HistoryCurveResponseType;
    }

    case TauriCommand.BADGES:
      return { badges: badgesList } satisfies BadgesResponseType;

    case TauriCommand.CATALOG:
      return { campaigns: catalogCampaigns } satisfies CatalogResponseType;

    case TauriCommand.LOGS: {
      const lines = [
        {
          level: LogLevel.INFO,
          target: "drops_api",
          text: "Catalogue refreshed: 2 campaigns, 128 drops",
        },
        {
          level: LogLevel.INFO,
          target: "realtime",
          text: "Watching kaicenat (Just Chatting) for channel points",
        },
        {
          level: LogLevel.INFO,
          target: "watcher",
          text: "Drop progress: 18/30 min on the mining account's channel",
        },
        {
          level: LogLevel.WARN,
          target: "realtime",
          text: "stableronaldo's watch streak is at risk, recovering next live",
        },
        {
          level: LogLevel.INFO,
          target: "spam_points",
          text: "Reward redeemed on encoore's channel: Hydrate!",
        },
        {
          level: LogLevel.WARN,
          target: "drops_api",
          text: "Twitch is holding back 2 claims pending the publisher link",
        },
        {
          level: LogLevel.INFO,
          target: "updater",
          text: "No update available (running the latest release)",
        },
      ].map((line, index) => ({
        id: index + 1,
        at: iso(now() - index * 90_000),
        account: index % 2 === 0 ? accounts[0]?.login : undefined,
        ...line,
      }));

      return { lines } satisfies LogsResponseType;
    }

    case TauriCommand.LOGS_REPORT:
      return { report: "" };

    case TauriCommand.REQUESTS: {
      const entries: Omit<RequestEntryType, "id">[] = [
        {
          source: RequestSource.LIVE,
          at: iso(now() - 2_000),
          kind: RequestKind.GQL,
          target: "ChannelPointsContext",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 180,
        },
        {
          source: RequestSource.LIVE,
          at: iso(now() - 20_000),
          kind: RequestKind.PLAYLIST,
          target: "usher.ttvnw.net",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 240,
        },
        {
          source: RequestSource.LIVE,
          at: iso(now() - 45_000),
          kind: RequestKind.CATALOG,
          target: "/api/twitch/drops",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 310,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 90_000),
          kind: RequestKind.SEGMENT,
          target: "video-weaver.ttvnw.net",
          outcome: RequestOutcome.TIMEOUT,
          duration_ms: 8_000,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 120_000),
          kind: RequestKind.BADGES,
          target: "/api/twitch/badges",
          outcome: RequestOutcome.STATUS,
          status: 304,
          duration_ms: 95,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 180_000),
          kind: RequestKind.AUTH,
          target: "id.twitch.tv",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 140,
        },
      ];

      return {
        requests: entries.map((entry, index) => ({ id: index + 1, ...entry })),
      } satisfies RequestsResponseType;
    }

    case TauriCommand.REQUESTS_REPORT:
      return { report: "" };

    default:
      return {};
  }
};

export const demoAuthStatus = (): AuthStatusType => ({
  authorized: true,
  public: true,
  via_header: false,
  header_user: null,
  header_name: null,
});

// Rich, multi-day Journal and Statistics: generated once, from the accounts already built above,
// so both pages always agree (the Journal's own entries are exactly what Statistics aggregates).
const JOURNAL_SPAN_DAYS = 92;
const EVENTS_PER_DAY = 3;

const richAccounts = accounts.filter((account) => account.journalRich);

const seedCycle: readonly {
  kind: EventKind;
  category: EventCategory;
}[] = [
  { kind: EventKind.WATCH_STARTED, category: EventCategory.DROPS },
  { kind: EventKind.DROP_PROGRESS, category: EventCategory.DROPS },
  { kind: EventKind.DROP_CLAIMED, category: EventCategory.DROPS },
  { kind: EventKind.POINTS_EARNED, category: EventCategory.POINTS },
  { kind: EventKind.BONUS_CLAIMED, category: EventCategory.POINTS },
  { kind: EventKind.PREDICTION_RESULT, category: EventCategory.OTHER },
  { kind: EventKind.RAID_JOINED, category: EventCategory.POINTS },
  { kind: EventKind.STREAK_RECOVERED, category: EventCategory.OTHER },
];

const seedEventContext = (
  kind: EventKind,
  channel: RealChannelType,
  seq: number,
): { title: string; context: MinerEventType["context"] } => {
  const game = catalogCampaigns[seq % catalogCampaigns.length]?.game.name ?? "Aurora Drift";
  const campaign = catalogCampaigns[seq % catalogCampaigns.length];

  switch (kind) {
    case EventKind.WATCH_STARTED:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          watch_reason: PointsReason.LIST_ORDER,
        },
      };
    case EventKind.DROP_PROGRESS:
      return {
        title: `Drop ${1 + (seq % 3)}`,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          drop_name: `Drop ${1 + (seq % 3)}`,
          campaign_id: campaign.id,
          campaign_name: campaign.name,
          game,
          current: 10 + (seq % 20),
          required: 30,
        },
      };
    case EventKind.DROP_CLAIMED:
      return {
        title: `Drop ${1 + (seq % 3)}`,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          drop_name: `Drop ${1 + (seq % 3)}`,
          campaign_id: campaign.id,
          campaign_name: campaign.name,
          game,
        },
      };
    case EventKind.BONUS_CLAIMED:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
        },
      };
    case EventKind.PREDICTION_RESULT:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          bet_result: seq % 3 === 0 ? BetResult.LOSE : BetResult.WIN,
          points_won: seq % 3 === 0 ? undefined : 50 + (seq % 300),
          staked: 100,
        },
      };
    case EventKind.RAID_JOINED:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
        },
      };
    case EventKind.STREAK_RECOVERED:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
        },
      };
    default:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          reason: "WATCH",
          earned: 10 + (seq % 40),
          balance: 1_000 + seq,
        },
      };
  }
};

const seedJournal = (): MinerEventType[] => {
  if (richAccounts.length === 0) {
    return [];
  }

  const events: MinerEventType[] = [];
  let seq = 0;

  for (let dayOffset = JOURNAL_SPAN_DAYS; dayOffset >= 1; dayOffset -= 1) {
    const dayStart = now() - dayOffset * DAY_MS;

    for (let i = 0; i < EVENTS_PER_DAY; i += 1) {
      const account = richAccounts[seq % richAccounts.length];
      const channel = DEMO_REAL_CHANNELS[seq % DEMO_REAL_CHANNELS.length];
      const entry = seedCycle[seq % seedCycle.length];
      const at = iso(dayStart + i * (DAY_MS / EVENTS_PER_DAY));
      const { title, context } = seedEventContext(entry.kind, channel, seq);

      events.push(
        demoJournalEvent(
          seq + 1,
          at,
          account.id,
          account.login,
          entry.kind,
          entry.category,
          title,
          context,
        ),
      );
      seq += 1;
    }
  }

  // Once, a session expiring, to cover the "other" category and the sign-in-required account.
  const stale = accounts.find((account) => account.status === AccountStatus.LOGIN_REQUIRED);

  if (stale) {
    events.push(
      demoJournalEvent(
        seq + 1,
        iso(now() - 2 * DAY_MS),
        stale.id,
        stale.login,
        EventKind.SESSION_EXPIRED,
        EventCategory.OTHER,
        stale.login,
        {},
      ),
    );
  }

  return events.sort((a, b) => Date.parse(b.at) - Date.parse(a.at));
};

journal = seedJournal();
eventSeq = journal.length + 1;
