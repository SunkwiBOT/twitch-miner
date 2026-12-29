<script lang="ts">
  import type { StreamerViewType } from "../lib/bindings/StreamerViewType";
  import { number } from "../lib/format.utils";
  import { t } from "../lib/i18n/i18n.svelte";
  import { IconName } from "../lib/icons.constants";
  import { ticker } from "../lib/state/ticker.svelte";
  import { liveAgo } from "../lib/time/time.utils";
  import { plainText, strong } from "../lib/text.utils";
  import FigureTip from "../components/ui/FigureTip.svelte";
  import Icon from "../components/ui/Icon.svelte";
  import PointsBalance from "../components/ui/PointsBalance.svelte";
  import LiveText from "../components/ui/LiveText.svelte";
  import { BalanceAlign } from "../components/ui/ui.constants";

  type StreamerBalancePropsType = { view: StreamerViewType; align: BalanceAlign };

  let { view, align }: StreamerBalancePropsType = $props();

  const streak = $derived(view.points.streak?.count);
  const streakHint = $derived(
    streak === undefined
      ? ""
      : t.streamer_streak_hint({ count: streak, streak: strong(number(streak)) }),
  );
</script>

{#snippet streakCount()}{#if streak !== undefined}<FigureTip text={streakHint}>
      <span class="inline-flex items-center gap-0.5 font-semibold text-foreground">
        <span aria-hidden="true">{number(streak)}</span><Icon
          name={IconName.WATCH_STREAK}
          size={13}
          class="-translate-y-px"
        /><span class="sr-only">
          {plainText(streakHint)}
        </span>
      </span>
    </FigureTip>{/if}{/snippet}

<PointsBalance
  login={view.login}
  balance={view.points.balance}
  earned={view.points.earned_session}
  extra={streak === undefined ? undefined : streakCount}
  {align}
>
  {#if view.points.last_bonus_at}<LiveText
      live={liveAgo(view.points.last_bonus_at, ticker.now, (lastBonusTime) =>
        t.streamer_last_bonus({ lastBonusTime }),
      )}
      class={align === BalanceAlign.END ? "justify-items-end" : undefined}
    />{/if}
</PointsBalance>
