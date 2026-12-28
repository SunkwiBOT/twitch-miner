// ! The demo's badge events: invented events and badges on the channels its accounts list or follow,
// each badge drawn here as an inline SVG (`data:`).
import type { BadgeRefType } from "../bindings/BadgeRefType";
import { BenefitKind } from "../bindings/BenefitKind";
import { CampaignKind } from "../bindings/CampaignKind";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import { ChannelBadgeKindName } from "../bindings/ChannelBadgeKindName";
import type { ChannelBadgesResponseType } from "../bindings/ChannelBadgesResponseType";
import type { ChannelBadgeType } from "../bindings/ChannelBadgeType";
import { CreatorEventsRead } from "../bindings/CreatorEventsRead";
import type { CreatorType } from "../bindings/CreatorType";
import { LeadersPeriod } from "../bindings/LeadersPeriod";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import type { TimedDropType } from "../bindings/TimedDropType";
import { campaignIgnored } from "../accounts/exclusions.utils";
import { DEMO_REAL_CHANNELS } from "./demo-fixtures";
import { DEMO_FOLLOWED_CHANNELS } from "./demo-follow-sync";
import { DAY_MS, type DemoAccountType, iso, now } from "./demo-state";

const STAR = "M12 3l2.7 5.8 6.3.8-4.6 4.3 1.2 6.2L12 17l-5.6 3.1 1.2-6.2L3 9.6l6.3-.8z";
const BOLT = "M13.5 2.5L5 13.5h5.5l-1 8L18.5 10H13z";
const CROWN = "M3.5 18.5h17L22 7.5l-5.5 4L12 4l-4.5 7.5L2 7.5z";
const HEART = "M12 20.5C5.5 16 3 12.6 3 9a4.7 4.7 0 0 1 9-2 4.7 4.7 0 0 1 9 2c0 3.6-2.5 7-9 11.5z";

const drawn = (hue: number, shape: string): string =>
  `data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="hsl(${hue}, 60%, 34%)"/><path d="${shape}" fill="hsl(${hue}, 85%, 82%)" transform="translate(3.6 3.6) scale(.7)"/></svg>`,
  )}`;

type DemoBadgeType = { title: string; hue: number; shape: string };

type DemoEventType = {
  id: string;
  name: string;
  creator: Omit<CreatorType, "top_supporters">;
  startedDays: number;
  leftDays: number;
  watch: DemoBadgeType & { required: number; current: number; claimed: boolean };
  subscriber?: DemoBadgeType;
  top?: DemoBadgeType & { places: number };
};

const listed = (login: string, live: boolean): DemoEventType["creator"] => {
  const channel = DEMO_REAL_CHANNELS.find((real) => real.login === login) ?? DEMO_REAL_CHANNELS[0];

  return {
    id: channel.id,
    login: channel.login,
    display_name: channel.displayName,
    avatar_url: channel.avatarUrl,
    live,
    followed: false,
    banned: false,
  };
};

const followed = (index: number, live: boolean): DemoEventType["creator"] => ({
  ...DEMO_FOLLOWED_CHANNELS[index],
  live,
  followed: true,
  banned: false,
});

const EVENTS: readonly DemoEventType[] = [
  {
    id: "demo-event-marathon",
    name: "Winter Marathon",
    creator: listed("stableronaldo", true),
    startedDays: 3,
    leftDays: 6,
    watch: {
      title: "Marathon Crew",
      hue: 205,
      shape: BOLT,
      required: 240,
      current: 95,
      claimed: false,
    },
    subscriber: { title: "Marathon Patron", hue: 285, shape: HEART },
    top: { title: "Marathon Royalty", hue: 42, shape: CROWN, places: 10 },
  },
  {
    id: "demo-event-anniversary",
    name: "Five Years Live",
    creator: listed("encoore", false),
    startedDays: 1,
    leftDays: 2,
    watch: {
      title: "Five Years Star",
      hue: 48,
      shape: STAR,
      required: 120,
      current: 0,
      claimed: false,
    },
  },
  {
    id: "demo-event-pixels",
    name: "Pixel Party",
    creator: followed(0, true),
    startedDays: 2,
    leftDays: 9,
    watch: { title: "Pixel Pal", hue: 150, shape: HEART, required: 60, current: 0, claimed: false },
  },
  {
    id: "demo-event-speedrun",
    name: "Speedrun Week",
    creator: listed("laerezh", true),
    startedDays: 5,
    leftDays: 4,
    watch: {
      title: "Speedrunner",
      hue: 345,
      shape: BOLT,
      required: 180,
      current: 180,
      claimed: true,
    },
  },
];

const badgeRef = (event: DemoEventType, badge: DemoBadgeType): BadgeRefType => ({
  set_id: `campaign-${event.id}`,
  version: badge.title,
  title: badge.title,
  image_url: drawn(badge.hue, badge.shape),
});

const dropOf = (
  event: DemoEventType,
  badge: DemoBadgeType,
  counts: Pick<TimedDropType, "required_minutes" | "required_subs" | "current_minutes" | "claimed">,
): TimedDropType => {
  const ref = badgeRef(event, badge);

  return {
    id: `${event.id}-${badge.title}`,
    name: badge.title,
    starts_at: iso(now() - event.startedDays * DAY_MS),
    ends_at: iso(now() + event.leftDays * DAY_MS),
    current_subs: 0,
    precondition_drop_ids: [],
    benefits: [
      {
        id: `${event.id}-${badge.title}`,
        name: badge.title,
        kind: BenefitKind.BADGE,
        image_url: ref.image_url,
        badges: [ref],
      },
    ],
    badge_owned: false,
    after_all: false,
    periods_done: 0,
    event_triggered: false,
    ...counts,
  };
};

const campaignOf = (event: DemoEventType): CampaignType => ({
  id: event.id,
  name: event.name,
  kind: CampaignKind.CREATOR_BADGE,
  category: { id: "", name: "" },
  categories: [],
  sitewide: false,
  status: CampaignStatus.ACTIVE,
  image_url: drawn(event.watch.hue, event.watch.shape),
  starts_at: iso(now() - event.startedDays * DAY_MS),
  ends_at: iso(now() + event.leftDays * DAY_MS),
  allowed_channels: [
    {
      id: event.creator.id,
      login: event.creator.login,
      display_name: event.creator.display_name,
    },
  ],
  live_channels: [],
  drops: [
    dropOf(event, event.watch, {
      required_minutes: event.watch.required,
      required_subs: 0,
      current_minutes: event.watch.current,
      claimed: event.watch.claimed,
    }),
    ...(event.subscriber
      ? [
          dropOf(event, event.subscriber, {
            required_minutes: 0,
            required_subs: 1,
            current_minutes: 0,
            claimed: false,
          }),
        ]
      : []),
  ],
  needs_link: false,
  in_inventory: false,
  creator: {
    ...event.creator,
    top_supporters: event.top && { places: event.top.places, badge: badgeRef(event, event.top) },
  },
});

const eventsRead = (account: DemoAccountType): boolean =>
  account.mining && account.settings.farm.masters.creator_badges;

export const demoCreatorCampaigns = (account: DemoAccountType): CampaignType[] =>
  eventsRead(account) ? EVENTS.map(campaignOf) : [];

export const demoCreatorReads = (
  account: DemoAccountType,
): Pick<AccountSnapshotType, "creator_events" | "creator_events_read_at"> =>
  eventsRead(account)
    ? {
        creator_events: CreatorEventsRead.READ,
        creator_events_read_at: iso(account.inventoryReadAt),
      }
    : { creator_events: CreatorEventsRead.UNREAD };

// ! What of them the account waits to farm, the channels of its list first.
export const demoCreatorQueue = (account: DemoAccountType): QueueItemType[] =>
  demoCreatorCampaigns(account)
    .filter(
      (campaign) =>
        !campaign.drops[0].claimed && !campaignIgnored(account.settings.exclusions, campaign.id),
    )
    .map((campaign) => ({
      campaign_id: campaign.id,
      name: campaign.name,
      category: campaign.category,
      reason: campaign.creator?.followed ? QueueReason.FOLLOWED_CHANNELS : QueueReason.MY_CHANNELS,
      live_channels: campaign.creator?.live ? 1 : 0,
      remaining_minutes: campaign.drops[0].required_minutes - campaign.drops[0].current_minutes,
      ends_at: campaign.ends_at,
      linked: null,
      blocked: campaign.creator?.live
        ? QueueBlock.ONE_CAMPAIGN_AT_A_TIME
        : QueueBlock.NO_LIVE_CHANNEL,
    }));

const SUBSCRIBER_MONTHS = [1, 3, 6, 12, 24];
const HELD_MONTHS = 6;
const BITS_SENT = [100, 1_000, 5_000];

// ! The same for every channel of the demo.
export const demoChannelBadges = (): ChannelBadgesResponseType => ({
  badges: [
    ...SUBSCRIBER_MONTHS.map((months, index): ChannelBadgeType => ({
      kind: ChannelBadgeKindName.SUBSCRIBER,
      tier: 1,
      months,
      held: months === HELD_MONTHS,
      badge: {
        set_id: "subscriber",
        version: String(months),
        title: `${months}-Month Subscriber`,
        image_url: drawn(200 + index * 25, HEART),
      },
    })),
    ...BITS_SENT.map((bits, index): ChannelBadgeType => ({
      kind: ChannelBadgeKindName.BITS,
      bits,
      held: false,
      badge: {
        set_id: "bits",
        version: String(bits),
        title: `cheer ${bits}`,
        image_url: drawn(30 + index * 60, STAR),
      },
    })),
  ],
  given: { bits: 240, months: HELD_MONTHS, gifts: 3 },
  gift_leaders: { period: LeadersPeriod.MONTH, held: false },
  bits_leaders: { period: LeadersPeriod.MONTH, held: false },
});
