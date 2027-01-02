import { BesideFallback } from "../bindings/BesideFallback";
import { BetResult } from "../bindings/BetResult";
import { EventKind } from "../bindings/EventKind";
import { FarmRowKind } from "../bindings/FarmRowKind";
import type { CampaignType } from "../bindings/CampaignType";
import type { MinerEventType } from "../bindings/MinerEventType";
import { LiveUpdate } from "../bindings/LiveUpdate";
import type { NoBetType } from "../bindings/NoBetType";
import { Notice } from "../bindings/Notice";
import { PointsPause } from "../bindings/PointsPause";
import { PointsReason } from "../bindings/PointsReason";
import { PredictionSkip } from "../bindings/PredictionSkip";
import { PauseReason } from "../bindings/PauseReason";
import { QueueBlock } from "../bindings/QueueBlock";
import { StreakSave } from "../bindings/StreakSave";
import { badgeList } from "../badges/badges.svelte";
import { badgeKey } from "../badges/badges.utils";
import { BADGE_OBTAINED_REASON } from "../badges/badges.constants";
import { DailyWatchReason } from "../badges/daily-watch.utils";
import { campaignOf, catalogueCampaign } from "../catalogue/catalogue.svelte";
import { describeCode } from "../errors/errors.utils";
import { campaignPicture, tilePicture } from "../catalogue/campaign-picture.utils";
import { textCategory } from "../catalogue/categories.utils";
import { POINTS_EARNED_REASON_TEXT, reasonLabel } from "./event-reasons.utils";
import { number, points } from "../format.utils";
import { namedPoints, pointsAmount } from "../points/points.utils";
import { STREAK_SAVE_TEXTS } from "../points/streak-save.constants";
import { reasonsLabel } from "../spam/spam.utils";
import { t } from "../i18n/i18n.svelte";
import { account } from "../state/app.svelte";
import { coreLimits } from "../state/limits";
import { openCampaignSheet } from "../state/sheets";
import { openBadgeSheet } from "../../platform/sheets";
import { campaignOwnImage } from "../../platform/campaigns";
import { relativeTime } from "../time/time.utils";
import {
  escapeEmphasis,
  categoryMarker,
  linkMarker,
  personMarker,
  picturedName,
  strong,
  type LinkTargetType,
  type SentenceType,
  type TextCategoryType,
  type TextLinkType,
  type TextPersonType,
  type TextPictureType,
} from "../text.utils";

type ShortLongTextType = [short: () => string, long: (args: { channel: string }) => string];

type CampaignUnlinkedTextsType = {
  line: (args: { campaign: string }) => string;
  lineWithGame: (args: { campaign: string; game: string }) => string;
  notice: (args: { account: string; campaign: string }) => string;
};

// ! A `CAMPAIGN_UNLINKED` says which of the user's own rows names the campaign.
const CAMPAIGN_UNLINKED_TEXTS: Partial<Record<FarmRowKind, CampaignUnlinkedTextsType>> = {
  [FarmRowKind.PRIORITY_CATEGORIES]: {
    line: t.ev_campaign_unlinked_priority,
    lineWithGame: t.ev_campaign_unlinked_priority_game,
    notice: t.ev_notice_campaign_unlinked_priority,
  },
  [FarmRowKind.STEAM_GAMES]: {
    line: t.ev_campaign_unlinked_steam,
    lineWithGame: t.ev_campaign_unlinked_steam_game,
    notice: t.ev_notice_campaign_unlinked_steam,
  },
};

const LIVE_UPDATE_LABELS: Record<LiveUpdate, () => string> = {
  [LiveUpdate.STARTS]: t.live_update_starts,
  [LiveUpdate.RAIDS]: t.event_kind_raid_joined,
  [LiveUpdate.MOMENTS]: t.event_kind_moment_claimed,
  [LiveUpdate.PREDICTIONS]: t.live_update_predictions,
  [LiveUpdate.POINTS]: t.overview_place_points,
  [LiveUpdate.DROPS]: t.nav_kind_drops,
  [LiveUpdate.STREAKS]: t.event_kind_streak_recovered,
};

const WATCH_POINTS_TEXTS: Record<PointsReason, ShortLongTextType> = {
  [PointsReason.STREAK_BONUS]: [
    t.ev_watch_points_streak_bonus_short,
    t.ev_watch_points_streak_bonus,
  ],
  [PointsReason.STREAK_AT_RISK]: [
    t.ev_watch_points_streak_at_risk_short,
    t.ev_watch_points_streak_at_risk,
  ],
  [PointsReason.GOAL]: [t.ev_watch_points_goal_short, t.ev_watch_points_goal],
  [PointsReason.SUBSCRIBED]: [t.ev_watch_points_subscribed_short, t.ev_watch_points_subscribed],
  [PointsReason.BALANCE]: [t.ev_watch_points_balance_short, t.ev_watch_points_balance],
  [PointsReason.LIST_ORDER]: [t.ev_watch_points_list_order_short, t.ev_watch_points_list_order],
  [PointsReason.MILESTONE_REACHED]: [
    t.ev_watch_points_milestone_reached_short,
    t.ev_watch_points_milestone_reached,
  ],
  [PointsReason.FOLLOWED]: [t.ev_watch_points_followed_short, t.ev_watch_points_followed],
  [PointsReason.SUPPORT]: [t.ev_watch_points_support_short, t.ev_watch_points_support],
  [PointsReason.DAILY_WATCH]: [t.ev_watch_points_daily_watch_short, t.ev_watch_points_daily_watch],
};

export const noBetReason = (
  { skip, balance, count, required }: Partial<NoBetType>,
  login: string | undefined,
): string | undefined => {
  const amount = (value: number): string => points(value, login);

  switch (skip) {
    case PredictionSkip.PREDICTIONS_OFF:
      return t.ev_no_bet_predictions_off();
    case PredictionSkip.PAUSED:
      return t.ev_no_bet_paused();
    case PredictionSkip.NOT_ENOUGH_POINTS:
      return required !== undefined && balance !== undefined
        ? t.ev_no_bet_not_enough_points({
            balance: namedPoints(balance, login),
            minimum: amount(required),
          })
        : t.ev_no_bet_not_enough_points_plain();
    case PredictionSkip.TOO_FEW_BETTORS:
      return required !== undefined && count !== undefined
        ? t.ev_no_bet_too_few_bettors({
            bettors: strong(number(count)),
            minimum: strong(number(required)),
          })
        : t.ev_no_bet_too_few_bettors_plain();
    case PredictionSkip.NO_OUTCOME:
      return t.ev_no_bet_no_outcome();
    case PredictionSkip.FILTERED:
      return t.ev_no_bet_filtered();
    case PredictionSkip.STAKE_TOO_SMALL:
      return t.ev_no_bet_stake_too_small({
        minimum: amount(required ?? coreLimits().bet_stake_min),
      });
    case PredictionSkip.CLOSED_BEFORE_BET_TIME:
      return t.ev_no_bet_closed_before_bet_time();
    case PredictionSkip.BET_REFUSED:
      return t.ev_no_bet_bet_refused();
    case PredictionSkip.EXCLUDED:
      return t.ev_no_bet_excluded();
    case PredictionSkip.TITLE_FILTERED:
      return t.ev_no_bet_title_filtered();
    case PredictionSkip.OUTCOME_NOT_FOUND:
      return t.ev_no_bet_outcome_not_found();
    case PredictionSkip.OUTCOME_AMBIGUOUS:
      return t.ev_no_bet_outcome_ambiguous();
    case PredictionSkip.NO_RULE:
      return t.ev_no_bet_no_rule();
    case PredictionSkip.RULE_NOT_DRAWN:
      return t.ev_no_bet_rule_not_drawn();
    case PredictionSkip.ODDS_TOO_LOW:
      return t.ev_no_bet_odds_too_low();
    case PredictionSkip.LOSS_COUNT_UNREAD:
      return t.ev_no_bet_loss_count_unread();
    case PredictionSkip.NOTHING_TO_WIN:
      return t.ev_no_bet_nothing_to_win();
    case PredictionSkip.LOSS_LIMIT:
      return t.ev_no_bet_loss_limit();
    case PredictionSkip.BET_FAILED:
      return t.ev_no_bet_bet_failed();
    case undefined:
      return undefined;
  }
};

type EventLinkTargetType = LinkTargetType | null;

const foundCampaign = (event: MinerEventType): CampaignType | undefined => {
  const id = event.context.campaign_id;
  const owner = account(event.account_id);

  return id === undefined ? undefined : owner ? campaignOf(owner, id) : catalogueCampaign(id);
};

const campaignSheet = (event: MinerEventType): EventLinkTargetType => {
  const campaign = foundCampaign(event);
  const accountId = account(event.account_id)?.id ?? null;

  return campaign ? { open: () => openCampaignSheet(campaign, accountId) } : null;
};

// ! The picture of a Drop, a badge or a channel's own reward, beside its name in the sentence.
const rewardPicture = ({ context }: MinerEventType): TextPictureType | undefined =>
  tilePicture(context.reward, context.reward_color);

// ! Beside its Drop, only a picture of its own: its first reward's would be the Drop's again.
const campaignNamePicture = (event: MinerEventType): TextPictureType | undefined => {
  const campaign = foundCampaign(event);
  const image = event.context.drop_name ? campaignOwnImage : campaignPicture;

  return tilePicture(campaign && image(campaign));
};

const badgeSheet = (event: MinerEventType): EventLinkTargetType => {
  const key = event.context.badge_key;
  const badge = badgeList.badges.find((item) => badgeKey(item.set_id, item.version_id) === key);
  const accountId = account(event.account_id)?.id ?? null;

  return badge ? { open: () => openBadgeSheet(badge, accountId) } : null;
};

export type EventTextOptionsType = {
  channelShown: boolean;
  // ! Off where nothing may be a link (a chart's tooltip): each name keeps its picture.
  linked: boolean;
  // ! An event's game stands in its own column (`eventGame`) where the surface
  // has one; anywhere else (a toast, a chart's tooltip) the sentence names it.
  gameShown: boolean;
};

// ! The sentences that name their own account: their row never repeats the account under them.
export const eventNamesAccount = (event: MinerEventType): boolean =>
  event.kind === EventKind.LOGIN_COMPLETED ||
  event.kind === EventKind.LOGIN_REFRESHED ||
  event.context.notice === Notice.REVOKE_UNCONFIRMED;

// ! A channel's own badge shows in no other chat: its name, or its event's, never stands without
// that in a sentence, but in the one of a badge obtained, which says it itself. `name` and
// `channel` come marked, bold or linked.
const withItsChat = (
  { kind, context }: MinerEventType,
  name: string,
  channel: string | undefined,
): string =>
  channel && context.creator_badge && kind !== EventKind.CREATOR_BADGE_OBTAINED
    ? t.ev_creator_badge_named({ name, channel })
    : name;

// ! Watched to the end, or given without a watch: only its claim was missing.
const badgeUnclaimed = ({ context }: MinerEventType): boolean =>
  (context.current ?? 0) >= (context.required ?? 0);

export const eventText = (
  event: MinerEventType,
  { channelShown, linked, gameShown }: EventTextOptionsType,
): SentenceType => {
  const context = event.context;
  const links: TextLinkType[] = [];
  const people: TextPersonType[] = [];
  const categories: TextCategoryType[] = [];

  const marked = (label: string, target: EventLinkTargetType, picture?: TextPictureType): string =>
    target
      ? linkMarker(links.push({ label, ...target, picture }) - 1)
      : picturedName(label, picture, categories);

  // ! What a channel's own badge can be, or its event.
  const named = (
    label: string | undefined,
    target: EventLinkTargetType,
    picture?: TextPictureType,
  ): string | undefined =>
    label === undefined ? undefined : withItsChat(event, marked(label, target, picture), channel);

  const bold = (value: string | number | undefined): string | undefined =>
    value === undefined ? undefined : strong(typeof value === "number" ? number(value) : value);

  const amount = (value: number): string => points(value, context.channel);

  const campaignTarget = linked ? campaignSheet(event) : null;
  const channelName = context.channel_name ?? context.channel;
  const channel = channelName
    ? personMarker(
        people.push({
          name: channelName,
          avatar: context.avatar,
          channel: (linked && context.channel) || null,
        }) - 1,
      )
    : "";
  const reward = rewardPicture(event);
  const drop = named(context.drop_name, campaignTarget, reward);
  // ! Beside its Drop, a campaign is no second link to the same sheet.
  const campaign = named(
    context.campaign_name,
    drop && !context.creator_badge ? null : campaignTarget,
    campaignNamePicture(event),
  );
  const badge = named(
    context.badge,
    context.creator_badge ? campaignTarget : linked ? badgeSheet(event) : null,
    reward,
  );
  const fallback = escapeEmphasis(event.title);

  const channelOnly = ([short, long]: ShortLongTextType): string =>
    channel ? (channelShown ? short() : long({ channel })) : fallback;

  const pick = <A extends object>(
    [short, long]: [(args: A) => string, (args: A & { channel: string }) => string],
    args: A,
  ): string => (channel ? (channelShown ? short(args) : long({ ...args, channel })) : fallback);

  const noticeText = (): string | undefined => {
    switch (context.notice) {
      case undefined:
        return undefined;
      case Notice.SESSION_VALID_AGAIN:
        return t.ev_session_valid_again();
      case Notice.SESSION_RENEWED:
        return t.ev_session_renewed();
      case Notice.LIVE_UPDATES_FALLBACK:
        return context.required === undefined
          ? undefined
          : t.ev_live_updates_fallback({ minutes: bold(context.required) ?? "" });
      case Notice.LIVE_UPDATES_BACK:
        return t.ev_live_updates_back();
      case Notice.LIVE_UPDATES_REFUSED:
        return context.live_update === undefined
          ? undefined
          : t.ev_live_updates_refused({
              update: strong(LIVE_UPDATE_LABELS[context.live_update]()),
              code: strong(context.refusals?.at(0) ?? ""),
            });
      case Notice.LIVE_CONNECTION_REFUSED:
        return t.ev_live_connection_refused();
      case Notice.CHANNEL_RENAMED:
        return channel && context.previous_channel
          ? t.ev_channel_renamed({ previous: strong(context.previous_channel), channel })
          : undefined;
      case Notice.CHANNEL_GONE:
        return channel ? t.ev_channel_gone({ channel }) : undefined;
      case Notice.CHANNEL_BANNED:
        return channelOnly([t.ev_channel_banned_short, t.ev_channel_banned]);
      case Notice.CHANNEL_TIMED_OUT:
        return context.required === undefined
          ? undefined
          : pick([t.ev_channel_timed_out_short, t.ev_channel_timed_out], {
              minutes: bold(context.required) ?? "",
            });
      case Notice.GOAL_RESUMED:
        return context.balance === undefined || context.points === undefined
          ? undefined
          : pick([t.ev_goal_resumed_short, t.ev_goal_resumed], {
              balance: namedPoints(context.balance, context.channel),
              goal: amount(context.points),
            });
      case Notice.DROP_ALREADY_CLAIMED:
        return drop ? t.ev_drop_already_claimed({ drop }) : undefined;
      case Notice.CLAIM_NEEDS_LINK:
        return drop && context.status
          ? t.ev_claim_needs_link({ drop, status: strong(context.status) })
          : undefined;
      case Notice.CLAIM_NOT_IN_INVENTORY:
        return drop ? t.ev_claim_not_in_inventory({ drop }) : undefined;
      case Notice.BET_FAILED:
        return channelOnly([t.ev_bet_failed_short, t.ev_bet_failed]);
      case Notice.BET_TERMS_NOT_ACCEPTED:
        return t.ev_bet_terms_not_accepted();
      case Notice.BET_REGION_LOCKED:
        return t.ev_bet_region_locked();
      case Notice.REVOKE_UNCONFIRMED:
        return t.ev_revoke_unconfirmed({ login: strong(event.account_login) });
      case Notice.DROPS_WATCHED_ELSEWHERE:
        return channel ? t.ev_drops_watched_elsewhere({ channel }) : undefined;
      case Notice.DROPS_WATCHED_ELSEWHERE_ENDED:
        return t.ev_drops_watched_elsewhere_ended();
      case Notice.CREATOR_EVENT_UNSETTLED:
        return channel && badge ? t.ev_creator_event_unsettled({ channel, badge }) : undefined;
      case Notice.CLOCK_SKEW:
        return context.required === undefined
          ? undefined
          : t.ev_clock_skew({ minutes: bold(context.required) ?? "" });
      case Notice.KEEP_AWAKE_REFUSED:
        return t.ev_keep_awake_refused();
    }
  };

  const text = ((): string => {
    const notice = noticeText();

    if (notice !== undefined) {
      return notice;
    }

    switch (event.kind) {
      case EventKind.WATCH_STARTED:
        if (campaign) {
          return pick([t.ev_watch_drop_short, t.ev_watch_drop], { campaign });
        }

        if (!context.watch_reason) {
          return fallback;
        }

        return channelOnly(WATCH_POINTS_TEXTS[context.watch_reason]);
      case EventKind.WATCH_STOPPED:
        return channelOnly([t.ev_watch_stopped_short, t.ev_watch_stopped]);
      case EventKind.DROP_CLAIMED:
        return drop && campaign ? t.ev_drop_claimed({ drop, campaign }) : fallback;
      case EventKind.DROP_READY:
      case EventKind.CAMPAIGN_READY: {
        const drops = bold(context.count ?? 1) ?? "";
        const time = strong(relativeTime(context.ends_at, new Date(event.at).getTime()));

        if (context.reminder) {
          return drop
            ? t.ev_drop_ready_reminder({ drop, time })
            : t.ev_drops_ready_reminder({ drops, time });
        }

        if (!campaign) {
          return t.ev_drops_ready_many({ drops });
        }

        if (drop) {
          return t.ev_drop_ready({ drop, campaign });
        }

        return event.kind === EventKind.CAMPAIGN_READY
          ? t.ev_campaign_ready({ drops, campaign })
          : t.ev_drops_ready({ drops, campaign });
      }
      case EventKind.CAMPAIGN_FINISHED:
        return campaign ? t.ev_campaign_finished({ campaign }) : fallback;
      case EventKind.CREATOR_BADGE_OBTAINED:
        return badge && channel ? t.ev_creator_badge_obtained({ badge, channel }) : fallback;
      case EventKind.CREATOR_BADGE_READY:
        if (!badge) {
          return fallback;
        }

        return context.reminder
          ? t.ev_drop_ready_reminder({
              drop: badge,
              time: strong(relativeTime(context.ends_at, new Date(event.at).getTime())),
            })
          : t.ev_creator_badge_ready({ badge });
      case EventKind.CREATOR_BADGE_LOST:
        if (!badge || !channel) {
          return fallback;
        }

        return badgeUnclaimed(event)
          ? t.ev_creator_badge_unclaimed({ badge, channel })
          : t.ev_creator_badge_lost({
              badge,
              channel,
              current: bold(context.current) ?? "",
              required: bold(context.required) ?? "",
            });
      case EventKind.CAMPAIGN_SET_ASIDE:
        return campaign && context.set_aside_until && context.required !== undefined
          ? t.ev_campaign_set_aside({
              campaign,
              minutes: bold(context.required) ?? "",
              retryTime: strong(
                relativeTime(context.set_aside_until, new Date(event.at).getTime()),
              ),
            })
          : fallback;
      case EventKind.CAMPAIGN_RETRIED:
        return campaign ? t.ev_campaign_retried({ campaign }) : fallback;
      case EventKind.OWNED_CAMPAIGN_UNFINISHABLE:
        if (!campaign) {
          return fallback;
        }

        return gameShown || !context.category
          ? t.ev_owned_unfinishable({ campaign })
          : t.ev_owned_unfinishable_game({
              campaign,
              game: categoryMarker(
                categories.push(
                  textCategory({
                    name: context.category,
                    box_art_url: context.art,
                    slug: context.category_slug,
                  }),
                ) - 1,
              ),
            });
      case EventKind.DROP_UNLINKED:
        return drop && campaign ? t.ev_drop_unlinked({ drop, campaign }) : fallback;
      case EventKind.CAMPAIGN_UNLINKED: {
        const texts = context.farm_row && CAMPAIGN_UNLINKED_TEXTS[context.farm_row];

        if (!campaign || !texts) {
          return fallback;
        }

        return gameShown || !context.category
          ? texts.line({ campaign })
          : texts.lineWithGame({
              campaign,
              game: categoryMarker(
                categories.push(
                  textCategory({
                    name: context.category,
                    box_art_url: context.art,
                    slug: context.category_slug,
                  }),
                ) - 1,
              ),
            });
      }
      case EventKind.SUPPORT_REDEEMED:
        return context.reward_title && context.points !== undefined
          ? t.ev_support_redeemed({
              reward: picturedName(context.reward_title, reward, categories),
              points: amount(context.points),
            })
          : fallback;
      case EventKind.SUPPORT_REDEEM_REFUSED:
        return context.reward_title
          ? t.ev_support_redeem_refused({
              reward: picturedName(context.reward_title, reward, categories),
              code: reasonsLabel(context.refusals ?? [], []),
            })
          : fallback;
      case EventKind.DROP_PROGRESS:
        if (context.current === undefined || context.required === undefined) {
          return fallback;
        }

        return drop
          ? t.ev_drop_progress({
              drop,
              current: bold(context.current) ?? "",
              required: bold(context.required) ?? "",
            })
          : t.ev_drop_progress_unknown({
              current: bold(context.current) ?? "",
              required: bold(context.required) ?? "",
            });
      case EventKind.ERROR:
        if (context.error_code) {
          return describeCode(context.error_code);
        }

        if (context.lane && drop) {
          return t.ev_lane_equip_failed({ drop });
        }

        if (badge && drop) {
          return t.ev_badge_equip_failed({ badge, drop });
        }

        return drop && context.drop_id && context.status
          ? t.ev_claim_refused({ drop, status: strong(context.status) })
          : fallback;
      case EventKind.BONUS_CLAIMED:
        return channelOnly([t.ev_bonus_short, t.ev_bonus]);
      case EventKind.POINTS_EARNED: {
        if (context.earned === undefined) {
          return fallback;
        }

        const reason = context.reason;

        if (reason !== undefined && POINTS_EARNED_REASON_TEXT.has(reason)) {
          return pick([t.ev_points_reason_short, t.ev_points_reason], {
            count: context.earned,
            points: amount(context.earned),
            reason: reasonLabel(reason),
          });
        }

        return pick([t.ev_points_short, t.ev_points], {
          count: context.earned,
          points: amount(context.earned),
        });
      }
      case EventKind.POINTS_SPENT: {
        if (context.spent !== undefined) {
          return pick([t.ev_points_spent_short, t.ev_points_spent], {
            count: context.spent,
            points: amount(context.spent),
          });
        }

        if (context.balance === undefined) {
          return fallback;
        }

        return pick([t.ev_points_spent_balance_short, t.ev_points_spent_balance], {
          balance: namedPoints(context.balance, context.channel),
        });
      }
      case EventKind.REWARD_REDEEMED: {
        if (!context.reward_title || context.count === undefined) {
          return fallback;
        }

        const sent = context.sent ?? 0;
        const parts = {
          rewardCount: bold(context.count) ?? "",
          reward: picturedName(context.reward_title, reward, categories),
          points: amount(context.spent ?? 0),
        };

        return sent === context.count
          ? pick([t.ev_rewards_redeemed_short, t.ev_rewards_redeemed], {
              ...parts,
              sent,
              formattedSent: bold(sent) ?? "",
            })
          : pick([t.ev_rewards_redeemed_partial_short, t.ev_rewards_redeemed_partial], {
              ...parts,
              sent: bold(sent) ?? "",
              total: bold(context.count) ?? "",
            });
      }
      case EventKind.STREAM_ONLINE:
        return channelOnly([t.ev_online_short, t.ev_online]);
      case EventKind.STREAM_OFFLINE:
        return channelOnly([t.ev_offline_short, t.ev_offline]);
      case EventKind.RAID_JOINED:
        return channelOnly([t.ev_raid_short, t.ev_raid]);
      case EventKind.MOMENT_CLAIMED:
        return channelOnly([t.ev_moment_short, t.ev_moment]);
      case EventKind.PREDICTION_PLACED: {
        if (context.points === undefined) {
          return fallback;
        }

        return pick([t.ev_bet_placed_short, t.ev_bet_placed], {
          count: context.points,
          points: amount(context.points),
          outcome: bold(context.outcome) ?? "",
        });
      }
      case EventKind.PREDICTION_SKIPPED: {
        const reason = noBetReason(context, context.channel);

        return reason ? pick([t.ev_no_bet_short, t.ev_no_bet], { reason }) : fallback;
      }
      case EventKind.BETTING_STOPPED:
        return context.points === undefined
          ? fallback
          : pick([t.ev_betting_stopped_short, t.ev_betting_stopped], {
              points: amount(context.points),
            });
      case EventKind.PREDICTION_RESULT: {
        if (context.bet_result === BetResult.WIN) {
          const won = context.points_won ?? 0;

          return t.ev_bet_won({ count: won, points: amount(won) });
        }

        if (context.bet_result === BetResult.LOSE) {
          const lost = context.staked ?? 0;

          return t.ev_bet_lost({ count: lost, points: amount(lost) });
        }

        if (context.bet_result === BetResult.REFUND) {
          return t.ev_bet_refund();
        }

        return context.staked === undefined
          ? fallback
          : pick([t.ev_bet_unanswered_short, t.ev_bet_unanswered], {
              points: amount(context.staked),
            });
      }
      case EventKind.LOGIN_COMPLETED:
        return t.ev_login({ login: strong(context.account_name ?? event.account_login) });
      case EventKind.LOGIN_REFRESHED:
        return t.ev_login_refreshed({
          login: strong(context.account_name ?? event.account_login),
        });
      case EventKind.SESSION_EXPIRED:
        return t.ev_session_expired();
      case EventKind.UPDATE_AVAILABLE:
        return context.version
          ? t.ev_update_available({ version: strong(context.version) })
          : fallback;
      case EventKind.VERSION_UPDATED:
        return context.version && context.previous_version
          ? t.ev_version_updated({
              version: strong(context.version),
              previous: strong(context.previous_version),
            })
          : fallback;
      case EventKind.STREAK_RECOVERED:
        if (context.streak_save === StreakSave.CLIP) {
          return pick([t.ev_streak_saved_clip_short, t.ev_streak_saved_clip], {
            streak: bold(context.count) ?? "",
          });
        }

        if (context.streak_save === StreakSave.REPLAY) {
          return pick([t.ev_streak_saved_replay_short, t.ev_streak_saved_replay], {
            streak: bold(context.count) ?? "",
          });
        }

        return channelOnly([t.ev_streak_recovered_short, t.ev_streak_recovered]);
      case EventKind.MILESTONE_REACHED:
        if (context.points !== undefined) {
          return pick([t.ev_milestone_points_short, t.ev_milestone_points], {
            points: amount(context.points),
          });
        }

        if (context.count !== undefined) {
          return pick([t.ev_milestone_streak_short, t.ev_milestone_streak], {
            streak: bold(context.count) ?? "",
          });
        }

        return fallback;
      case EventKind.GOAL_CONTRIBUTED: {
        if (context.points === undefined) {
          return fallback;
        }

        return pick([t.ev_goal_contributed_short, t.ev_goal_contributed], {
          count: context.points,
          points: amount(context.points),
          goal: bold(context.goal) ?? "",
        });
      }
      case EventKind.CHAT_MENTION:
        if (!context.chatter) {
          return fallback;
        }

        return pick([t.ev_chat_mention_short, t.ev_chat_mention], {
          chatter: strong(context.chatter),
        });
      case EventKind.INFO:
        if (
          badge &&
          context.reason === DailyWatchReason.DAY_WATCHED &&
          context.current !== undefined &&
          context.required !== undefined
        ) {
          return t.ev_daily_watch_day({
            badge,
            done: bold(context.current) ?? "",
            days: bold(context.required) ?? "",
          });
        }

        if (badge && context.reason === BADGE_OBTAINED_REASON) {
          return t.ev_badge_obtained({ badge });
        }

        if (
          badge &&
          context.reason === DailyWatchReason.DAY_MISSED &&
          context.required !== undefined
        ) {
          return t.ev_daily_watch_missed({ badge, minutes: bold(context.required) ?? "" });
        }

        if (drop && context.reason === DailyWatchReason.BADGE_UNKNOWN) {
          return t.ev_daily_watch_unknown({ drop });
        }

        if (drop && badge && context.reason === DailyWatchReason.BADGE_ON_TWITCH) {
          return t.ev_daily_watch_on_twitch({ drop, badge });
        }

        if (drop && badge && context.reason === DailyWatchReason.BADGE_NOT_OWNED) {
          return t.ev_daily_watch_locked({ drop, badge });
        }

        if (context.lane && drop) {
          return t.ev_lane_equipped({ drop });
        }

        if (badge && drop) {
          return t.ev_badge_equipped({ badge, drop });
        }

        if (campaign && context.queue_block === QueueBlock.NO_LIVE_CHANNEL) {
          // ! A channel's own event has that channel alone, on any category.
          return context.creator_badge && channel
            ? t.ev_creator_event_offline({ campaign, channel })
            : t.ev_campaign_no_live_channel({ campaign });
        }

        if (campaign && context.queue_block === QueueBlock.RESCUE_FIRST) {
          return t.ev_campaign_rescue_first({ campaign });
        }

        if (campaign && context.queue_block === QueueBlock.NOT_OFFERED) {
          return t.ev_campaign_not_offered({ campaign });
        }

        if (campaign && context.queue_block === QueueBlock.EXCLUDED_CHANNELS) {
          return t.ev_campaign_channels_excluded({ campaign });
        }

        if (campaign && context.queue_block === QueueBlock.DROPS_HELD) {
          return t.ev_campaign_drops_held({ campaign });
        }

        if (campaign && context.points_pause === PointsPause.EXCLUDED) {
          return pick([t.ev_points_paused_excluded_short, t.ev_points_paused_excluded], {
            campaign,
          });
        }

        if (context.points_pause === PointsPause.OWN_CHANNEL) {
          return pick([t.ev_own_channel_skipped_short, t.ev_own_channel_skipped], {});
        }

        if (context.points_pause === PointsPause.POINTS_OFF) {
          return pick([t.ev_points_paused_off_short, t.ev_points_paused_off], {});
        }

        if (context.points_pause === PointsPause.STREAK_ONLY) {
          return pick([t.ev_points_paused_streak_short, t.ev_points_paused_streak], {});
        }

        if (context.streak_save) {
          return pick([t.ev_streak_unsaved_short, t.ev_streak_unsaved], {
            streak: bold(context.count) ?? "",
            reason: STREAK_SAVE_TEXTS[context.streak_save](),
          });
        }

        if (context.beside_fallback === BesideFallback.POINTS_FLAT && channel) {
          return t.beside_fallback_points({ channel });
        }

        if (context.beside_fallback === BesideFallback.DROP_SLOW) {
          return t.beside_fallback_drop();
        }

        return campaign && context.queue_block === QueueBlock.ONE_CAMPAIGN_AT_A_TIME
          ? t.ev_campaign_waiting({ campaign })
          : fallback;
      case EventKind.PAUSED:
        if (context.pause_reason === PauseReason.QUIET_WINDOW) {
          return t.ev_paused_quiet_window();
        }

        if (context.pause_reason === PauseReason.UNREADABLE_PROXY) {
          return t.ev_paused_unreadable_proxy();
        }

        if (context.pause_until) {
          return t.ev_paused_scheduled({
            resumeTime: strong(relativeTime(context.pause_until, new Date(event.at).getTime())),
          });
        }

        return t.status_paused();
      case EventKind.RESUMED:
        return t.ev_resumed();
      case EventKind.STEAM_LINK_GONE:
        return context.steam_account
          ? t.ev_steam_link_gone({ steam: strong(context.steam_account) })
          : fallback;
      case EventKind.STEAM_LINK_TAKEN:
        return context.steam_account
          ? t.ev_steam_link_taken({ steam: strong(context.steam_account) })
          : fallback;
    }
  })();

  return { text, links, people, categories };
};

// ! An event as its toast tells it: one sentence led by the account (its picture inline), the
// names it is about bold, its game with its box art. Kinds that never toast read as in the Journal.
export const eventNotice = (event: MinerEventType): SentenceType => {
  const context = event.context;
  const people: TextPersonType[] = [
    {
      name: context.account_name ?? event.account_login,
      avatar: context.account_avatar,
      channel: null,
    },
  ];
  const categories: TextCategoryType[] = [];
  const links: TextLinkType[] = [];
  const target = campaignSheet(event);
  const who = personMarker(0);
  const channelName = context.channel_name ?? context.channel;
  // ! A channel shows as the channel itself: its picture and its link to its page.
  const channel = channelName
    ? personMarker(
        people.push({
          name: channelName,
          avatar: context.avatar,
          channel: context.channel ?? null,
        }) - 1,
      )
    : "";
  // ! A campaign or its Drop named in a toast opens the campaign's sheet, its picture beside it.
  const named = (label: string, picture: TextPictureType | undefined): string =>
    withItsChat(
      event,
      target
        ? linkMarker(links.push({ label, ...target, picture }) - 1)
        : picturedName(label, picture, categories),
      channel,
    );
  const reward = rewardPicture(event);
  const drop = context.drop_name ? named(context.drop_name, reward) : "";
  const campaign = context.campaign_name
    ? named(context.campaign_name, campaignNamePicture(event))
    : "";

  // ! Its box art is listed only where a sentence names it.
  const gameMarker = (): string =>
    context.category
      ? categoryMarker(
          categories.push(
            textCategory({
              name: context.category,
              box_art_url: context.art,
              slug: context.category_slug,
            }),
          ) - 1,
        )
      : "";

  const text = ((): string | undefined => {
    switch (event.kind) {
      case EventKind.DROP_CLAIMED: {
        if (!drop || !campaign) {
          return undefined;
        }

        const game = gameMarker();

        return game
          ? t.ev_notice_drop_claimed({ account: who, drop, campaign, game })
          : t.ev_notice_drop_claimed_no_game({ account: who, drop, campaign });
      }
      case EventKind.DROP_READY:
      case EventKind.CAMPAIGN_READY: {
        const drops = strong(number(context.count ?? 1));
        const time = strong(relativeTime(context.ends_at, new Date(event.at).getTime()));

        if (context.reminder) {
          return drop
            ? t.ev_notice_drop_ready_reminder({ account: who, drop, time })
            : t.ev_notice_drops_ready_reminder({ account: who, drops, time });
        }

        if (drop && campaign && context.category) {
          return t.ev_notice_drop_ready({ account: who, drop, campaign, game: gameMarker() });
        }

        if (!campaign || drop) {
          return t.ev_notice_drops_ready_many({ account: who, drops });
        }

        return event.kind === EventKind.CAMPAIGN_READY
          ? t.ev_notice_campaign_ready({ account: who, drops, campaign })
          : t.ev_notice_drops_ready({ account: who, drops, campaign });
      }
      case EventKind.CREATOR_BADGE_OBTAINED:
        return context.badge && channel
          ? t.ev_notice_creator_badge_obtained({
              account: who,
              badge: named(context.badge, reward),
              channel,
            })
          : undefined;
      case EventKind.CREATOR_BADGE_READY:
        if (!context.badge) {
          return undefined;
        }

        return context.reminder
          ? t.ev_notice_creator_badge_ready_reminder({
              account: who,
              badge: named(context.badge, reward),
              time: strong(relativeTime(context.ends_at, new Date(event.at).getTime())),
            })
          : t.ev_notice_creator_badge_ready({
              account: who,
              badge: named(context.badge, reward),
            });
      case EventKind.CREATOR_BADGE_LOST:
        if (!context.badge || !channel) {
          return undefined;
        }

        return badgeUnclaimed(event)
          ? t.ev_notice_creator_badge_unclaimed({
              account: who,
              badge: named(context.badge, reward),
              channel,
            })
          : t.ev_notice_creator_badge_lost({
              account: who,
              badge: named(context.badge, reward),
              channel,
              current: strong(number(context.current ?? 0)),
              required: strong(number(context.required ?? 0)),
            });
      case EventKind.DROP_UNLINKED:
        return drop && campaign
          ? t.ev_notice_drop_unlinked({ account: who, drop, campaign })
          : undefined;
      case EventKind.CAMPAIGN_UNLINKED: {
        const texts = context.farm_row && CAMPAIGN_UNLINKED_TEXTS[context.farm_row];

        return campaign && texts ? texts.notice({ account: who, campaign }) : undefined;
      }
      case EventKind.LOGIN_COMPLETED:
        return t.ev_notice_login({ account: who });
      case EventKind.LOGIN_REFRESHED:
        return t.ev_notice_login_refreshed({ account: who });
      case EventKind.SESSION_EXPIRED:
        return t.ev_notice_session_expired({ account: who });
      case EventKind.CHAT_MENTION: {
        if (!context.chatter || !channel) {
          return undefined;
        }

        const chatter = strong(context.chatter);

        // ! The message as it was written, its length capped by Twitch: a long one makes a tall toast.
        return event.detail
          ? t.ev_notice_chat_mention_message({
              chatter,
              account: who,
              channel,
              message: escapeEmphasis(event.detail),
            })
          : t.ev_notice_chat_mention({ chatter, account: who, channel });
      }
      case EventKind.SUPPORT_REDEEMED:
        return context.reward_title && context.points !== undefined
          ? t.ev_notice_support_redeemed({
              account: who,
              reward: picturedName(context.reward_title, reward, categories),
              points: pointsAmount(context.points, context.channel),
            })
          : undefined;
      case EventKind.SUPPORT_REDEEM_REFUSED:
        return context.reward_title
          ? t.ev_notice_support_refused({
              account: who,
              reward: picturedName(context.reward_title, reward, categories),
              code: reasonsLabel(context.refusals ?? [], []),
            })
          : undefined;
      default:
        return undefined;
    }
  })();

  return text === undefined
    ? eventText(event, { channelShown: false, linked: false, gameShown: false })
    : { text, links, people, categories };
};
