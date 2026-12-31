import { demoBetLoss, demoNewStrategy, demoStrategyResults } from "./demo-betting";
import { MilestoneKind } from "../bindings/MilestoneKind";
import { DEMO_FOLLOWED_CHANNELS, demoFollowSync } from "./demo-follow-sync";
import { PointsPause } from "../bindings/PointsPause";
import { PointsReason } from "../bindings/PointsReason";
import { StreakSave } from "../bindings/StreakSave";
import type { AccountSettingsPatchType } from "../bindings/AccountSettingsPatchType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignProgressType } from "../bindings/CampaignProgressType";
import type { CampaignType } from "../bindings/CampaignType";
import type { ChannelType } from "../bindings/ChannelType";
import type { DropProgressViewType } from "../bindings/DropProgressViewType";
import type { DropStateType } from "../bindings/DropStateType";
import type { EventCategory } from "../bindings/EventCategory";
import type { EventKind } from "../bindings/EventKind";
import { LiveUpdatesState } from "../bindings/LiveUpdatesState";
import { InstallKind } from "../bindings/InstallKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import { MinerKind } from "../bindings/MinerKind";
import { WatchSignals } from "../bindings/WatchSignals";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import { SlotPurposeKind } from "../bindings/SlotPurposeKind";
import { SlotsMode } from "../bindings/SlotsMode";
import type { SlotViewType } from "../bindings/SlotViewType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { StreamerViewType } from "../bindings/StreamerViewType";
import { VaultMode } from "../bindings/VaultMode";
import {
  DEMO_POINTS_LOOKS,
  DEMO_SUPPORT_CHANNEL,
  DEMO_SUPPORT_COST,
  DEMO_SUPPORT_CHANNEL_ID,
  demoChannel,
  demoNewStreamer,
  emptyAccountExtras,
} from "./demo-fixtures";
import { ExclusionList } from "../bindings/ExclusionList";
import { ExclusionSide } from "../bindings/ExclusionSide";
import type { LeftOutCampaignType } from "../bindings/LeftOutCampaignType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import { gameExcludedIn } from "../accounts/game-exclusion.utils";
import { campaignIgnored, excludedWords } from "../accounts/exclusions.utils";
import { demoOnlyExcluded, demoWatchable } from "./demo-channel-breaks";
import { CAMPAIGN_PAGE_SIDES } from "../../platform/exclusions";
import { REAL_BALANCE } from "./demo-accounts";
import { DEMO_REAL_CHANNELS, realChannelType } from "./demo-fixtures";
import { demoSteamView } from "./demo-steam";
import { demoCreatorCampaigns, demoCreatorQueue, demoCreatorReads } from "./demo-creators";
import { demoQuestCampaigns, demoQuestQueue, demoQuestsLeftOut } from "./demo-quests";
import { addJournalEvent } from "./demo-journal";
import {
  CORE_LIMITS,
  DAY_MS,
  HOUR_MS,
  type DemoAccountType,
  type DropProgressState,
  type PointsSlotType,
  type StaticStreamerType,
  demo,
  iso,
  minesDrop,
  now,
  streakBonusMinutes,
} from "./demo-state";
import { type FarmedCampaignType, scenarioCatalogView, scenarioRescues } from "./demo-scenarios";
import { demoAccountState } from "./demo-account-state";
import { SITE } from "../partners.constants";
import { farmsPoints } from "../accounts/farm-switches";

export const progressFor = (account: DemoAccountType, dropId: string): DropProgressState => {
  let state = account.progress.get(dropId);

  if (!state) {
    state = { minutes: 0, claimed: false };
    account.progress.set(dropId, state);
  }

  return state;
};

// ! A rich inventory also holds every 4th campaign fully claimed, over the past weeks: the
// Claimed tab then has rewards of several games and dates to sort.
const CLAIMED_CAMPAIGN_EVERY = 4;

const buildAccountProgress = (account: DemoAccountType): CampaignProgressType[] =>
  demo.catalogCampaigns.map((campaign, campaignIndex) => {
    const isFirst = campaignIndex === 0;
    const linked = account.waitingForLink && isFirst ? false : undefined;
    const inInventory = account.richInventory && isFirst;
    const claimedEarlier =
      account.richInventory &&
      campaignIndex % CLAIMED_CAMPAIGN_EVERY === CLAIMED_CAMPAIGN_EVERY - 1;

    return {
      id: campaign.id,
      linked,
      in_inventory: inInventory,
      drops: campaign.drops.map((drop, dropIndex): DropStateType => {
        const state = progressFor(account, drop.id);

        // ! Seeded once (`instanceId`/`claimed` stay put once set): a claimed drop when there are
        // enough of them, then a claimable one (the publisher link one included) and one in progress.
        if (isFirst && (account.richInventory || account.waitingForLink)) {
          const step =
            account.richInventory && campaign.drops.length > 2 ? dropIndex : dropIndex + 1;

          if (step === 0 && !state.claimed) {
            state.claimed = true;
            state.minutes = drop.required_minutes;
            state.claimedAt = now() - 2 * HOUR_MS;
            state.periodsDone = drop.repeat ? drop.repeat.times : 1;
            account.stats.drops_claimed += 1;
          } else if (step === 1 && !state.claimed && !state.instanceId) {
            state.instanceId = `demo-instance-${account.id}-${drop.id}`;
            state.minutes = drop.required_minutes;
          } else if (account.richInventory && step === 2 && state.minutes === 0) {
            state.minutes = Math.max(1, Math.floor(drop.required_minutes / 2));
          }
        } else if (claimedEarlier && !state.claimed) {
          state.claimed = true;
          state.minutes = drop.required_minutes;
          state.claimedAt = now() - (campaignIndex * DAY_MS) / 2 - dropIndex * 3 * HOUR_MS;
          state.periodsDone = drop.repeat ? drop.repeat.times : 1;
          account.stats.drops_claimed += 1;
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

// ! The exclusion of the account's that leaves a campaign of the catalogue out, looked for in the
// core's order: the campaign ignored, its game, a word of its names, then its channels.
const exclusionsOf = (
  account: DemoAccountType,
): ((campaign: CampaignType) => ExclusionList | null) => {
  const { exclusions } = account.settings;
  const words = excludedWords(exclusions, CAMPAIGN_PAGE_SIDES).map((word) => word.toLowerCase());

  return (campaign) => {
    if (campaignIgnored(exclusions, campaign.id)) {
      return ExclusionList.IGNORED;
    }

    if (campaign.categories.some((category) => gameExcludedIn(account.settings, category))) {
      return ExclusionList.CATEGORY;
    }

    const names = [campaign.name, ...campaign.drops.map((drop) => drop.name)].map((name) =>
      name.toLowerCase(),
    );

    if (words.some((word) => names.some((name) => name.includes(word)))) {
      return ExclusionList.WORD;
    }

    return demoOnlyExcluded(
      account,
      campaign.allowed_channels.map(({ login }) => login),
    )
      ? ExclusionList.CHANNEL
      : null;
  };
};

const minedCampaigns = (account: DemoAccountType): CampaignType[] => {
  const exclusionOf = exclusionsOf(account);

  return demo.catalogCampaigns.filter((campaign) => exclusionOf(campaign) === null);
};

// ! Each one after every queued campaign the catalogue lists before it, as the core places them.
const leftOutFor = (account: DemoAccountType, queue: QueueItemType[]): LeftOutCampaignType[] => {
  const exclusionOf = exclusionsOf(account);
  const places = new Map(queue.map((item, index) => [item.campaign_id, index + 1]));
  let position = 0;

  return demo.catalogCampaigns.flatMap((campaign) => {
    const list = exclusionOf(campaign);

    position = Math.max(position, places.get(campaign.id) ?? 0);

    return list === null
      ? []
      : [
          {
            campaign_id: campaign.id,
            reason: list === ExclusionList.IGNORED ? LeftOutReason.IGNORED : LeftOutReason.FILTERED,
            excluded_by: { list, side: ExclusionSide.DROPS },
            position,
          },
        ];
  });
};

// ! Skips a drop Twitch already granted (`instanceId` set): it stops progressing and waits to be
// claimed, exactly like a real account with auto-claim off.
export const firstUnclaimedDrop = (
  account: DemoAccountType,
): { campaign: CampaignType; dropId: string } | null => {
  for (const campaign of minedCampaigns(account)) {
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

// ! The campaign the account farms now, as the scenario that rescues it reads it.
export const farmedCampaign = (account: DemoAccountType): FarmedCampaignType | null => {
  const campaign = firstUnclaimedDrop(account)?.campaign;

  return campaign
    ? { campaign, remainingMinutes: campaignRemainingMinutes(account, campaign) }
    : null;
};

// ! The rescued campaign is of a lower row than the ones it passes.
const rescuedReason = (rescued: boolean): QueueReason =>
  rescued ? QueueReason.LINKED : QueueReason.PRIORITY_CATEGORIES;

// ! The account's own queue (`account.queue` on the snapshot, never left `[]`): every live
// campaign, the one this account is actually mining first (same pick as `dropSlot`, so the
// "Mining order" panel and the home page always agree), the rest queued behind it. A sitewide
// campaign with no live channel right now blocks on `NO_LIVE_CHANNEL`; any other queued one
// blocks on `ONE_CAMPAIGN_AT_A_TIME`, Twitch's own real limit (the account overview already
// states it).
const queueFor = (account: DemoAccountType): QueueItemType[] => {
  const campaigns = minedCampaigns(account);

  if (!account.mining || campaigns.length === 0) {
    return [];
  }

  const mining = firstUnclaimedDrop(account)?.campaign ?? null;
  const priorityIds = new Set(
    account.settings.farm.priority_categories.map((category) => category.id),
  );

  const ordered = mining
    ? [mining, ...campaigns.filter((campaign) => campaign.id !== mining.id)]
    : campaigns;
  const streakBonus = streakBonusMinutes(account);
  const rescues = scenarioRescues(account);

  const items = ordered.map((campaign): QueueItemType => {
    const noLiveChannel = campaign.sitewide && campaign.live_channels.length === 0;
    const onlyExcluded = demoOnlyExcluded(
      account,
      campaign.live_channels.map(({ login }) => login),
    );
    const first = campaign.id === mining?.id;

    return {
      campaign_id: campaign.id,
      name: campaign.name,
      category: campaign.category,
      reason: rescues
        ? rescuedReason(first)
        : priorityIds.has(campaign.category.id)
          ? QueueReason.PRIORITY_CATEGORIES
          : QueueReason.ORDERED,
      rescued: (rescues && first) || undefined,
      followed_channel: (account.settings.drops.followed_first && first) || undefined,
      live_channels: campaign.live_channels.length,
      remaining_minutes: campaignRemainingMinutes(account, campaign),
      ends_at: campaign.ends_at,
      linked: null,
      blocked: first
        ? streakBonus === undefined
          ? undefined
          : QueueBlock.SINGLE_POINTS_PRIORITY
        : noLiveChannel
          ? QueueBlock.NO_LIVE_CHANNEL
          : onlyExcluded
            ? QueueBlock.EXCLUDED_CHANNELS
            : rescues
              ? QueueBlock.RESCUE_FIRST
              : QueueBlock.ONE_CAMPAIGN_AT_A_TIME,
      streak_bonus_finish_in: first ? streakBonus : undefined,
    };
  });
  const prioritized = items.findLastIndex(
    ({ reason }) => reason === QueueReason.PRIORITY_CATEGORIES,
  );

  return items.toSpliced(
    Math.max(prioritized + 1, 1),
    0,
    ...demoQuestQueue(account),
    ...demoCreatorQueue(account),
  );
};

// ! The channel the demo watches a campaign on: its Drops slot shows it, and every event told
// about the campaign names it, as the core does once the slot moved on.
const campaignChannels = (account: DemoAccountType, campaign: CampaignType) =>
  [
    ...(campaign.allowed_channels.length > 0
      ? campaign.allowed_channels
      : (demo.liveChannelsByCampaignId.get(campaign.id) ?? [])),
  ].filter((channel) => demoWatchable(account, channel));

const campaignChannel = (account: DemoAccountType, campaign: CampaignType) =>
  campaignChannels(account, campaign).at(0) ??
  demoChannel(`demo-${account.id}-channel`, `${account.login}stream`);

export const dropSlot = (account: DemoAccountType): SlotViewType | null => {
  if (!minesDrop(account)) {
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

  const ref = campaignChannel(account, active.campaign);
  const channel: ChannelType = {
    id: ref.id,
    login: ref.login,
    display_name: ref.display_name,
    avatar_url: active.campaign.live_channels.find((live) => live.login === ref.login)?.avatar_url,
    live: true,
    drops_enabled: true,
    category: active.campaign.category,
    viewers: 100 + (demo.eventSeq % 900),
  };
  const state = progressFor(account, active.dropId);
  const dropView: DropProgressViewType = {
    campaign_id: active.campaign.id,
    campaign_name: active.campaign.name,
    category: active.campaign.category.name,
    drop_id: drop.id,
    drop_name: drop.name,
    current_minutes: state.minutes,
    required_minutes: drop.required_minutes,
    image_url: active.campaign.image_url,
  };

  return {
    channel,
    purpose: { kind: "DROP", campaign_id: active.campaign.id, drop_id: drop.id },
    signals: WatchSignals.FULL,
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
    replaceable: campaignChannels(account, active.campaign).length > 1,
  };
};

// ! A channel points goal of the user's not reached yet, as the core counts one under way.
const goalPending = (account: DemoAccountType, login: string, balance: number): boolean =>
  account.settings.channel_points.streamers.some(
    (streamer) =>
      streamer.login === login &&
      streamer.milestones.some(
        (milestone) => milestone.kind === MilestoneKind.POINTS && balance < milestone.value,
      ),
  );

const pointsBalance = (account: DemoAccountType, login: string): number =>
  (REAL_BALANCE[login] ?? 0) + account.stats.points_earned;

const watchReason = (account: DemoAccountType, slot: PointsSlotType): PointsReason => {
  const { login } = slot.channel;

  return account.settings.channel_points.goal_priority &&
    goalPending(account, login, pointsBalance(account, login))
    ? PointsReason.GOAL
    : slot.reason === PointsReason.LIST_ORDER && account.settings.channel_points.balance_priority
      ? PointsReason.BALANCE
      : slot.reason;
};

const listedStreamer = (
  account: DemoAccountType,
  login: string,
): StreamerSettingsType | undefined =>
  account.settings.channel_points.streamers.find((streamer) => streamer.login === login);

// ! In the demo, a live channel not watched had its streak's turn on this stream already.
const streakSettled = (streamer: StreamerSettingsType | undefined): boolean =>
  streamer?.enabled === true && streamer.watch_streak && streamer.streak_only;

// ! The channels the account can watch for points now, the ones it watches first.
const pointsChannels = (account: DemoAccountType): PointsSlotType[] =>
  [
    ...account.pointsSlots,
    ...account.staticStreamers
      .filter(
        ({ channel, paused }) =>
          channel.live &&
          paused === undefined &&
          !streakSettled(listedStreamer(account, channel.login)),
      )
      .map(({ channel }) => ({ channel, reason: PointsReason.LIST_ORDER })),
  ].filter(({ channel }) => demoWatchable(account, channel));

// ! Like the core's `AccountSettings::slots`/`beside_drop`: a single channel never splits, two
// does only with `TWO_POINTS_CHANNELS`.
const slotsModeCapacity = (account: DemoAccountType): { count: number; beside: boolean } =>
  account.settings.slots_mode === SlotsMode.SINGLE_CHANNEL
    ? { count: 1, beside: false }
    : { count: 2, beside: account.settings.slots_mode === SlotsMode.TWO_POINTS_CHANNELS };

// ! As the miner does: beside a Drop, points channels get the beacon alone; with 2 of them,
// the Drop gets its video alone.
const splitsDrop = (account: DemoAccountType): boolean => {
  const { count, beside } = slotsModeCapacity(account);

  return beside && count > 1 && pointsChannels(account).length >= count;
};

// ! A free place goes to the next live channel of the list, as in the core.
const watchedForPoints = (account: DemoAccountType): PointsSlotType[] => {
  if (!farmsPoints(account.settings)) {
    return [];
  }

  const { count } = slotsModeCapacity(account);
  const places = !dropSlot(account) || splitsDrop(account) ? count : count - 1;

  return pointsChannels(account).slice(0, places);
};

const pointsSlotView = (account: DemoAccountType, slot: PointsSlotType): SlotViewType => ({
  channel: slot.channel,
  purpose: { kind: "POINTS", reason: watchReason(account, slot) },
  signals: WatchSignals.FULL,
  miner: MinerKind.POINTS,
  since: account.watchSince,
  segments_requested: 1,
  points: {
    balance: pointsBalance(account, slot.channel.login),
    enabled: true,
    earned_session: account.stats.points_earned,
    subscribed: slot.channel.login === "kaicenat",
    look: DEMO_POINTS_LOOKS[slot.channel.login],
  },
  replaceable: pointsChannels(account).length > watchedForPoints(account).length,
});

const slotsFor = (account: DemoAccountType): SlotViewType[] => {
  if (!account.mining) {
    return [];
  }

  const drop = dropSlot(account);
  const points = watchedForPoints(account).map((slot) => pointsSlotView(account, slot));

  if (!drop) {
    return points;
  }

  return [
    { ...drop, signals: splitsDrop(account) ? WatchSignals.VIDEO_ONLY : WatchSignals.FULL },
    ...points.map((view) => ({ ...view, signals: WatchSignals.BEACON_ONLY })),
  ];
};

const streamersFor = (account: DemoAccountType): StreamerViewType[] => {
  if (!account.mining) {
    return [];
  }

  const watching = watchedForPoints(account).map((slot): StreamerViewType => ({
    login: slot.channel.login,
    channel: slot.channel,
    points: {
      balance: pointsBalance(account, slot.channel.login),
      enabled: true,
      earned_session: account.stats.points_earned,
      subscribed: slot.channel.login === "kaicenat",
      look: DEMO_POINTS_LOOKS[slot.channel.login],
    },
    watching: true,
    streak_at_risk: false,
    goal_pending: false,
    milestones_reached: [],
    live_updates: true,
  }));

  const watchingLogins = new Set(watching.map((view) => view.login));
  // ! A paused channel streams the category of another campaign than the mined one.
  const mined = firstUnclaimedDrop(account)?.campaign.id;
  const otherCategory = demo.catalogCampaigns.find((campaign) => campaign.id !== mined)?.category;
  const left = account.pointsSlots.map(({ channel }): StaticStreamerType => ({
    channel,
    balance: pointsBalance(account, channel.login),
  }));
  const last = [...left, ...account.staticStreamers]
    .filter((entry) => !watchingLogins.has(entry.channel.login))
    .map((entry): StreamerViewType => ({
      login: entry.channel.login,
      channel:
        entry.paused && otherCategory
          ? { ...entry.channel, category: otherCategory }
          : entry.channel,
      points: {
        balance: entry.balance,
        enabled: true,
        earned_session: 0,
        streak: entry.streak,
        subscribed: entry.subscribed ?? false,
        look: DEMO_POINTS_LOOKS[entry.channel.login],
      },
      watching: false,
      streak_at_risk: entry.streakAtRisk ?? false,
      streak_save: entry.streakSave,
      paused: entry.paused,
      goal_pending: false,
      milestones_reached: [],
      live_updates: true,
    }));

  // ! Its balance there, known whether it is turned on or not: its row shows the way to the
  // premium reward.
  const support: StreamerViewType = {
    login: DEMO_SUPPORT_CHANNEL,
    points: {
      balance: (REAL_BALANCE[DEMO_SUPPORT_CHANNEL] ?? 0) - (account.supportSpent ?? 0),
      enabled: account.settings.channel_points.streamers.some(
        (streamer) => streamer.login === DEMO_SUPPORT_CHANNEL && streamer.enabled,
      ),
      earned_session: 0,
      subscribed: false,
    },
    watching: false,
    streak_at_risk: false,
    goal_pending: false,
    milestones_reached: [],
    live_updates: false,
  };

  const known = new Set([...watchingLogins, ...last.map((view) => view.login), support.login]);
  // ! The rest of the list: like the core, every channel of it has its own view.
  const others = [
    ...DEMO_FOLLOWED_CHANNELS.map((channel) => ({ ...channel, drops_enabled: false })),
    ...DEMO_REAL_CHANNELS.map((channel) => realChannelType(channel, { live: false })),
  ].filter(
    ({ login }) =>
      !known.has(login) &&
      account.settings.channel_points.streamers.some((streamer) => streamer.login === login),
  );
  const unwatched = others.map((channel): StreamerViewType => ({
    login: channel.login,
    channel,
    points: {
      balance: REAL_BALANCE[channel.login] ?? 0,
      enabled: true,
      earned_session: 0,
      subscribed: false,
    },
    watching: false,
    streak_at_risk: false,
    goal_pending: false,
    milestones_reached: [],
    live_updates: true,
  }));

  return [...watching, ...last, ...unwatched, support].map((view) => {
    const listed = listedStreamer(account, view.login);
    const settled = streakSettled(listed) && view.channel?.live === true && !view.watching;

    return {
      ...view,
      paused: view.paused ?? (settled ? PointsPause.STREAK_ONLY : undefined),
      streak_save:
        view.streak_save && listed && !(listed.watch_streak && listed.save_streak)
          ? StreakSave.OFF
          : view.streak_save,
      goal_pending: goalPending(account, view.login, view.points.balance),
      bet_loss: demoBetLoss(account.id, account.settings.channel_points, view.login),
    };
  });
};

// ! Like the core: beside a Drop, the points channels Twitch credits come on top of the Drop's; the
// channels asking for live updates are the watched ones, then the list's turned on.
const slotsAndCapacity = (
  account: DemoAccountType,
): Pick<
  AccountSnapshotType,
  "slots" | "capacity" | "live_update_channels" | "live_updated_channels" | "live_updates_state"
> => {
  const slots = slotsFor(account);
  const { count, beside: besideOn } = slotsModeCapacity(account);
  const beside =
    besideOn && count > 1 && slots.some((slot) => slot.purpose.kind === SlotPurposeKind.DROP);
  const asking = new Set([
    ...slots.map((slot) => slot.channel.login),
    ...account.settings.channel_points.streamers
      .filter((streamer) => streamer.enabled)
      .map((streamer) => streamer.login),
  ]);

  return {
    slots,
    capacity: beside ? count + 1 : count,
    live_update_channels: asking.size,
    live_updated_channels: asking.size,
    live_updates_state: LiveUpdatesState.ON,
  };
};

const buildAccountSnapshot = (account: DemoAccountType): AccountSnapshotType => {
  const queue = queueFor(account);

  return {
    id: account.id,
    login: account.login,
    display_name: account.display_name,
    nickname: account.nickname,
    chosen_avatar: account.chosen_avatar,
    source: account.source,
    avatar_url: account.avatar_url,
    settings: account.settings,
    status: account.status,
    problem: account.problem,
    failing_read: account.failing_read,
    state: demoAccountState(account),
    ...slotsAndCapacity(account),
    queue,
    streamers: streamersFor(account),
    progress: buildAccountProgress(account),
    stats: account.stats,
    updated_at: iso(now()),
    badges_read_at: iso(account.inventoryReadAt),
    ...demoCreatorReads(account),
    inventory_read_at: iso(account.inventoryReadAt),
    drops_held: account.drops_held,
    ...emptyAccountExtras,
    left_out: [...leftOutFor(account, queue), ...demoQuestsLeftOut(account, queue)],
    other_campaigns: [...demoCreatorCampaigns(account), ...demoQuestCampaigns(account)],
    farm_rows_set_aside: account.rowsSetAside ?? [],
    follow_sync: demoFollowSync(account.id),
    strategy_results: demoStrategyResults(account.settings.channel_points),
    duplicate_elsewhere: account.duplicate_elsewhere ?? false,
    drop_dates: Object.fromEntries(
      [...account.progress].flatMap(([dropId, state]) =>
        state.claimed && state.claimedAt !== undefined ? [[dropId, iso(state.claimedAt)]] : [],
      ),
    ),
    quests: demo.questsList,
    spam_channels: account.spam_channels,
    owned_badges: account.owned_badges,
    daily_watches: account.daily_watches,
  };
};

// ! A copy, as a server's own snapshots are: the demo goes on changing its objects in place, and
// the dashboard compares each snapshot with the one before (`snapshot-share.ts`).
export const buildSnapshot = (): SnapshotType =>
  structuredClone<SnapshotType>({
    version: `${__APP_VERSION__} · demo`,
    install_kind: InstallKind.SERVER,
    star_prompt: demo.starPrompt,
    accounts: demo.accounts.map(buildAccountSnapshot),
    catalog: scenarioCatalogView(demo.catalogMeta),
    badges: demo.badgesMeta,
    settings: demo.globalSettings,
    history_retention_days: 90,
    quiet_window_active: demo.globalSettings.quiet_window.enabled,
    vault: { mode: VaultMode.KEY_FILE, unlocked: demo.vaultUnlocked },
    recent_events: demo.journal.slice(0, 20),
    login: demo.login ?? undefined,
    import: demo.pendingImport ?? undefined,
    limits: CORE_LIMITS,
    support_channel: DEMO_SUPPORT_CHANNEL,
    support_channel_id: DEMO_SUPPORT_CHANNEL_ID,
    support_reward: { title: "7 days of Premium", cost: DEMO_SUPPORT_COST, days: 7, servers: 3 },
    steam: demoSteamView(demo.steamLinks),
    import_default_patch: { proxy: "" } satisfies AccountSettingsPatchType,
    new_streamer: demoNewStreamer,
    new_strategy: demoNewStrategy,
    site_account: demo.site_account,
    site_url: SITE.url,
  });

export const push = (): void => demo.listeners?.onSnapshot(buildSnapshot());

export const emit = (
  accountId: string,
  accountLogin: string,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: MinerEventType["context"] = {},
): void => {
  const account = demo.accounts.find((candidate) => candidate.id === accountId);
  const campaign = context.channel
    ? undefined
    : demo.catalogCampaigns.find((candidate) => candidate.id === context.campaign_id);
  const channel = account && campaign ? campaignChannel(account, campaign) : undefined;
  const drop = campaign?.drops.find((candidate) => candidate.id === context.drop_id);
  // ! As the core fills an event about a Drop: its name and its reward's picture.
  const dropContext = drop ? { drop_name: drop.name, reward: drop.benefits.at(0)?.image_url } : {};
  const event = addJournalEvent(
    accountId,
    accountLogin,
    kind,
    category,
    title,
    channel
      ? { channel: channel.login, channel_name: channel.display_name, ...dropContext, ...context }
      : { ...dropContext, ...context },
  );

  demo.listeners?.onEvent(event);
};
