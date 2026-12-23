<script lang="ts">
  import { fetchSupportReward, redeemSupport } from "../../../platform/client";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { ErrorApiMessage } from "../../../lib/bindings/ErrorApiMessage";
  import { SupportRedeemOutcome } from "../../../lib/bindings/SupportRedeemOutcome";
  import type { SupportRewardViewType } from "../../../lib/bindings/SupportRewardViewType";
  import { describeError, toApiError } from "../../../lib/errors/errors.utils";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { reasonsLabel } from "../../../lib/spam/spam.utils";
  import { accountPerson, personMarker, strong } from "../../../lib/text.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import Notice from "../../ui/Notice.svelte";
  import RichText from "../../ui/RichText.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { NoticeTone } from "../../ui/ui.constants";

  const RECHECK_MS = 60_000;

  type SupportRedeemPropsType = {
    account: AccountSnapshotType;
    days: number;
    // ! Whether the button is offered: the bar full, and nothing redeemed by itself. The last
    // answer stays under the bar either way.
    offered: boolean;
  };

  let { account, days, offered }: SupportRedeemPropsType = $props();

  let reward = $state<SupportRewardViewType | null>(null);
  let answer = $state<{ tone: NoticeTone; text: string } | null>(null);
  let reading = $state(false);
  let asking = $state(false);
  let sending = $state(false);
  let changed = $state(false);

  const blocked = $derived(reward?.blocked ? reasonsLabel([reward.blocked], []) : null);

  const id = $derived(account.id);

  // ! Asked of Twitch once the button shows, then every minute while the reward is blocked: a
  // paused or sold-out one greys the button before any click. A read that fails says nothing here,
  // the click tells it.
  $effect(() => {
    if (!offered) {
      return;
    }

    const look = async (): Promise<void> => {
      reward = await fetchSupportReward(id).catch(() => null);
    };

    void look();

    const again = setInterval(() => {
      if (blocked !== null) {
        void look();
      }
    }, RECHECK_MS);

    return () => clearInterval(again);
  });

  const ask = async (): Promise<void> => {
    answer = null;
    changed = false;
    reading = true;

    try {
      reward = await fetchSupportReward(id);
      asking = !reward.blocked;
    } catch (error: unknown) {
      answer = { tone: NoticeTone.DANGER, text: describeError(error) };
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
          text: t.support_redeem_done({ days: strong(days), cost: strong(number(cost)) }),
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
      // ! The miner itself did not answer: Twitch may have been asked all the same.
      answer =
        toApiError(error).code === ErrorApiMessage.SERVER_UNREACHABLE
          ? { tone: NoticeTone.WARNING, text: t.support_redeem_unknown() }
          : { tone: NoticeTone.DANGER, text: describeError(error) };
    } finally {
      sending = false;
    }
  };
</script>

{#if answer}
  <div aria-live="polite" data-support-answer>
    <Notice tone={answer.tone} text={answer.text} onclose={() => (answer = null)} />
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
        cost: strong(number(reward.cost)),
        days: strong(days),
        left: strong(number(reward.balance - reward.cost)),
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
