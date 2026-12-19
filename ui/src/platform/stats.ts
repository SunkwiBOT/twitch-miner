import type { Component } from "svelte";

import { BetResult } from "../lib/bindings/BetResult";
import { EventKind } from "../lib/bindings/EventKind";
import type { MinerEventType } from "../lib/bindings/MinerEventType";
import PredictionExport from "../components/stats/PredictionExport.svelte";
import PredictionHistoryNotice from "../components/stats/PredictionHistoryNotice.svelte";
import {
  ANNOTATION_KINDS,
  STATS_ANNOTATION_STYLES,
  type StatsAnnotationKindType,
} from "../components/stats/stats-annotations.constants";
import type {
  StatsActionPropsType,
  StatsCurveLegendEntryType,
  StatsCurveMarkerType,
  StatsTileViewType,
} from "../components/stats/stats.types";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";

export const PLATFORM_STATS_TILES: StatsTileViewType[] = [
  {
    key: "predictions",
    icon: IconName.TROPHY,
    label: () => t.stats_tile_predictions(),
    total: (stats) => stats?.predictions_won_total ?? 0,
    top: (stats) => stats?.top_predictions_streamer?.login,
  },
];

// ! The page header's own buttons, before the period.
export const PLATFORM_STATS_ACTIONS: Component<StatsActionPropsType>[] = [PredictionExport];

// ! Shown above the page's own content.
export const PLATFORM_STATS_NOTICE: Component<StatsActionPropsType>[] = [PredictionHistoryNotice];

const isSimpleAnnotationKind = (
  kind: EventKind,
): kind is Exclude<StatsAnnotationKindType, `${EventKind.PREDICTION_RESULT}_${BetResult}`> =>
  ANNOTATION_KINDS.has(kind);

// ! A prediction's result splits further by `bet_result`; the other marked kinds have one marker each.
export const curveMarker = (event: MinerEventType): StatsCurveMarkerType | null => {
  if (event.kind === EventKind.PREDICTION_RESULT) {
    return event.context.bet_result
      ? STATS_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${event.context.bet_result}`]
      : null;
  }

  return isSimpleAnnotationKind(event.kind) ? STATS_ANNOTATION_STYLES[event.kind] : null;
};

export const PLATFORM_CURVE_LEGEND: StatsCurveLegendEntryType[] = [
  {
    marker: STATS_ANNOTATION_STYLES[EventKind.STREAK_RECOVERED],
    label: () => t.stats_curve_legend_streak(),
  },
  {
    marker: STATS_ANNOTATION_STYLES[EventKind.RAID_JOINED],
    label: () => t.stats_curve_legend_raid(),
  },
  {
    marker: STATS_ANNOTATION_STYLES[EventKind.MOMENT_CLAIMED],
    label: () => t.stats_curve_legend_moment(),
  },
  {
    marker: STATS_ANNOTATION_STYLES[EventKind.PREDICTION_PLACED],
    label: () => t.stats_curve_legend_prediction_placed(),
  },
  {
    marker: STATS_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${BetResult.WIN}`],
    label: () => t.stats_curve_legend_prediction_won(),
  },
  {
    marker: STATS_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${BetResult.LOSE}`],
    label: () => t.stats_curve_legend_prediction_lost(),
  },
  {
    marker: STATS_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${BetResult.REFUND}`],
    label: () => t.stats_curve_legend_prediction_refund(),
  },
];
