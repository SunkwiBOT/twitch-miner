import { BetResult } from "../bindings/BetResult";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { DEMO_SPEED_MULTIPLIER } from "./demo.constants";
import { realChannelType } from "./demo-fixtures";
import { readDemoCatalogue } from "./demo-catalogue";
import { liveBadges, liveCampaigns, liveQuests } from "./demo-live";
import { REAL_BALANCE, realChannel, topPriorityCategories } from "./demo-accounts";
import { applyScenarioCatalogue } from "./demo-scenarios";
import {
  dropSlot,
  emit,
  farmedCampaign,
  firstUnclaimedDrop,
  progressFor,
  push,
} from "./demo-snapshot";
import { demo, iso, minesDrop, now } from "./demo-state";
import { DEMO_CATALOGUE_CADENCE_SECONDS } from "./catalogue-pace.constants";

// ! Distinct, toast-worthy live events beyond the constant points hum above: a channel points
// bonus, a followed streamer going live, a prediction won: one every `SPECIAL_EVENT_TICKS`
// ticks (minutes apart at the demo's own speed), rotated so two never land on the same tick.
const SPECIAL_EVENT_TICKS = 6;

const emitSpecialEvent = (): void => {
  const account = demo.accounts.find((a) => a.mining && a.settings.enabled) ?? demo.accounts[0];

  const kind = Math.floor(demo.specialEventTicks / SPECIAL_EVENT_TICKS) % 3;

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

    demo.olgaLive = true;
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
    const staked = 100 + (demo.eventSeq % 400);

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
        outcome: "Yes",
        odds: 1.8,
        bet_result: BetResult.WIN,
        points_won: Math.round(staked * 1.8),
        staked,
      },
    );
  }
};
export const tick = (): void => {
  let changed = false;

  for (const account of demo.accounts) {
    if (!account.mining || !account.settings.enabled) {
      continue;
    }

    // ! Drop progress: every tick, `DEMO_SPEED_MULTIPLIER` times faster than a real account.
    const active = minesDrop(account) ? firstUnclaimedDrop(account) : null;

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
            state.claimedAt = now();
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
                category: active.campaign.category.name,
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

    // ! Points: every tick (`DEMO_SPEED_MULTIPLIER`'s visible cadence), on the account's own
    // watched channel so the Journal's Channel column is never empty for this event.
    const earningSlot = account.pointsSlots.at(0) ?? (active ? null : null);
    const earningChannel = earningSlot?.channel ?? dropSlot(account)?.channel;

    if (earningChannel) {
      const earned = (5 + (demo.eventSeq % 20)) * DEMO_SPEED_MULTIPLIER;
      // ! On from the channel's last journaled balance (the journal is newest first), so its
      // curve goes on where the seeded history left it.
      const lastBalance = demo.journal.find(
        (event) =>
          event.account_id === account.id &&
          event.context.channel === earningChannel.login &&
          event.context.balance !== undefined,
      )?.context.balance;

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
          balance:
            lastBalance === undefined
              ? (REAL_BALANCE[earningChannel.login] ?? 1_000) + account.stats.points_earned
              : lastBalance + earned,
        },
      );
      changed = true;
    }
  }

  demo.specialEventTicks += 1;

  if (demo.specialEventTicks % SPECIAL_EVENT_TICKS === 0) {
    emitSpecialEvent();
  }

  if (changed) {
    push();
  }
};

export const loadLiveData = async (): Promise<void> => {
  const readAt = iso(now());

  try {
    const catalogue = await readDemoCatalogue(now());
    const live = liveCampaigns(catalogue, now());
    const badges = liveBadges(catalogue);

    demo.catalogCampaigns = live.campaigns;
    demo.liveChannelsByCampaignId = live.liveChannelsByCampaignId;
    demo.badgesList = badges;
    demo.questsList = liveQuests(catalogue);

    if (!demo.liveAccountsSeeded) {
      demo.liveAccountsSeeded = true;

      const priorityCategories = topPriorityCategories(demo.catalogCampaigns);

      for (const account of demo.accounts) {
        account.settings.farm.priority_categories = priorityCategories;
        // ! Drops the order the account was built with: `queueFor` (the account's own live
        // queue) now supplies the natural order, `miningOrder()` falls back to it untouched.
        account.settings.farm.campaign_order = [];
      }
    }

    applyScenarioCatalogue(farmedCampaign);
  } catch (e: unknown) {
    // ! A host's catalogue of an unexpected shape: keep the campaigns already shown, never an
    // error banner in the demo.
  } finally {
    demo.catalogMeta = {
      read_at: readAt,
      updated_at: readAt,
      fetched_at: readAt,
      interval_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
      cadence_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
    };
    demo.badgesMeta = {
      read_at: readAt,
      updated_at: readAt,
      fetched_at: readAt,
      interval_seconds: 300,
      next_manual_refresh_at: readAt,
    };
    push();
  }
};
