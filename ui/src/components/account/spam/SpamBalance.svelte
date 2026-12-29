<script lang="ts">
  import { number, points } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import {
    BALANCE_ICON_CLASSES,
    BALANCE_ICONS,
    BalanceTracking,
  } from "../../../lib/spam/spam.constants";
  import { BALANCE_HINTS, changedAgo } from "../../../lib/spam/spam.utils";
  import { plainText, strong } from "../../../lib/text.utils";
  import Icon from "../../ui/Icon.svelte";
  import PointsAmount from "../../ui/PointsAmount.svelte";
  import PointsIcon from "../../ui/PointsIcon.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Tip from "../../ui/Tip.svelte";
  import { IconName } from "../../../lib/icons.constants";

  type SpamBalancePropsType = {
    login: string;
    balance: number;
    changedAt: string;
    tracking: BalanceTracking;
    free: boolean;
    now: number;
  };

  let { login, balance, changedAt, tracking, free, now }: SpamBalancePropsType = $props();

  const status = $derived.by(() => {
    switch (tracking) {
      case BalanceTracking.LIVE:
        return t.spam_balance_changed({ updatedTime: strong(changedAgo(changedAt, now)) });
      case BalanceTracking.FAILING:
        return t.spam_balance_failing();
    }
  });
</script>

<span class="flex shrink-0 flex-col items-end gap-0.5 text-right">
  <span
    class="inline-flex items-center gap-1.5 text-xl leading-tight font-semibold tabular-nums"
    role="img"
    aria-label={free
      ? t.spam_balance_unlimited()
      : plainText(t.points_balance({ points: points(balance, login) }))}
  >
    {#if free}<PointsIcon {login} /><Icon name={IconName.INFINITY} size={22} />{:else}<PointsAmount
        text={number(balance)}
        {login}
        named
      />{/if}
  </span>
  <Tip text={BALANCE_HINTS[tracking]()}>
    {#snippet children(props)}
      <button
        {...props}
        type="button"
        class="inline-flex cursor-help items-center gap-1.5 text-xs text-muted-foreground"
      >
        <Icon name={BALANCE_ICONS[tracking]} size={12} class={BALANCE_ICON_CLASSES[tracking]} />
        <RichText text={status} />
      </button>
    {/snippet}
  </Tip>
</span>
