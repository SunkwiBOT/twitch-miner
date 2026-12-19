<script lang="ts">
  import { PointsReason } from "../../../lib/bindings/PointsReason";
  import type { StreamerViewType } from "../../../lib/bindings/StreamerViewType";
  import PointsReasonBadge from "../../ui/PointsReasonBadge.svelte";

  type StreakAtRiskBadgePropsType = { view: StreamerViewType | undefined };

  let { view }: StreakAtRiskBadgePropsType = $props();
</script>

{#if view?.streak_at_risk}<PointsReasonBadge reason={PointsReason.STREAK_AT_RISK} />{/if}
