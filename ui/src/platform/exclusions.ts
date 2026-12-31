import { BadgeMeaning } from "../lib/badge-meanings.constants";
import type { ExclusionSideViewType, SidedExclusionList } from "../lib/accounts/exclusions.utils";
import { ExclusionList } from "../lib/bindings/ExclusionList";
import { ExclusionSide } from "../lib/bindings/ExclusionSide";
import type { ExclusionSidesType } from "../lib/bindings/ExclusionSidesType";
import { IgnoredKind } from "../lib/bindings/IgnoredKind";
import { locale, t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";

export const PLATFORM_EXCLUSION_SIDES: readonly ExclusionSideViewType[] = [
  {
    side: ExclusionSide.DROPS,
    key: "drops",
    icon: IconName.GIFT,
    label: () => t.exclusions_side_drops(),
    removeLabel: () => t.exclusions_remove_from_drops(),
  },
  {
    side: ExclusionSide.BADGES,
    key: "badges",
    icon: IconName.AWARD,
    label: () => t.badges_and_quests(),
    removeLabel: () => t.exclusions_remove_from_badges(),
  },
  {
    side: ExclusionSide.CHANNEL_POINTS,
    key: "channel_points",
    icon: IconName.CHANNEL_POINTS,
    label: () => t.exclusions_side_channel_points(),
    removeLabel: () => t.exclusions_remove_from_channel_points(),
  },
];

// ! The side an ignored reward stops itself on; its other sides act on the rest of its campaign.
export const IGNORED_OWN_SIDE: Partial<Record<IgnoredKind, ExclusionSide>> = {
  [IgnoredKind.DROP]: ExclusionSide.DROPS,
  [IgnoredKind.BADGE]: ExclusionSide.BADGES,
};

export const IGNORED_KIND_LABELS: Record<IgnoredKind, () => string> = {
  [IgnoredKind.CAMPAIGN]: () => t.exclusions_kind_campaign(),
  [IgnoredKind.DROP]: () => t.exclusions_kind_drop(),
  [IgnoredKind.BADGE]: () => t.exclusions_kind_badge(),
};

// ! A type wears its own colour, as everywhere.
export const IGNORED_KIND_MEANINGS: Record<IgnoredKind, BadgeMeaning> = {
  [IgnoredKind.CAMPAIGN]: BadgeMeaning.LABEL,
  [IgnoredKind.DROP]: BadgeMeaning.DROPS,
  [IgnoredKind.BADGE]: BadgeMeaning.BADGES,
};

// ! What the « Drops & badges » pages turn on when they add an entry; the « Channel points » page
// turns its own side on.
export const CAMPAIGN_PAGE_SIDES: readonly ExclusionSide[] = [
  ExclusionSide.DROPS,
  ExclusionSide.BADGES,
];

export const CHANNEL_POINTS_PAGE_SIDES: readonly ExclusionSide[] = [ExclusionSide.CHANNEL_POINTS];

type FarmedTextsType = { drops: () => string; badges: () => string; both: () => string };

type SubjectTextsType = { farmed: FarmedTextsType; channel: () => string };

const SUBJECTS = {
  [ExclusionList.CATEGORY]: {
    farmed: {
      drops: () => t.exclusions_text_category_d(),
      badges: () => t.exclusions_text_category_b(),
      both: () => t.exclusions_text_category_db(),
    },
    channel: () => t.exclusions_text_category_points(),
  },
  [ExclusionList.WORD]: {
    farmed: {
      drops: () => t.exclusions_text_word_d(),
      badges: () => t.exclusions_text_word_b(),
      both: () => t.exclusions_text_word_db(),
    },
    channel: () => t.exclusions_text_word_points(),
  },
  [IgnoredKind.CAMPAIGN]: {
    farmed: {
      drops: () => t.exclusions_text_campaign_d(),
      badges: () => t.exclusions_text_campaign_b(),
      both: () => t.exclusions_text_campaign_db(),
    },
    channel: () => t.exclusions_text_campaign_points(),
  },
  [IgnoredKind.DROP]: {
    farmed: {
      drops: () => t.exclusions_text_drop_d(),
      badges: () => t.exclusions_text_drop_b(),
      both: () => t.exclusions_text_drop_db(),
    },
    channel: () => t.exclusions_text_reward_points(),
  },
  [IgnoredKind.BADGE]: {
    farmed: {
      drops: () => t.exclusions_text_badge_d(),
      badges: () => t.exclusions_text_badge_b(),
      both: () => t.exclusions_text_badge_db(),
    },
    channel: () => t.exclusions_text_reward_points(),
  },
} satisfies Record<
  Exclude<SidedExclusionList, ExclusionList.IGNORED> | IgnoredKind,
  SubjectTextsType
>;

const sentence = (text: string): string =>
  `${text.charAt(0).toLocaleUpperCase(locale.current)}${text.slice(1)}`;

// ! What an entry does with the sides it is on: one sentence for each combination of its sides.
export const exclusionText = (
  list: SidedExclusionList,
  kind: IgnoredKind | null,
  sides: ExclusionSidesType,
): string => {
  const subject: SubjectTextsType =
    list === ExclusionList.IGNORED ? SUBJECTS[kind ?? IgnoredKind.CAMPAIGN] : SUBJECTS[list];
  const farmed =
    sides.drops && sides.badges
      ? subject.farmed.both()
      : sides.drops
        ? subject.farmed.drops()
        : sides.badges
          ? subject.farmed.badges()
          : null;
  const channel = sides.channel_points ? subject.channel() : null;

  if (farmed && channel) {
    return sentence(t.exclusions_text_both({ farmed, channel }));
  }

  const part = farmed ?? channel;

  return part ? sentence(t.exclusions_text_one({ part })) : t.exclusions_text_none();
};
