<script lang="ts">
  import {
    BADGE_CARD_ESTIMATE_PX,
    BADGE_CARD_GRID,
    BADGE_FILTER_PARAM,
    BadgeFilter,
  } from "../../lib/badges/badges.constants";
  import { badgeList } from "../../lib/badges/badges.svelte";
  import {
    badgeKey,
    badgeTimelineRows,
    matchingBadges,
    visibleBadges,
  } from "../../lib/badges/badges.utils";
  import type { GlobalBadgeType } from "../../lib/bindings/GlobalBadgeType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import {
    TIMELINE_VIEW_PARAM,
    TIMELINE_ZOOM_PARAM,
    TIMELINE_ZOOMS,
    TimelineView,
    TimelineZoom,
  } from "../../lib/catalogue/timeline.constants";
  import { describeCode } from "../../lib/errors/errors.utils";
  import { countdown } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { SITE } from "../../lib/partners.constants";
  import { normalizeSearch } from "../../lib/search/search.utils";
  import { openSearch, openTab, showSearch, showTab } from "../../lib/state/router";
  import { openBadgeSheet } from "../../platform/sheets";
  import { refreshBadges } from "../../lib/badges/badges-refresh";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import { secondClock } from "../../lib/time/clock.svelte";
  import { liveAgo } from "../../lib/time/time.utils";
  import BadgeCard from "./BadgeCard.svelte";
  import BadgeChooserDialog from "./BadgeChooserDialog.svelte";
  import Timeline from "../catalogue/Timeline.svelte";
  import ViewToggle from "../catalogue/ViewToggle.svelte";
  import { zoomOptions } from "../catalogue/catalogue.utils";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Notice from "../ui/Notice.svelte";
  import PageHeader from "../ui/PageHeader.svelte";
  import RefreshButton from "../ui/RefreshButton.svelte";
  import LiveText from "../ui/LiveText.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import Filter from "../ui/Filter.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import VirtualList from "../ui/VirtualList.svelte";
  import { ListSize } from "../ui/virtual-list.constants";
  import { IconName } from "../../lib/icons.constants";
  import { LinkSize } from "../ui/link.constants";
  import { NoticeTone } from "../ui/ui.constants";

  // ! The badges kind of the global Drops & badges page, below its own kind switch; its own
  // filter row carries the Calendar / Cards switch, in the empty space beside the zoom.
  type BadgesCataloguePropsType = { snapshot: SnapshotType; view: TimelineView };

  let { snapshot, view }: BadgesCataloguePropsType = $props();

  let chooser = $state<GlobalBadgeType[] | null>(null);

  const query = $derived(openSearch());
  const filter = $derived(
    openTab(BADGE_FILTER_PARAM, Object.values(BadgeFilter), BadgeFilter.WATCH),
  );
  const zoom = $derived(openTab(TIMELINE_ZOOM_PARAM, TIMELINE_ZOOMS, TimelineZoom.TWO_WEEKS));

  const badges = $derived(
    new Map(badgeList.badges.map((badge) => [badgeKey(badge.set_id, badge.version_id), badge])),
  );

  const list = $derived(snapshot.badges);

  const retryAt = $derived(
    list.problem && list.next_refresh_at ? Date.parse(list.next_refresh_at) : 0,
  );
  const clock = secondClock(() => retryAt);
  const retryIn = $derived(Math.max(0, retryAt - clock.now));

  const problem = $derived.by((): string => {
    if (!list.problem) {
      return "";
    }

    const error = t.badges_error({ error: describeCode(list.problem) });
    const retry = strong(countdown(retryIn));

    return retryIn > 0 ? `${error} ${t.badges_retry({ retryTime: retry })}` : error;
  });
  const needle = $derived(normalizeSearch(query));
  const shown = $derived(
    visibleBadges(badgeList.badges, filter, needle, ticker.now, snapshot.accounts),
  );
  const rows = $derived(badgeTimelineRows(shown, ticker.now));
  const offCalendar = $derived(shown.length - rows.reduce((sum, row) => sum + row.items.length, 0));

  const filterLabels: Record<BadgeFilter, () => string> = {
    [BadgeFilter.WATCH]: () => t.badges_filter_watch(),
    [BadgeFilter.SUB]: () => t.badges_filter_sub(),
    [BadgeFilter.UPCOMING]: () => t.badges_filter_upcoming(),
    [BadgeFilter.OWNED]: () => t.badges_filter_owned(),
    [BadgeFilter.ALL]: () => t.badges_filter_all(),
  };

  const filters = $derived(
    Object.values(BadgeFilter).map((value) => ({
      value,
      label: filterLabels[value](),
      count: matchingBadges(badgeList.badges, value, needle, ticker.now, snapshot.accounts).length,
      total: matchingBadges(badgeList.badges, value, "", ticker.now, snapshot.accounts).length,
    })),
  );
</script>

<PageHeader intro={t.badges_intro({ site: SITE.product })}>
  {#snippet meta()}
    {#if list.updated_at}
      <span class="flex flex-wrap gap-x-4">
        <LiveText
          live={liveAgo(list.updated_at, ticker.now, (updatedTime) =>
            t.catalogue_last_update({ updatedTime }),
          )}
        />
        {#if list.fetched_at}
          <LiveText
            live={liveAgo(list.fetched_at, ticker.now, (fetchedTime) =>
              t.catalogue_fetched({
                fetchedTime,
                minutes: strong(Math.round(list.interval_seconds / 60)),
              }),
            )}
          />
        {/if}
      </span>
    {/if}
  {/snippet}
  {#snippet actions()}<RefreshButton
      label={t.common_refresh()}
      nextRefreshAt={list.next_manual_refresh_at}
      onrefresh={refreshBadges}
    />{/snippet}
  <Filter search={true}>
    <SearchField
      placeholder={t.badges_search_placeholder()}
      aria-label={t.badges_search_placeholder()}
      bind:value={openSearch, showSearch}
      busy={false}
    />
  </Filter>
</PageHeader>

<div class="flex flex-wrap items-center gap-3">
  <Segmented
    value={filter}
    options={filters}
    label={t.badges_filter()}
    onchange={(next) => showTab(BADGE_FILTER_PARAM, next)}
  />
  {#if view === TimelineView.TIMELINE}
    <Segmented
      value={zoom}
      options={zoomOptions()}
      label={t.timeline_zoom()}
      onchange={(next) => showTab(TIMELINE_ZOOM_PARAM, next)}
    />
  {/if}
  <ViewToggle {view} />
</div>

{#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}

{#if shown.length === 0}
  <EmptyState
    text={badgeList.badges.length === 0 ? problem || t.badges_none() : t.badges_empty()}
    icon={IconName.AWARD}
    action={badgeList.badges.length === 0 && problem ? logs : undefined}
  />
{:else if view === TimelineView.TIMELINE}
  {#if offCalendar > 0}
    <Notice
      tone={NoticeTone.DANGER}
      text={t.badges_off_calendar({ count: offCalendar, formattedCount: strong(offCalendar) })}
    >
      {#snippet after()}<TextLink
          text={t.badges_show_cards()}
          target={{ open: () => showTab(TIMELINE_VIEW_PARAM, TimelineView.CARDS) }}
          size={LinkSize.MD}
        />{/snippet}
    </Notice>
  {/if}
  {#if rows.length > 0}
    <Timeline
      {rows}
      now={ticker.now}
      {zoom}
      size={ListSize.WHOLE}
      onopen={(badge) => openBadgeSheet(badge, null)}
      onopengroup={(badges) => (chooser = badges)}
    />
  {/if}
{:else}
  <VirtualList
    items={shown}
    key={(badge) => badgeKey(badge.set_id, badge.version_id)}
    grid={BADGE_CARD_GRID}
    estimate={BADGE_CARD_ESTIMATE_PX}
    size={ListSize.WHOLE}
  >
    {#snippet item(badge)}
      <BadgeCard
        {badge}
        now={ticker.now}
        evolvesFrom={badges.get(badge.requirement?.evolves_from ?? "")}
        onopen={() => openBadgeSheet(badge, null)}
      />
    {/snippet}
  </VirtualList>
{/if}
<BadgeChooserDialog
  group={chooser}
  onopen={(badge) => {
    chooser = null;
    openBadgeSheet(badge, null);
  }}
  onclose={() => (chooser = null)}
/>
