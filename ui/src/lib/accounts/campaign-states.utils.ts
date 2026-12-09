import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { BenefitKind } from "../bindings/BenefitKind";
import type { CampaignType } from "../bindings/CampaignType";
import type { QueueItemType } from "../bindings/QueueItemType";
import type { QueueReason } from "../bindings/QueueReason";
import {
  CLAIMED_VIEW,
  EQUIP_REFUSED_VIEW,
  EVOLUTION_OFF_VIEW,
  IGNORED_VIEW,
  LINK_UNKNOWN_VIEW,
  MINING_VIEW,
  NOT_LINKED_VIEW,
  NOT_SELECTED_VIEW,
  OWNED_VIEW,
  SET_ASIDE_VIEW,
  SUB_REQUIRED_VIEW,
} from "../badge-views.constants";
import { minesCampaign } from "../catalogue/campaign-progress.utils";
import { needsLink } from "../catalogue/campaign.utils";
import { shortDuration } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import type { TimelineTagType } from "../catalogue/timeline.utils";
import { relativeTime } from "../time/time.utils";
import { strong } from "../text.utils";
import { BadgeTone } from "../tones.constants";
import {
  QUEUE_REASON_HINTS,
  QUEUE_REASON_ICONS,
  QUEUE_REASON_LABELS,
  queueBlockHint,
  queueBlockLabel,
} from "./accounts.utils";
import {
  excludedDropIds,
  facetKey,
  QUEUE_BLOCK_STATES,
  type AccountCampaignType,
  type CampaignGroupsType,
  type FacetValueType,
} from "./campaign-groups.utils";
import {
  CAMPAIGN_GROUPS,
  CampaignFacet,
  CampaignGroup,
  CampaignState,
  LinkFacet,
  RequirementFacet,
  STATE_GROUPS,
} from "./campaign-groups.constants";

export type CampaignStateViewType = {
  text: string;
  tone: BadgeTone;
  icon: IconName;
  hint: string;
};

type StateViewType = {
  text: () => string;
  tone: BadgeTone;
  icon: IconName;
  hint: (entry: AccountCampaignType, now: number) => string;
};

const evolutionHint = (campaign: CampaignType): string => {
  const from = campaign.drops.find((drop) => drop.evolution && !drop.evolution.owned)?.evolution
    ?.from?.title;

  return from
    ? t.badge_hint_evolution_locked({ badge: strong(from) })
    : t.badge_hint_evolution_unknown();
};

const STATE_VIEWS: Record<CampaignState, StateViewType> = {
  [CampaignState.MINING]: MINING_VIEW,
  [CampaignState.QUEUED]: {
    text: () => t.dashboard_queue_blocked_one_campaign_at_a_time(),
    tone: BadgeTone.MUTED,
    icon: IconName.LIST_ORDERED,
    hint: () => t.badge_hint_blocked_one_at_a_time(),
  },
  [CampaignState.NO_LIVE_CHANNEL]: {
    text: () => t.dashboard_queue_blocked_no_live_channel(),
    tone: BadgeTone.WARNING,
    icon: IconName.RADIO,
    hint: () => t.badge_hint_blocked_no_live(),
  },
  [CampaignState.SET_ASIDE]: {
    ...SET_ASIDE_VIEW,
    hint: (entry, now) =>
      t.badge_hint_blocked_set_aside({
        retryTime: strong(relativeTime(entry.queued?.set_aside_until, now)),
      }),
  },
  [CampaignState.DROPS_HELD]: {
    text: () => t.dashboard_queue_blocked_drops_held(),
    tone: BadgeTone.DANGER,
    icon: IconName.ALERT,
    hint: () => t.badge_hint_blocked_drops_held(),
  },
  [CampaignState.CLAIMED_LINKED]: {
    text: () => t.campaign_state_claimed_linked(),
    tone: BadgeTone.SUCCESS,
    icon: IconName.LINK,
    hint: () => t.badge_hint_claimed(),
  },
  [CampaignState.CLAIMED]: CLAIMED_VIEW,
  [CampaignState.DONE]: {
    text: () => t.campaign_state_done(),
    tone: BadgeTone.PRIMARY,
    icon: IconName.GIFT,
    hint: () => t.badge_hint_ready(),
  },
  [CampaignState.DONE_NOT_LINKED]: {
    text: () => t.campaign_state_done_not_linked(),
    tone: BadgeTone.WARNING,
    icon: IconName.ALERT,
    hint: () => t.badge_hint_not_linked(),
  },
  [CampaignState.CLAIM_FAILED]: {
    text: () => t.campaign_state_claim_failed(),
    tone: BadgeTone.DANGER,
    icon: IconName.ALERT,
    hint: () => t.campaign_hint_claim_failed({ journal: strong(t.nav_history()) }),
  },
  [CampaignState.OWNED]: OWNED_VIEW,
  [CampaignState.IGNORED]: {
    ...IGNORED_VIEW,
    hint: () => t.campaign_hint_ignored({ tab: strong(t.drops_tab_exclusions()) }),
  },
  [CampaignState.FILTERED]: {
    text: () => t.campaign_state_filtered(),
    tone: BadgeTone.NEUTRAL,
    icon: IconName.EYE_OFF,
    hint: () => t.campaign_hint_filtered({ setting: strong(t.drops_exclusions_title()) }),
  },
  [CampaignState.EVOLUTIONS_OFF]: EVOLUTION_OFF_VIEW,
  [CampaignState.POINTS_ONLY]: {
    text: () => t.campaign_state_points_only(),
    tone: BadgeTone.NEUTRAL,
    icon: IconName.CHANNEL_POINTS,
    hint: () =>
      t.campaign_hint_points_only({
        setting: strong(t.account_mode_title()),
        settingValue: strong(t.mode_points_title()),
      }),
  },
  [CampaignState.SUB_REQUIRED]: SUB_REQUIRED_VIEW,
  [CampaignState.DONE_SUB_REQUIRED]: {
    text: () => t.campaign_state_done_sub_required(),
    tone: BadgeTone.WARNING,
    icon: IconName.ALERT,
    hint: () => t.campaign_hint_done_sub_required(),
  },
  [CampaignState.EVOLUTION_LOCKED]: {
    text: () => t.campaign_state_evolution_locked(),
    tone: BadgeTone.WARNING,
    icon: IconName.LOCK,
    hint: (entry) => evolutionHint(entry.campaign),
  },
  [CampaignState.EQUIP_REFUSED]: EQUIP_REFUSED_VIEW,
  [CampaignState.WAITING]: {
    text: () => t.campaign_state_waiting(),
    tone: BadgeTone.INFO,
    icon: IconName.CLOCK,
    hint: () => t.campaign_hint_waiting(),
  },
  [CampaignState.UNFINISHABLE]: {
    text: () => t.campaign_state_unfinishable(),
    tone: BadgeTone.NEUTRAL,
    icon: IconName.CLOCK,
    hint: () =>
      t.campaign_hint_unfinishable({ setting: strong(t.account_drops_skip_unfinishable()) }),
  },
  [CampaignState.NOT_SELECTED]: {
    ...NOT_SELECTED_VIEW,
    hint: () => t.campaign_hint_not_selected({ setting: strong(t.selection_only_title()) }),
  },
  [CampaignState.NOT_LINKED]: {
    ...NOT_LINKED_VIEW,
    hint: () =>
      t.campaign_hint_not_linked({
        setting: strong(t.drops_scope()),
        settingValue: strong(t.drops_scope_linked_only()),
      }),
  },
  [CampaignState.LANE_OFF]: {
    text: () => t.campaign_state_lane_off(),
    tone: BadgeTone.NEUTRAL,
    icon: IconName.LIST_ORDERED,
    hint: () => t.campaign_hint_lane_off({ setting: strong(t.mining_order_title()) }),
  },
  [CampaignState.NOT_ACTIVE]: {
    text: () => t.campaign_state_not_active(),
    tone: BadgeTone.NEUTRAL,
    icon: IconName.CALENDAR,
    hint: () => t.campaign_hint_not_active(),
  },
};

export const stateLabel = (state: CampaignState): string => STATE_VIEWS[state].text();

export const campaignStateView = (
  entry: AccountCampaignType,
  now: number,
): CampaignStateViewType => {
  const view = STATE_VIEWS[entry.state];

  return { text: view.text(), tone: view.tone, icon: view.icon, hint: view.hint(entry, now) };
};

// ! The queue's own wording (the set-aside retry time), with the icon and tone of the same campaign state.
export const queueStateView = (
  account: AccountSnapshotType,
  item: QueueItemType,
  now: number,
): CampaignStateViewType | null => {
  if (minesCampaign(account, item.campaign_id)) {
    const view = STATE_VIEWS[CampaignState.MINING];

    return {
      text: view.text(),
      tone: view.tone,
      icon: view.icon,
      hint: t.badge_hint_queue_mining(),
    };
  }

  if (!item.blocked) {
    return null;
  }

  const view = STATE_VIEWS[QUEUE_BLOCK_STATES[item.blocked]];

  return {
    text: queueBlockLabel(item, now),
    tone: view.tone,
    icon: view.icon,
    hint: queueBlockHint(item, now),
  };
};

export const queueReasonView = (reason: QueueReason): CampaignStateViewType => ({
  text: QUEUE_REASON_LABELS[reason](),
  tone: BadgeTone.MUTED,
  icon: QUEUE_REASON_ICONS[reason],
  hint: QUEUE_REASON_HINTS[reason](),
});

// ! A campaign out of the queue is blurred under its state; one in it stays clear.
export const overlaid = (state: CampaignState): boolean =>
  STATE_GROUPS[state] !== CampaignGroup.TO_MINE;

export const etaView = (startsIn: number): CampaignStateViewType => ({
  text: t.rewards_eta({ etaTime: strong(shortDuration(startsIn)) }),
  tone: BadgeTone.INFO,
  icon: IconName.CLOCK,
  hint: t.rewards_eta_hint(),
});

export const timelineTag = (
  entry: AccountCampaignType,
  startsIn: number | null,
  now: number,
): TimelineTagType => ({
  ...(startsIn === null ? campaignStateView(entry, now) : etaView(startsIn)),
  muted: overlaid(entry.state),
});

const GROUP_LABELS: Record<CampaignGroup, () => string> = {
  [CampaignGroup.TO_MINE]: () => t.rewards_tab_to_mine(),
  [CampaignGroup.BLOCKED]: () => t.rewards_tab_blocked(),
  [CampaignGroup.CLAIMED]: () => t.rewards_tab_claimed(),
};

const GROUP_ICONS: Record<CampaignGroup, IconName> = {
  [CampaignGroup.TO_MINE]: IconName.PLAY,
  [CampaignGroup.BLOCKED]: IconName.LOCK,
  [CampaignGroup.CLAIMED]: IconName.CHECK,
};

const GROUP_EMPTY: Record<CampaignGroup, () => string> = {
  [CampaignGroup.TO_MINE]: () => t.rewards_empty_to_mine(),
  [CampaignGroup.BLOCKED]: () => t.rewards_empty_blocked(),
  [CampaignGroup.CLAIMED]: () => t.rewards_empty_claimed(),
};

export const groupEmpty = (group: CampaignGroup): string => GROUP_EMPTY[group]();

export const groupOptions = (
  groups: CampaignGroupsType,
): { value: CampaignGroup; label: string; icon: IconName; count: number }[] =>
  CAMPAIGN_GROUPS.map((group) => ({
    value: group,
    label: GROUP_LABELS[group](),
    icon: GROUP_ICONS[group],
    count: groups[group].length,
  }));

export const groupsCount = (groups: CampaignGroupsType): number =>
  CAMPAIGN_GROUPS.reduce((sum, group) => sum + groups[group].length, 0);

const FACET_LABELS: Record<CampaignFacet, () => string> = {
  [CampaignFacet.STATE]: () => t.rewards_filter_state(),
  [CampaignFacet.REASON]: () => t.rewards_filter_reason(),
  [CampaignFacet.LINK]: () => t.rewards_filter_link(),
  [CampaignFacet.REQUIREMENT]: () => t.rewards_filter_requirement(),
  [CampaignFacet.REWARD]: () => t.rewards_filter_reward(),
};

const LINK_LABELS: Record<LinkFacet, () => string> = {
  [LinkFacet.LINKED]: () => t.dashboard_linked(),
  [LinkFacet.UNKNOWN]: LINK_UNKNOWN_VIEW.text,
  [LinkFacet.NOT_LINKED]: NOT_LINKED_VIEW.text,
  [LinkFacet.NO_LINK]: () => t.rewards_link_none(),
};

const LINK_ICONS: Record<LinkFacet, IconName> = {
  [LinkFacet.LINKED]: IconName.LINK,
  [LinkFacet.UNKNOWN]: LINK_UNKNOWN_VIEW.icon,
  [LinkFacet.NOT_LINKED]: NOT_LINKED_VIEW.icon,
  [LinkFacet.NO_LINK]: IconName.CHECK,
};

const REQUIREMENT_LABELS: Record<RequirementFacet, () => string> = {
  [RequirementFacet.WATCH_TIME]: () => t.badges_filter_watch(),
  [RequirementFacet.SUBSCRIPTION]: () => t.badges_filter_sub(),
};

const REWARD_LABELS: Record<BenefitKind, () => string> = {
  [BenefitKind.BADGE]: () => t.reward_kind_badge(),
  [BenefitKind.EMOTE]: () => t.reward_kind_emote(),
  [BenefitKind.IN_GAME_ITEM]: () => t.reward_kind_item(),
  [BenefitKind.OTHER]: () => t.reward_kind_other(),
};

const facetLabel = (option: FacetValueType): { label: string; icon?: IconName } => {
  switch (option.facet) {
    case CampaignFacet.STATE:
      return { label: stateLabel(option.value), icon: STATE_VIEWS[option.value].icon };
    case CampaignFacet.REASON:
      return { label: QUEUE_REASON_LABELS[option.value](), icon: QUEUE_REASON_ICONS[option.value] };
    case CampaignFacet.LINK:
      return { label: LINK_LABELS[option.value](), icon: LINK_ICONS[option.value] };
    case CampaignFacet.REQUIREMENT:
      return { label: REQUIREMENT_LABELS[option.value]() };
    case CampaignFacet.REWARD:
      return { label: REWARD_LABELS[option.value]() };
  }
};

export const filterOptions = (
  options: readonly FacetValueType[],
): { value: string; label: string; icon?: IconName; group: string }[] =>
  options.map((option) => ({
    value: facetKey(option),
    group: FACET_LABELS[option.facet](),
    ...facetLabel(option),
  }));

// ! The core keeps mining a campaign whose game account is not linked, but Twitch only gives its
// drops once it is (`Campaign::claims_delivered`): told until the user links it.
export const linkNotice = (account: AccountSnapshotType, campaign: CampaignType): string | null => {
  if (campaign.linked !== false || !needsLink(campaign)) {
    return null;
  }

  const excluded = excludedDropIds(account);
  const waiting = campaign.drops.find(
    (drop) => !excluded.has(drop.id) && !drop.claimed && drop.instance_id !== undefined,
  );

  if (waiting) {
    return t.campaign_notice_unlinked_done({ drop: strong(waiting.name) });
  }

  return minesCampaign(account, campaign.id) ? t.campaign_notice_unlinked_mining() : null;
};
