import type { Component } from "svelte";

import { EventKind } from "../lib/bindings/EventKind";
import PredictionExport from "../components/stats/PredictionExport.svelte";
import PredictionHistoryNotice from "../components/stats/PredictionHistoryNotice.svelte";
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

// ! Twitch's own marked kinds, beside the predictions the kit marks itself. Icons reused from the
// Journal's own per-kind icons (`EVENT_ICONS`); `text` colors the icon, `bg` fills the marker's
// backing dot on the chart.
const MARKERS = {
  [EventKind.STREAK_RECOVERED]: {
    icon: IconName.FLAME,
    text: "text-orange-500",
    bg: "fill-orange-500",
  },
  [EventKind.RAID_JOINED]: {
    icon: IconName.ZAP,
    text: "text-info-emphasis",
    bg: "fill-info-emphasis",
  },
  [EventKind.MOMENT_CLAIMED]: { icon: IconName.STAR, text: "text-link", bg: "fill-link" },
} satisfies Partial<Record<EventKind, StatsCurveMarkerType>>;

export const PLATFORM_CURVE_MARKERS: Partial<Record<EventKind, StatsCurveMarkerType>> = MARKERS;

export const PLATFORM_CURVE_LEGEND: StatsCurveLegendEntryType[] = [
  {
    marker: MARKERS[EventKind.STREAK_RECOVERED],
    label: () => t.stats_curve_legend_streak(),
  },
  {
    marker: MARKERS[EventKind.RAID_JOINED],
    label: () => t.stats_curve_legend_raid(),
  },
  {
    marker: MARKERS[EventKind.MOMENT_CLAIMED],
    label: () => t.stats_curve_legend_moment(),
  },
];
