import { demoBetting, demoTrying } from "./demo-betting";
import { AccountSource } from "../bindings/AccountSource";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { AccountStatus } from "../bindings/AccountStatus";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { CampaignType } from "../bindings/CampaignType";
import { ChatPresence } from "../bindings/ChatPresence";
import { PointsReason } from "../bindings/PointsReason";
import { SlotsMode } from "../bindings/SlotsMode";
import { StreakSave } from "../bindings/StreakSave";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import {
  DEMO_ACCOUNT_CHANNELS,
  DEMO_REAL_CHANNELS,
  DEMO_SUPPORT_CHANNEL,
  defaultAccountSettings,
  demoSpamReward,
  realChannelType,
  type RealChannelType,
  demoNewStreamer,
} from "./demo-fixtures";
import { demoAvatar } from "./demo-avatar";
import { DEMO_STEAM_CHOSEN } from "./demo-steam";
import { readDemoUser } from "./demo-user";
import { MINUTE_MS } from "../time/time.constants";
import { push } from "./demo-snapshot";
import {
  DAY_MS,
  type DemoAccountType,
  HOUR_MS,
  type PointsSlotType,
  type StaticStreamerType,
  demo,
  iso,
  now,
} from "./demo-state";

export const usedLogins = new Set<string>();

export type DemoAccountChannelType = { login: string; displayName: string; avatarUrl: string };

// ! Past the invented accounts, a numbered name; each one's picture drawn from its login.
export const nextAccountChannel = (): DemoAccountChannelType => {
  const free = DEMO_ACCOUNT_CHANNELS.find((channel) => !usedLogins.has(channel.login));
  const channel = free ?? {
    login: `${DEMO_ACCOUNT_CHANNELS[0].login}${usedLogins.size}`,
    displayName: `${DEMO_ACCOUNT_CHANNELS[0].displayName}${usedLogins.size}`,
  };

  usedLogins.add(channel.login);

  return { ...channel, avatarUrl: demoAvatar(channel.login) };
};

// ! "Last known" numbers next to a real channel: never ticked unless the channel is one of an
// account's actively watched slots (`pointsSlots`), which tick from the account's own counter.
export const REAL_BALANCE: Record<string, number> = {
  kaicenat: 12_540,
  laerezh: 6_730,
  encoore: 48_210,
  counfouzz: 3_120,
  redkhey: 2_250,
  stableronaldo: 21_004,
  [DEMO_SUPPORT_CHANNEL]: 34_210,
  olga: 0,
};

export const realChannel = (login_: string): RealChannelType =>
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

// ! Watched for their watch streak only, as a long list is best used.
const STREAK_ONLY_LOGINS: ReadonlySet<string> = new Set(["kaicenat"]);

// ! `betsOn`: the channels whose predictions it plays; `triesOn`: those it tries virtual strategies on. Like the core, DropsAlerts closes every
// list, off unless the account `supports` it.
const configuredStreamers = (
  watchingLogins: readonly string[],
  betsOn: readonly string[] = [],
  triesOn: readonly string[] = [],
  supports = false,
): StreamerSettingsType[] =>
  [
    ...watchingLogins,
    ...DEMO_REAL_CHANNELS.map((channel) => channel.login).filter(
      (login_) => !watchingLogins.includes(login_),
    ),
    DEMO_SUPPORT_CHANNEL,
  ].map((login_) => ({
    login: login_,
    enabled: login_ !== DEMO_SUPPORT_CHANNEL || supports,
    claim_bonus: true,
    follow_raids: false,
    claim_moments: true,
    watch_streak: true,
    save_streak: true,
    streak_only: STREAK_ONLY_LOGINS.has(login_),
    community_goals: true,
    chat: ChatPresence.NEVER,
    ...(betsOn.includes(login_)
      ? demoBetting(demoNewStreamer.predictions)
      : { predictions: demoNewStreamer.predictions, virtual_strategies: [] }),
    ...(triesOn.includes(login_) ? demoTrying(demoNewStreamer.predictions) : {}),
    milestones: [],
  }));

type DemoAccountOptionsType = {
  status?: AccountStatus;
  problem?: AccountSnapshotType["problem"];
  dropsHeld?: number;
  pausedUntil?: string;
  // ! Off: « Farm Drops » and « Farmer les badges » both off.
  campaigns?: boolean;
  // ! On: « Farm creator badges », off by default, as the core has it.
  creatorBadges?: boolean;
  // ! Off: « Farm channel points ».
  points?: boolean;
  autoClaim?: boolean;
  pointsLogins?: readonly string[];
  staticStreamers?: StaticStreamerType[];
  spamLogins?: readonly string[];
  richInventory?: boolean;
  waitingForLink?: boolean;
  journalRich?: boolean;
  predictionHistory?: boolean;
  // ! Channels it bets on; none by default.
  betsOn?: readonly string[];
  triesOn?: readonly string[];
  // ! DropsAlerts turned on in its list; off by default, as the core offers it.
  supports?: boolean;
  dailyWatches?: AccountSnapshotType["daily_watches"];
  // ! The Steam accounts it takes; none by default, as a new account.
  steamLinks?: readonly string[];
  // ! That many of the catalogue's global badges already earned: its badge collection.
  ownedBadges?: number;
  slotsMode?: SlotsMode;
  // ! A streak bonus pending on its first points channel, for that many minutes from the load.
  streakBonusMinutes?: number;
};

const RECAP_URL = "https://www.twitch.tv/annual-recap";

const recapBadge = (setId: string, title: string, image: string) => ({
  set_id: setId,
  version: "1",
  title,
  image_url: `https://static-cdn.jtvnw.net/badges/v1/${image}/3`,
});

const SILVER_RECAP = recapBadge(
  "silver-recap",
  "Silver Recap",
  "1e7369dc-890d-4ca2-9462-5124c81ff1b3",
);
const PURPLE_RECAP = recapBadge(
  "purple-recap",
  "Purple Recap",
  "dd99dfc1-45c1-4c38-a327-8e2986476b44",
);
const GOLD_RECAP = recapBadge("gold-recap", "Gold Recap", "0256bae9-c609-46e6-ae1e-3ff95e98b63d");

// ! The Twitch Recap's daily watches: with Silver, Purple counts its days; without it, both wait.
const recapWatches = (silverOwned: boolean): AccountSnapshotType["daily_watches"] => [
  {
    badge: PURPLE_RECAP,
    evolution: { from: SILVER_RECAP, owned: silverOwned },
    required_minutes: 20,
    days: 2,
    days_done: silverOwned ? 1 : 0,
    current_minutes: silverOwned ? 12 : 0,
    ends_at: "2027-01-08T14:00:00Z",
    unlock_url: silverOwned ? undefined : RECAP_URL,
  },
  {
    badge: GOLD_RECAP,
    evolution: { from: PURPLE_RECAP, owned: false },
    required_minutes: 20,
    days: 2,
    days_done: 0,
    current_minutes: 0,
    ends_at: "2027-01-08T14:00:00Z",
  },
];

// ! One game can carry several campaigns (two Drops reward tiers, a points drop and a sitewide
// one…): a game already picked never shows twice in "Priority categories" (a `SortableList`
// keyed by game id, which a duplicate crashes).
export const topPriorityCategories = (
  campaigns: readonly CampaignType[],
): { id: string; name: string; box_art_url: string | undefined }[] => {
  const seen = new Set<string>();
  const categories: { id: string; name: string; box_art_url: string | undefined }[] = [];

  for (const campaign of campaigns) {
    if (seen.has(campaign.category.id)) {
      continue;
    }

    seen.add(campaign.category.id);
    categories.push({
      id: campaign.category.id,
      name: campaign.category.name,
      box_art_url: campaign.category.box_art_url,
    });

    if (categories.length === 2) {
      break;
    }
  }

  return categories;
};

export const newAccount = (
  status: AccountStatus,
  options: DemoAccountOptionsType = {},
): DemoAccountType => {
  const channel = nextAccountChannel();
  const login_ = channel.login;
  const pointsLogins = options.pointsLogins ?? [];
  const priorityCategories = topPriorityCategories(demo.catalogCampaigns);
  const defaults = defaultAccountSettings({
    campaigns: options.campaigns ?? true,
    creatorBadges: options.creatorBadges ?? false,
    points: options.points ?? true,
    autoClaim: options.autoClaim ?? true,
    priorityCategories,
    streamers: configuredStreamers(pointsLogins, options.betsOn, options.triesOn, options.supports),
  });

  return {
    id: `demo-${login_}`,
    login: login_,
    display_name: channel.displayName,
    avatar_url: channel.avatarUrl,
    source: AccountSource.DEVICE_CODE,
    settings: {
      ...defaults,
      slots_mode: options.slotsMode ?? defaults.slots_mode,
      enabled: status !== AccountStatus.PAUSED,
      paused_until: options.pausedUntil,
      steam_links: [...(options.steamLinks ?? [])],
      farm: {
        ...defaults.farm,
        campaign_order: demo.catalogCampaigns.map((campaign) => campaign.id),
      },
      channel_points: {
        ...defaults.channel_points,
        prediction_history: options.predictionHistory ?? false,
      },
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
    owned_badges: demo.badgesList.slice(0, options.ownedBadges ?? 0).map((badge) => ({
      set_id: badge.set_id,
      version: badge.version_id,
      title: badge.title,
      image_url: badge.image_url,
    })),
    daily_watches: options.dailyWatches ?? [],
    drops_held: options.dropsHeld,
    mining: status === AccountStatus.MINING,
    progress: new Map(),
    watchSince: iso(now()),
    inventoryReadAt: now(),
    streakBonusUntil:
      options.streakBonusMinutes === undefined
        ? undefined
        : now() + options.streakBonusMinutes * MINUTE_MS,
    pointsSlots: pointsLogins.map((pointsLogin, index) =>
      pointsSlot(
        pointsLogin,
        index === 0 && options.streakBonusMinutes !== undefined
          ? PointsReason.STREAK_BONUS
          : undefined,
      ),
    ),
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

// ! A window that already started an hour ago and runs four more (`demo-fixtures.ts`): it is
// active right now, and the two accounts built around it reflect that.
const quietWindowEndsAt = (): string => {
  const window = demo.globalSettings.quiet_window;
  const start = new Date(now());

  start.setHours(0, window.end_minutes, 0, 0);

  const end = start.getTime();

  return iso(end > now() ? end : end + DAY_MS);
};

demo.accounts = [
  // ! Mining Drops and points: her own drop, and `olga` watched for points alongside it. The one
  // account that farms its channels' own badges.
  newAccount(AccountStatus.MINING, {
    autoClaim: false,
    creatorBadges: true,
    pointsLogins: ["olga"],
    staticStreamers: [
      staticStreamer("kaicenat", { subscribed: true, streak: { count: 14, missed_streams: 0 } }),
      staticStreamer("laerezh", { streak: { count: 5, missed_streams: 1 } }),
      staticStreamer("stableronaldo"),
    ],
    spamLogins: ["kaicenat", "encoore", "redkhey"],
    richInventory: true,
    journalRich: true,
    predictionHistory: true,
    dailyWatches: recapWatches(true),
    ownedBadges: 6,
    steamLinks: DEMO_STEAM_CHOSEN,
  }),
  // ! Channel points alone (every campaign switch off): Twitch's own two-channel limit, both
  // watched for points, and DropsAlerts on, last of its list, for when neither is live.
  newAccount(AccountStatus.MINING, {
    campaigns: false,
    pointsLogins: ["encoore", "counfouzz"],
    supports: true,
    staticStreamers: [
      staticStreamer("stableronaldo", {
        streakAtRisk: true,
        streakSave: StreakSave.WAITING_PLACE,
        streak: { count: 2, missed_streams: 1, expires_at: iso(now() + 2 * HOUR_MS) },
      }),
      staticStreamer("kaicenat", { subscribed: true }),
    ],
    spamLogins: ["encoore", "counfouzz"],
    predictionHistory: true,
    dailyWatches: recapWatches(false),
  }),
  // ! Simply paused: the account's own switch, "until I resume".
  newAccount(AccountStatus.PAUSED),
  // ! On the daily schedule, the quiet window already running: paused until it ends. Its
  // « Farm channel points » is off: it will farm Drops and badges alone.
  newAccount(AccountStatus.PAUSED, { pausedUntil: quietWindowEndsAt(), points: false }),
  // ! On the same schedule, still running: the window has not reached it yet. One channel at a
  // time, its streak bonus on `kaicenat` keeps that one slot before its Drop takes it.
  newAccount(AccountStatus.MINING, {
    pointsLogins: ["kaicenat"],
    slotsMode: SlotsMode.SINGLE_CHANNEL,
    streakBonusMinutes: 25,
  }),
  // ! Sign-in required: the session Twitch ended needs a fresh code.
  newAccount(AccountStatus.LOGIN_REQUIRED, ErrorApiMessage.SESSION_EXPIRED as never),
  // ! A claimable drop waiting on this account's own publisher link, never granted by Twitch.
  newAccount(AccountStatus.MINING, {
    autoClaim: false,
    pointsLogins: ["redkhey"],
    staticStreamers: [staticStreamer("olga")],
    waitingForLink: true,
    journalRich: true,
    predictionHistory: true,
  }),
  // ! Twitch is holding some of her claims back (`drops_held`). She bets on `laerezh` with her
  // prediction history off: Statistics warns that her predictions are not kept.
  newAccount(AccountStatus.MINING, {
    dropsHeld: 2,
    pointsLogins: ["laerezh"],
    betsOn: ["laerezh"],
    triesOn: ["encoore"],
    journalRich: true,
  }),
];

demo.accounts[5].problem = ErrorApiMessage.SESSION_EXPIRED;
demo.accounts[5].status = AccountStatus.LOGIN_REQUIRED;

// ! The signed-in visitor, if any (`demo-user.ts`): takes over the first (mining) account's name
// and avatar only, same-origin, in the browser; the invented accounts otherwise.
void readDemoUser().then((user) => {
  if (user) {
    demo.accounts[0].display_name = user.displayName;
    demo.accounts[0].avatar_url = user.avatarUrl;
    push();
  }
});
