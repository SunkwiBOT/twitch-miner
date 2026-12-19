<script lang="ts">
  import type { StreamerViewType } from "../lib/bindings/StreamerViewType";
  import { number } from "../lib/format.utils";
  import { t } from "../lib/i18n/i18n.svelte";
  import { IconName } from "../lib/icons.constants";
  import { ticker } from "../lib/state/ticker.svelte";
  import { strong } from "../lib/text.utils";
  import { relativeTime } from "../lib/time/time.utils";
  import Icon from "../components/ui/Icon.svelte";
  import PointsBalance from "../components/ui/PointsBalance.svelte";
  import RichText from "../components/ui/RichText.svelte";
  import type { BalanceAlign } from "../components/ui/ui.constants";

  type StreamerBalancePropsType = { view: StreamerViewType; align: BalanceAlign };

  let { view, align }: StreamerBalancePropsType = $props();

  const streak = $derived(view.points.streak?.count);
</script>

{#snippet streakCount()}{#if streak !== undefined}<span
      class="inline-flex items-center gap-0.5 font-semibold text-foreground"
    >
      <span aria-hidden="true">{number(streak)}</span><Icon
        name={IconName.WATCH_STREAK}
        size={13}
        class="-translate-y-px"
      /><span class="sr-only">{t.streamer_streak({ streakCount: number(streak) })}</span>
    </span>{/if}{/snippet}

<PointsBalance
  balance={view.points.balance}
  earned={view.points.earned_session}
  extra={streak === undefined ? undefined : streakCount}
  {align}
>
  {#if view.points.last_bonus_at}<RichText
      text={t.streamer_last_bonus({
        lastBonusTime: strong(relativeTime(view.points.last_bonus_at, ticker.now)),
      })}
    />{/if}
</PointsBalance>
