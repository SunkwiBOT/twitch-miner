<script lang="ts">
  import { fetchSupportReward, redeemSupport } from "../../../platform/client";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { ErrorApiMessage } from "../../../lib/bindings/ErrorApiMessage";
  import { SupportRedeemOutcome } from "../../../lib/bindings/SupportRedeemOutcome";
  import type { SupportRewardViewType } from "../../../lib/bindings/SupportRewardViewType";
  import { describeCode, isLogged, toApiError } from "../../../lib/errors/errors.utils";
  import { points } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { reasonsLabel } from "../../../lib/spam/spam.utils";
  import { ActivityPace, startActivityTimer } from "../../../lib/state/activity.svelte";
  import { accountPerson, personMarker, strong } from "../../../lib/text.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import ErrorLogsLink from "../../ui/ErrorLogsLink.svelte";
  import Notice from "../../ui/Notice.svelte";
  import RichText from "../../ui/RichText.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { NoticeTone } from "../../ui/ui.constants";

  const RECHECK_MS = 60_000;

  type SupportRedeemPropsType = {
    account: AccountSnapshotType;
    login: string;
    days: number;
    // ! Whether the button is offered: the bar full, and nothing redeemed by itself. The last
    // answer stays under the bar either way.
    offered: boolean;
  };

  let { account, login, days, offered }: SupportRedeemPropsType = $props();

  let reward = $state<SupportRewardViewType | null>(null);
  let answer = $state<{ tone: NoticeTone; text: string; logged?: boolean } | null>(null);

  let reading = $state(false);
  let asking = $state(false);
  let sending = $state(false);
  let changed = $state(false);

  const failure = (code: ErrorApiMessage) => ({
    tone: NoticeTone.DANGER,
    text: describeCode(code),
    logged: isLogged(code),
  });

  const blocked = $derived(reward?.blocked ? reasonsLabel([reward.blocked], []) : null);

  const id = $derived(account.id);

  const look = async (): Promise<void> => {
    try {
      reward = await fetchSupportReward(id);
    } catch (e: unknown) {
      // ! What is known stays: a confirmation may be open on it.
      return;
    }
  };

  // ! Asked of Twitch once the button shows, then every minute while the reward is blocked: a
  // paused or sold-out one greys the button before any click. A read that fails says nothing here,
  // the click tells it.
  $effect(() => {
    if (offered) {
      void look();
    }
  });

  $effect(() => {
    if (!offered) {
      return;
    }

    return startActivityTimer(
      RECHECK_MS,
      () => {
        if (blocked !== null) {
          void look();
        }
      },
      ActivityPace.REFRESH,
    );
  });

  const ask = async (): Promise<void> => {
    answer = null;
    changed = false;
    reading = true;

    try {
      reward = await fetchSupportReward(id);
      asking = !reward.blocked;
    } catch (error: unknown) {
      answer = failure(toApiError(error).code);
    } finally {
      reading = false;
    }
  };

  const send = async (): Promise<void> => {
    if (!reward || sending) {
      return;
    }

    const { cost, balance } = reward;

    sending = true;

    try {
      const { outcome, reward: now } = await redeemSupport({
        account_id: id,
        cost,
        balance,
      });

      reward = now;

      if (outcome === SupportRedeemOutcome.CHANGED) {
        changed = true;

        return;
      }

      asking = false;
      answer = {
        [SupportRedeemOutcome.REDEEMED]: {
          tone: NoticeTone.INFO,
          text: t.support_redeem_done({ days: strong(days), cost: points(cost, login) }),
        },
        [SupportRedeemOutcome.REFUSED]: {
          tone: NoticeTone.DANGER,
          text: t.support_redeem_refused({ reason: reasonsLabel([now.blocked ?? ""], []) }),
        },
        [SupportRedeemOutcome.UNKNOWN]: {
          tone: NoticeTone.WARNING,
          text: t.support_redeem_unknown(),
        },
      }[outcome];
    } catch (error: unknown) {
      asking = false;
      const { code } = toApiError(error);

      answer =
        code === ErrorApiMessage.SERVER_UNREACHABLE
          ? // ! The miner itself did not answer: Twitch may have been asked all the same.
            { tone: NoticeTone.WARNING, text: t.support_redeem_unknown() }
          : failure(code);
    } finally {
      sending = false;
    }
  };
</script>

{#if answer}
  <div aria-live="polite" data-support-answer>
    {#snippet logs()}<ErrorLogsLink accountId={account.id} />{/snippet}
    <Notice
      tone={answer.tone}
      text={answer.text}
      after={answer.logged ? logs : undefined}
      onclose={() => (answer = null)}
    />
  </div>
{/if}

{#if offered}
  <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5" data-support-redeem-now>
    <ActionButton
      icon={IconName.GIFT}
      label={t.support_redeem_now()}
      busyLabel={t.support_redeem_now()}
      busy={reading}
      disabled={blocked !== null}
      describedby={blocked ? "support-blocked" : undefined}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      onclick={ask}
    />
    {#if blocked}
      <span id="support-blocked" class="text-xs text-muted-foreground">
        <RichText text={blocked} />
      </span>
    {/if}
  </div>
{/if}

<ConfirmDialog
  open={asking}
  title={t.support_redeem_title()}
  text={reward
    ? t.support_redeem_text({
        account: personMarker(0),
        cost: points(reward.cost, login),
        days: strong(days),
        left: points(reward.balance - reward.cost, login),
      })
    : ""}
  people={[accountPerson(account)]}
  confirmLabel={t.support_redeem_confirm()}
  busyLabel={t.support_redeem_confirm()}
  confirmIcon={IconName.GIFT}
  confirmVariant={ButtonVariant.PRIMARY}
  busy={sending}
  onconfirm={send}
  oncancel={() => (asking = false)}
>
  {#snippet extra()}
    {#if changed}<Notice tone={NoticeTone.WARNING} text={t.support_redeem_changed()} />{/if}
  {/snippet}
</ConfirmDialog>
