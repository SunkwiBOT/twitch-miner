import { AccountStatus } from "../bindings/AccountStatus";
import { BetResult } from "../bindings/BetResult";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { FarmRowKind } from "../bindings/FarmRowKind";
import { MinerKind } from "../bindings/MinerKind";
import { Notice } from "../bindings/Notice";
import { PredictionSkip } from "../bindings/PredictionSkip";
import type { MinerEventType } from "../bindings/MinerEventType";
import { PointsReason } from "../bindings/PointsReason";
import { StreakSave } from "../bindings/StreakSave";
import { TwitchPointsReason } from "../events/events.constants";
import { MINUTE_MS } from "../time/time.constants";
import { REAL_BALANCE } from "./demo-accounts";
import { demoCreatorCampaigns } from "./demo-creators";
import { DEMO_REAL_CHANNELS, demoJournalEvent, type RealChannelType } from "./demo-fixtures";
import { DAY_MS, HOUR_MS, JOURNAL_CAP, demo, iso, now, type DemoAccountType } from "./demo-state";

export const addJournalEvent = (
  accountId: string,
  accountLogin: string,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: MinerEventType["context"] = {},
): MinerEventType => {
  const event = demoJournalEvent(
    demo.eventSeq,
    iso(now()),
    accountId,
    accountLogin,
    kind,
    category,
    title,
    context,
  );

  demo.eventSeq += 1;
  demo.journal = [event, ...demo.journal].slice(0, JOURNAL_CAP);

  return event;
};

// ! The game a demo channel streams: one of the catalogue's, the same at every load.
const channelGame = (login: string): MinerEventType["context"] => {
  const { category } =
    demo.catalogCampaigns[(login.length + login.charCodeAt(0)) % demo.catalogCampaigns.length];

  return { category: category.name, category_slug: category.slug, art: category.box_art_url };
};

// ! Rich, multi-day Journal and Statistics: generated once, from the accounts already built above,
// so both pages always agree (the Journal's own entries are exactly what Statistics aggregates).
const JOURNAL_SPAN_DAYS = 92;
const EVENTS_PER_DAY = 3;

const seedCycle: readonly {
  kind: EventKind;
  category: EventCategory;
}[] = [
  { kind: EventKind.WATCH_STARTED, category: EventCategory.DROPS },
  { kind: EventKind.DROP_PROGRESS, category: EventCategory.DROPS },
  { kind: EventKind.DROP_CLAIMED, category: EventCategory.DROPS },
];

const seedEventContext = (
  kind: EventKind,
  channel: RealChannelType,
  seq: number,
): { title: string; context: MinerEventType["context"] } => {
  const category =
    demo.catalogCampaigns[seq % demo.catalogCampaigns.length]?.category.name ?? "Aurora Drift";
  const campaign = demo.catalogCampaigns[seq % demo.catalogCampaigns.length];

  switch (kind) {
    case EventKind.WATCH_STARTED:
      return {
        title: channel.displayName,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          watch_reason: PointsReason.LIST_ORDER,
          ...channelGame(channel.login),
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
          category,
          current: 10 + (seq % 20),
          required: 30,
        },
      };
    default:
      return {
        title: `Drop ${1 + (seq % 3)}`,
        context: {
          channel: channel.login,
          channel_name: channel.displayName,
          avatar: channel.avatarUrl,
          drop_name: `Drop ${1 + (seq % 3)}`,
          campaign_id: campaign.id,
          campaign_name: campaign.name,
          category,
        },
      };
  }
};

// ! A small seeded generator: the demo's history reads the same at every load, and in captures.
const seededRandom = (seed: string): (() => number) => {
  let state = 7;

  for (let index = 0; index < seed.length; index += 1) {
    state = (state * 31 + seed.charCodeAt(index)) >>> 0;
  }

  return () => {
    state = (state + 0x6d2b79f5) >>> 0;

    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);

    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;

    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4_294_967_296;
  };
};

// ! `delta` moves the channel's balance; the running balance is set once all are in time order.
type SeededEventType = {
  at: number;
  kind: EventKind;
  category: EventCategory;
  context: MinerEventType["context"];
  delta?: number;
};

const WATCH_STEP_MS = 30 * MINUTE_MS;

// ! One channel's points over the whole span, the way the miner journals them: a stream on most
// days, watch points every half hour, bonus chests, a streak bonus at the start, now and then a
// prediction, a community moment or a raid at the end. The balance ends on the channel's own.
const seedPointsSeries = (accountId: string, channel: RealChannelType): SeededEventType[] => {
  const random = seededRandom(`${accountId}:${channel.login}`);
  const events: SeededEventType[] = [];
  const base = {
    channel: channel.login,
    channel_name: channel.displayName,
    avatar: channel.avatarUrl,
    ...channelGame(channel.login),
  };

  const earn = (at: number, reason: string, earned: number): void => {
    events.push({
      at,
      kind: EventKind.POINTS_EARNED,
      category: EventCategory.POINTS,
      context: { ...base, reason, earned },
      delta: earned,
    });
  };

  const mark = (
    at: number,
    kind: EventKind,
    category: EventCategory,
    extra: MinerEventType["context"] = {},
    delta?: number,
  ): void => {
    events.push({ at, kind, category, context: { ...base, ...extra }, delta });
  };

  for (let dayOffset = JOURNAL_SPAN_DAYS; dayOffset >= 0; dayOffset -= 1) {
    if (random() < 0.3) {
      continue;
    }

    const start = now() - dayOffset * DAY_MS - (2 + Math.floor(random() * 9)) * HOUR_MS;
    const end = Math.min(now() - MINUTE_MS, start + (2 + random() * 3) * HOUR_MS);

    if (random() < 0.06) {
      mark(start, EventKind.STREAK_RECOVERED, EventCategory.OTHER, {
        count: 2 + (dayOffset % 19),
        streak_save: dayOffset % 3 === 0 ? StreakSave.REPLAY : StreakSave.CLIP,
      });
    }

    if (random() < 0.45) {
      earn(
        start + 5 * MINUTE_MS,
        TwitchPointsReason.WATCH_STREAK,
        300 + 50 * Math.floor(random() * 4),
      );
    }

    for (let at = start + WATCH_STEP_MS; at < end; at += WATCH_STEP_MS) {
      earn(at, TwitchPointsReason.WATCH, 60);

      if (random() < 0.85) {
        mark(at + 14 * MINUTE_MS, EventKind.BONUS_CLAIMED, EventCategory.POINTS);
        earn(at + 14 * MINUTE_MS, TwitchPointsReason.CLAIM, 50);
      }
    }

    if (random() < 0.2 && end - start > 2 * HOUR_MS) {
      const placed = start + 70 * MINUTE_MS;
      const staked = 50 * (2 + Math.floor(random() * 15));
      const roll = random();
      const result = roll < 0.55 ? BetResult.WIN : roll < 0.9 ? BetResult.LOSE : BetResult.REFUND;
      const won = Math.round(staked * (1.3 + random()));
      const bet = { outcome: roll < 0.5 ? "Yes" : "No", odds: won / staked };

      mark(
        placed,
        EventKind.PREDICTION_PLACED,
        EventCategory.OTHER,
        { points: staked, ...bet },
        -staked,
      );
      mark(placed + 20 * MINUTE_MS, EventKind.PREDICTION_RESULT, EventCategory.OTHER, {
        ...bet,
        bet_result: result,
        staked,
        points_won: result === BetResult.WIN ? won : undefined,
      });

      if (result !== BetResult.LOSE) {
        earn(
          placed + 20 * MINUTE_MS,
          result === BetResult.WIN ? TwitchPointsReason.PREDICTION : TwitchPointsReason.REFUND,
          result === BetResult.WIN ? won : staked,
        );
      }
    }

    if (random() < 0.08) {
      mark(start + 95 * MINUTE_MS, EventKind.MOMENT_CLAIMED, EventCategory.POINTS);
      earn(start + 95 * MINUTE_MS, TwitchPointsReason.COMMUNITY_MOMENT_COMPLETE, 50);
    }

    if (random() < 0.25 && end < now() - 5 * MINUTE_MS) {
      mark(end, EventKind.RAID_JOINED, EventCategory.POINTS);
      earn(end + MINUTE_MS, TwitchPointsReason.RAID, 250);
    }
  }

  const kept = events.filter((event) => event.at < now()).sort((a, b) => a.at - b.at);
  const gained = kept.reduce((sum, event) => sum + (event.delta ?? 0), 0);
  let balance = Math.max(500, (REAL_BALANCE[channel.login] || 12_000) - gained);

  return kept.map((event) => {
    if (event.delta === undefined) {
      return event;
    }

    balance += event.delta;

    return { ...event, context: { ...event.context, balance } };
  });
};

const accountChannels = (account: DemoAccountType): RealChannelType[] => {
  const logins = new Set([
    ...account.pointsSlots.map((slot) => slot.channel.login),
    ...account.staticStreamers.map((entry) => entry.channel.login),
  ]);

  return DEMO_REAL_CHANNELS.filter((channel) => logins.has(channel.login));
};

export const seedJournal = (): MinerEventType[] => {
  const richAccounts = demo.accounts.filter((account) => account.journalRich);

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
          0,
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

  for (const account of richAccounts) {
    for (const channel of accountChannels(account)) {
      for (const event of seedPointsSeries(account.id, channel)) {
        events.push(
          demoJournalEvent(
            0,
            iso(event.at),
            account.id,
            account.login,
            event.kind,
            event.category,
            channel.displayName,
            event.context,
          ),
        );
      }
    }
  }

  // ! Once, a session expiring, to cover the "other" category and the sign-in-required account.
  const stale = demo.accounts.find((account) => account.status === AccountStatus.LOGIN_REQUIRED);

  if (stale) {
    events.push(
      demoJournalEvent(
        0,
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

  // ! Lately, on the first rich account: a prediction left alone where an exclusion covers the
  // channel, this device's clock found off by a few minutes, a badge of a channel's own event
  // obtained, and a campaign of its last priority category left out because its publisher account
  // is not linked.
  const [first] = richAccounts;
  const excluded = accountChannels(first).at(0) ?? DEMO_REAL_CHANNELS[0];
  const priority = first.settings.farm.priority_categories.at(-1);
  const unlinked = demo.catalogCampaigns.find((campaign) => campaign.category.id === priority?.id);

  if (unlinked) {
    events.push(
      demoJournalEvent(
        0,
        iso(now() - 3 * HOUR_MS),
        first.id,
        first.login,
        EventKind.CAMPAIGN_UNLINKED,
        EventCategory.DROPS,
        unlinked.name,
        {
          campaign_id: unlinked.id,
          campaign_name: unlinked.name,
          category: unlinked.category.name,
          category_slug: unlinked.category.slug,
          art: unlinked.category.box_art_url,
          farm_row: FarmRowKind.PRIORITY_CATEGORIES,
        },
      ),
    );
  }

  events.push(
    ...demoCreatorCampaigns(first).flatMap((event) =>
      event.creator && event.drops[0].claimed
        ? [
            demoJournalEvent(
              0,
              iso(now() - 100 * MINUTE_MS),
              first.id,
              first.login,
              EventKind.CREATOR_BADGE_OBTAINED,
              EventCategory.BADGES,
              event.drops[0].name,
              {
                miner: MinerKind.BADGES,
                campaign_id: event.id,
                drop_id: event.drops[0].id,
                badge: event.drops[0].name,
                creator_badge: true,
                reward: event.image_url,
                channel: event.creator.login,
                channel_name: event.creator.display_name,
                avatar: event.creator.avatar_url,
              },
            ),
          ]
        : [],
    ),
    demoJournalEvent(
      0,
      iso(now() - 40 * MINUTE_MS),
      first.id,
      first.login,
      EventKind.PREDICTION_SKIPPED,
      EventCategory.POINTS,
      excluded.displayName,
      {
        skip: PredictionSkip.EXCLUDED,
        miner: MinerKind.POINTS,
        channel: excluded.login,
        channel_name: excluded.displayName,
      },
    ),
    demoJournalEvent(
      0,
      iso(now() - 15 * MINUTE_MS),
      first.id,
      first.login,
      EventKind.ERROR,
      EventCategory.OTHER,
      first.login,
      { notice: Notice.CLOCK_SKEW, required: 7 },
    ),
  );

  // ! Numbered once sorted, newest highest, like the core's own row ids.
  return events
    .sort((a, b) => Date.parse(b.at) - Date.parse(a.at))
    .map((event, index) => ({ ...event, id: events.length - index }));
};
