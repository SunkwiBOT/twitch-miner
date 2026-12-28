<script lang="ts">
  import { PointsReason } from "../../../lib/bindings/PointsReason";
  import type { StreamerViewType } from "../../../lib/bindings/StreamerViewType";
  import { STREAK_SAVE_TEXTS } from "../../../lib/points/streak-save.constants";
  import { PLATFORM_POINTS_REASONS } from "../../../platform/points-reasons";
  import Badge from "../../ui/Badge.svelte";

  type StreakAtRiskBadgePropsType = { view: StreamerViewType | undefined };

  let { view }: StreakAtRiskBadgePropsType = $props();

  const reason = PLATFORM_POINTS_REASONS[PointsReason.STREAK_AT_RISK];
</script>

{#if view?.streak_at_risk}
  <Badge
    text={reason.label()}
    meaning={reason.meaning}
    icon={reason.icon}
    hint={view.streak_save ? STREAK_SAVE_TEXTS[view.streak_save]() : reason.hint()}
  />
{/if}
