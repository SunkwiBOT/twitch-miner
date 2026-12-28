import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { ChannelBadgeKindName } from "../bindings/ChannelBadgeKindName";
import type { ChannelBadgeType } from "../bindings/ChannelBadgeType";
import type { ChannelGivenType } from "../bindings/ChannelGivenType";
import { LeadersPeriod } from "../bindings/LeadersPeriod";
import type { SearchChannelType } from "../bindings/SearchChannelType";
import { campaignsOf } from "../catalogue/catalogue.svelte";
import { number } from "../format.utils";
import { locale, t } from "../i18n/i18n.svelte";
import { numberFormat } from "../intl.utils";
import { strong } from "../text.utils";
import { matchesSearch, normalizeSearch } from "../search/search.utils";
import { badgeKey } from "./badges.utils";

export type ChannelOfferType = Pick<SearchChannelType, "login" | "display_name" | "live"> & {
  avatar_url?: string;
};

export type ChannelBadgeProgressType = { current: number; required: number; label: string };

export type ChannelBadgeSectionType = {
  title: string;
  badges: {
    key: string;
    title: string;
    image: string | undefined;
    held: boolean;
    progress: ChannelBadgeProgressType | null;
  }[];
};

export const LEADERS_PERIOD_LABELS: Record<LeadersPeriod, () => string> = {
  [LeadersPeriod.DAY]: () => t.channel_badges_period_day(),
  [LeadersPeriod.WEEK]: () => t.channel_badges_period_week(),
  [LeadersPeriod.MONTH]: () => t.channel_badges_period_month(),
  [LeadersPeriod.ALL_TIME]: () => t.channel_badges_period_all(),
};

const monthFormat = (): Intl.NumberFormat =>
  numberFormat(locale.current, { style: "unit", unit: "month", unitDisplay: "long" });

const months = (count: number): string => monthFormat().format(count);

const reached = (current: number, required: number): string =>
  `${strong(number(current))}/${strong(number(required))}`;

const monthsReached = (current: number, required: number): string =>
  monthFormat()
    .formatToParts(required)
    .map(({ type, value }) => (type === "integer" ? reached(current, required) : value))
    .join("");

// ! None on a badge held, and none where Twitch does not say what was given.
const progressOf = (
  badge: ChannelBadgeType,
  given: ChannelGivenType,
  tier: number,
): ChannelBadgeProgressType | null => {
  const counted = (
    total: number | undefined,
    required: number,
    label: (current: number, required: number) => string,
  ): ChannelBadgeProgressType | null => {
    if (total === undefined || badge.held) {
      return null;
    }

    const current = Math.min(total, required);

    return { current, required, label: label(current, required) };
  };

  switch (badge.kind) {
    case ChannelBadgeKindName.SUBSCRIBER:
      return badge.tier === tier ? counted(given.months, badge.months, monthsReached) : null;
    case ChannelBadgeKindName.BITS:
      return counted(given.bits, badge.bits, (current, required) =>
        t.channel_badges_bits_count({ count: required, bits: reached(current, required) }),
      );
    default:
      return null;
  }
};

// ! What earns it, in the app's language: Twitch only gives an English title.
const labels = (badge: ChannelBadgeType): { section: string; title: string } => {
  switch (badge.kind) {
    case ChannelBadgeKindName.SUBSCRIBER:
      return {
        section: t.channel_badges_subs({ tier: number(badge.tier) }),
        title: months(badge.months),
      };
    case ChannelBadgeKindName.BITS:
      return {
        section: t.channel_badges_bits(),
        title: t.channel_badges_bits_count({ count: badge.bits, bits: number(badge.bits) }),
      };
    default:
      return { section: t.channel_badges_others(), title: badge.badge.title };
  }
};

// ! In the core's order.
export const channelBadgeSections = (
  badges: ChannelBadgeType[],
  given: ChannelGivenType,
): ChannelBadgeSectionType[] => {
  const sections = new Map<string, ChannelBadgeSectionType>();
  // ! The months count toward the badges of the tier subscribed at, the first one without a badge.
  const tier =
    badges.flatMap((badge) =>
      badge.kind === ChannelBadgeKindName.SUBSCRIBER && badge.held ? [badge.tier] : [],
    )[0] ?? 1;

  for (const badge of badges) {
    const { section, title } = labels(badge);
    const known = sections.get(section) ?? { title: section, badges: [] };

    known.badges.push({
      key: badgeKey(badge.badge.set_id, badge.badge.version),
      title,
      image: badge.badge.image_url,
      held: badge.held,
      progress: progressOf(badge, given, tier),
    });
    sections.set(section, known);
  }

  return [...sections.values()];
};

// ! The account's own channels first, which cost no search: its list, then those with an event.
export const channelOffers = (
  account: AccountSnapshotType,
  query: string,
  found: SearchChannelType[],
): ChannelOfferType[] => {
  const needle = normalizeSearch(query);
  const own = [
    ...account.streamers.map(
      ({ login, channel }): ChannelOfferType =>
        channel ?? { login, display_name: login, live: false },
    ),
    ...campaignsOf(account).flatMap(({ creator }) => (creator ? [creator] : [])),
  ].filter(({ login, display_name }) => matchesSearch(`${display_name} ${login}`, needle));
  const offers = new Map<string, ChannelOfferType>();

  for (const channel of [...own, ...found]) {
    if (!offers.has(channel.login)) {
      offers.set(channel.login, channel);
    }
  }

  return [...offers.values()];
};
