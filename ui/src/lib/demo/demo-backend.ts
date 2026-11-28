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
import { ClientPersonaType } from "../bindings/ClientPersonaType";
import type { CommandType } from "../bindings/CommandType";
import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import type { DropProgressViewType } from "../bindings/DropProgressViewType";
import type { DropStateType } from "../bindings/DropStateType";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import type { HistoryExportResponseType } from "../bindings/HistoryExportResponseType";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { HistoryResponseType } from "../bindings/HistoryResponseType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { HistoryCurveResponseType } from "../bindings/HistoryCurveResponseType";
import type { ImportTokensFlowViewType } from "../bindings/ImportTokensFlowViewType";
import { ImportTokensFlowStatus } from "../bindings/ImportTokensFlowStatus";
import type { ImportTokensRequestType } from "../bindings/ImportTokensRequestType";
import { InstallKind } from "../bindings/InstallKind";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import type { LoginFlowViewType } from "../bindings/LoginFlowViewType";
import { LoginFlowStatus } from "../bindings/LoginFlowStatus";
import type { MinerEventType } from "../bindings/MinerEventType";
import { MinerKind } from "../bindings/MinerKind";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import { NotificationTarget } from "../bindings/NotificationTarget";
import { ProxyScheme } from "../bindings/ProxyScheme";
import type { QueueItemType } from "../bindings/QueueItemType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import type { SlotViewType } from "../bindings/SlotViewType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { SpamBalanceType } from "../bindings/SpamBalanceType";
import type { SpamChannelViewType } from "../bindings/SpamChannelViewType";
import type { StreamerViewType } from "../bindings/StreamerViewType";
import { TauriCommand } from "../api/api.constants";
import type { ListenersType, RoutedCommandType } from "../api/client";
import { VaultMode } from "../bindings/VaultMode";
import { DEMO_LIVE_REFRESH_MS, DEMO_TICK_MS } from "./demo.constants";
import {
  DEMO_LOGIN_POOL,
  defaultAccountSettings,
  defaultGlobalSettings,
  demoAvatar,
  demoChannel,
  demoJournalEvent,
  emptyAccountExtras,
  fallbackBadges,
  fallbackCampaigns,
} from "./demo-fixtures";
import { fetchLiveBadges, fetchLiveCampaigns } from "./demo-live";
import { readDemoUser } from "./demo-user";

type DropProgressState = { minutes: number; claimed: boolean };

type DemoAccountType = {
  id: string;
  login: string;
  display_name: string;
  avatar_url: string;
  source: AccountSource;
  settings: AccountSettingsType;
  status: AccountStatus;
  problem?: AccountSnapshotType["problem"];
  stats: AccountStatsType;
  spam_channels: AccountSnapshotType["spam_channels"];
  owned_badges: AccountSnapshotType["owned_badges"];
  mining: boolean;
  progress: Map<string, DropProgressState>;
  watchSince: string;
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

let starPrompt = true;
let vaultUnlocked = true;
let journal: MinerEventType[] = [];

let login: LoginFlowViewType | null = null;
let loginTimer: ReturnType<typeof setTimeout> | null = null;
let pendingImport: ImportTokensFlowViewType | null = null;

const usedLogins = new Set<string>();

const nextLogin = (): string => {
  const free = DEMO_LOGIN_POOL.find((login_) => !usedLogins.has(login_));
  const login_ = free ?? `${DEMO_LOGIN_POOL[0]}${usedLogins.size}`;

  usedLogins.add(login_);

  return login_;
};

const newAccount = (
  status: AccountStatus,
  problem?: AccountSnapshotType["problem"],
): DemoAccountType => {
  const login_ = nextLogin();

  return {
    id: `demo-${login_}`,
    login: login_,
    display_name: login_[0].toUpperCase() + login_.slice(1),
    avatar_url: demoAvatar(login_),
    source: AccountSource.DEVICE_CODE,
    settings: defaultAccountSettings(),
    status,
    problem,
    stats: {
      drops_claimed: 0,
      points_earned: 0,
      minutes_watched: 0,
      bonuses_claimed: 0,
      predictions_won: 0,
      predictions_lost: 0,
    },
    spam_channels: [],
    owned_badges: [],
    mining: status === AccountStatus.MINING,
    progress: new Map(),
    watchSince: iso(now()),
  };
};

let accounts: DemoAccountType[] = [
  newAccount(AccountStatus.MINING),
  newAccount(AccountStatus.PAUSED),
  newAccount(AccountStatus.LOGIN_REQUIRED, ErrorApiMessage.SESSION_EXPIRED),
];

accounts[1].settings.enabled = false;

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
  proxy_schemes: [
    ProxyScheme.HTTP,
    ProxyScheme.HTTPS,
    ProxyScheme.SOCKS4,
    ProxyScheme.SOCKS4A,
    ProxyScheme.SOCKS5,
    ProxyScheme.SOCKS5H,
  ],
};

let globalSettings = defaultGlobalSettings();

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
  journal = [event, ...journal].slice(0, 300);

  return event;
};

const buildAccountProgress = (account: DemoAccountType): CampaignProgressType[] =>
  catalogCampaigns.map((campaign) => ({
    id: campaign.id,
    in_inventory: false,
    drops: campaign.drops.map((drop): DropStateType => {
      const state = progressFor(account, drop.id);

      return {
        id: drop.id,
        current_minutes: state.minutes,
        claimed: state.claimed,
        preconditions_met: true,
        badge_owned: false,
        current_subs: 0,
        periods_done: state.claimed ? 1 : 0,
      };
    }),
  }));

const firstUnclaimedDrop = (
  account: DemoAccountType,
): { campaign: CampaignType; dropId: string } | null => {
  for (const campaign of catalogCampaigns) {
    for (const drop of campaign.drops) {
      if (!progressFor(account, drop.id).claimed) {
        return { campaign, dropId: drop.id };
      }
    }
  }

  return null;
};

const slotsFor = (account: DemoAccountType): SlotViewType[] => {
  if (!account.mining) {
    return [];
  }

  const active = firstUnclaimedDrop(account);

  if (!active) {
    return [];
  }

  const drop = active.campaign.drops.find((d) => d.id === active.dropId);

  if (!drop) {
    return [];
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

  return [
    {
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
    },
  ];
};

const streamersFor = (account: DemoAccountType): StreamerViewType[] => {
  const slots = slotsFor(account);

  if (slots.length === 0) {
    return [];
  }

  const slot = slots[0];

  return [
    {
      login: slot.channel.login,
      channel: slot.channel,
      points: slot.points ?? {
        balance: 1_000,
        enabled: true,
        earned_session: 0,
        subscribed: false,
      },
      watching: true,
      streak_at_risk: false,
    },
  ];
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
  queue: [] satisfies QueueItemType[],
  streamers: streamersFor(account),
  progress: buildAccountProgress(account),
  stats: account.stats,
  updated_at: iso(now()),
  badges_read_at: iso(now()),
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
  quiet_window_active: false,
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

const tick = (): void => {
  let changed = false;

  for (const account of accounts) {
    if (!account.mining || !account.settings.enabled) {
      continue;
    }

    const active = firstUnclaimedDrop(account);

    if (!active) {
      continue;
    }

    const drop = active.campaign.drops.find((d) => d.id === active.dropId);

    if (!drop) {
      continue;
    }

    const state = progressFor(account, active.dropId);
    const step = Math.max(1, Math.ceil(drop.required_minutes / 40));

    state.minutes = Math.min(drop.required_minutes, state.minutes + step);
    account.stats.minutes_watched += step;
    changed = true;

    if (state.minutes >= drop.required_minutes && !state.claimed) {
      if (account.settings.drops.auto_claim) {
        state.claimed = true;
        account.stats.drops_claimed += 1;
        emit(account.id, account.login, EventKind.DROP_CLAIMED, EventCategory.DROPS, drop.name, {
          campaign_id: active.campaign.id,
          campaign_name: active.campaign.name,
          drop_id: drop.id,
          drop_name: drop.name,
          game: active.campaign.game.name,
        });
      } else {
        emit(account.id, account.login, EventKind.DROP_PROGRESS, EventCategory.DROPS, drop.name, {
          campaign_id: active.campaign.id,
          campaign_name: active.campaign.name,
          drop_id: drop.id,
          drop_name: drop.name,
          current: state.minutes,
          required: drop.required_minutes,
        });
      }
    }

    if (eventSeq % 3 === 0) {
      const earned = 10 + (eventSeq % 40);

      account.stats.points_earned += earned;
      emit(account.id, account.login, EventKind.POINTS_EARNED, EventCategory.POINTS, "", {
        earned,
        balance: 1_000 + account.stats.points_earned,
      });
    }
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
      if (loginTimer) {
        clearTimeout(loginTimer);
        loginTimer = null;
      }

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

export const demoTransport = async (
  command: RoutedCommandType,
  request: { params?: object; data?: unknown },
): Promise<unknown> => {
  switch (command) {
    case TauriCommand.SNAPSHOT:
      return { snapshot: buildSnapshot() };

    case TauriCommand.COMMAND: {
      const commandRequest = request.data as { command: CommandType };

      handleCommand(commandRequest.command);

      return {};
    }

    case TauriCommand.REFRESH_BADGES:
      return { refresh: { count: badgesList.length } };

    case TauriCommand.START_LOGIN: {
      if (loginTimer) {
        clearTimeout(loginTimer);
      }

      const flowId = randomCode();

      login = {
        flow_id: flowId,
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
          avatar_url: demoAvatar(login_),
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
      const match = catalogCampaigns
        .flatMap((c) => c.allowed_channels)
        .find((c) => c.login === query.login);
      const ref = match ?? demoChannel(`demo-lookup-${query.login}`, query.login);

      return {
        channel: {
          id: ref.id,
          login: ref.login,
          display_name: ref.display_name,
          live: false,
          drops_enabled: false,
        } satisfies ChannelType,
      };
    }

    case TauriCommand.CHANNEL_BANNERS:
      return { banners: {} };

    case TauriCommand.SEARCH:
      return { games: [], channels: [] } satisfies SearchResponseType;

    case TauriCommand.LOOKUP_CHANNELS:
      return { channels: [], missing: [], unchecked: [] } satisfies ChannelsLookupResponseType;

    case TauriCommand.FOLLOWS:
      return { channels: [] };

    case TauriCommand.SPAM_CHANNEL: {
      const query = request.params as { login: string };

      return {
        channel: {
          login: query.login,
          balance: { balance: 1_000, changed_at: iso(now()) } satisfies SpamBalanceType,
          rewards: [],
        } satisfies SpamChannelViewType,
      };
    }

    case TauriCommand.SPAM_BALANCE:
      return { balance: { balance: 1_000, changed_at: iso(now()) } satisfies SpamBalanceType };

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

    case TauriCommand.HISTORY_STATS: {
      const query = request.params as HistoryStatsQueryType;
      const since = Date.parse(query.since);
      const until = Date.parse(query.until);
      const inRange = journal.filter((event) => {
        const at = Date.parse(event.at);

        return (
          at >= since &&
          at <= until &&
          (!query.account_ids || query.account_ids.includes(event.account_id))
        );
      });
      const pointsEvents = inRange.filter((event) => event.kind === EventKind.POINTS_EARNED);
      const dropsEvents = inRange.filter((event) => event.kind === EventKind.DROP_CLAIMED);

      return {
        points_by_day: [],
        drops_by_category: [],
        top_streamers_by_points: [],
        points_total: pointsEvents.reduce((sum, event) => sum + (event.context.earned ?? 0), 0),
        drops_claimed_total: dropsEvents.length,
        minutes_watched_total: accounts.reduce((sum, a) => sum + a.stats.minutes_watched, 0),
        predictions_won_total: 0,
      } satisfies HistoryStatsResponseType;
    }

    case TauriCommand.HISTORY_CURVE:
      return {
        events: [],
        since: iso(now()),
        until: iso(now()),
      } satisfies HistoryCurveResponseType;

    case TauriCommand.BADGES:
      return { badges: badgesList } satisfies BadgesResponseType;

    case TauriCommand.CATALOG:
      return { campaigns: catalogCampaigns } satisfies CatalogResponseType;

    case TauriCommand.LOGS:
      return { lines: [] } satisfies LogsResponseType;

    case TauriCommand.LOGS_REPORT:
      return { report: "" };

    case TauriCommand.REQUESTS:
      return { requests: [] } satisfies RequestsResponseType;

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
