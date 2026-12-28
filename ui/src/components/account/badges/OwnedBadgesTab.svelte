<script lang="ts">
  import { accountUnread } from "../../../lib/accounts/places.utils";
  import type { OwnedBadgeType } from "../../../lib/badges/badges.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { GlobalBadgeType } from "../../../lib/bindings/GlobalBadgeType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { matchesSearch, normalizeSearch } from "../../../lib/search/search.utils";
  import { openSearch, showSearch } from "../../../lib/state/router";
  import { strong } from "../../../lib/text.utils";
  import { formatDate } from "../../../lib/time/time.utils";
  import { PLATFORM_PLACES } from "../../../platform/page-views";
  import BadgeTile from "../../ui/BadgeTile.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import Panel from "../../ui/Panel.svelte";
  import SearchField from "../../ui/SearchField.svelte";
  import Filter from "../../ui/Filter.svelte";
  import VirtualList from "../../ui/VirtualList.svelte";
  import { ListSize } from "../../ui/virtual-list.constants";

  // ! The tiles' grid, and a row of it before it is measured.
  const OWNED_BADGE_GRID = { min: 250, gap: 10 };
  const OWNED_BADGE_ROW_ESTIMATE_PX = 76;

  type OwnedBadgesTabPropsType = {
    account: AccountSnapshotType;
    owned: OwnedBadgeType[];
    onopen: (badge: GlobalBadgeType) => void;
  };

  let { account, owned, onopen }: OwnedBadgesTabPropsType = $props();

  const query = $derived(openSearch());

  const shown = $derived.by(() => {
    const needle = normalizeSearch(query);

    return owned.filter((badge) => !needle || matchesSearch(badge.title, needle));
  });

  // ! Only a badge won through a Drops reward has a date: one Twitch gives otherwise shows none.
  const details = (badge: OwnedBadgeType): string[] => {
    const at = account.owned_badge_dates[badge.key];

    return at ? [t.owned_badge_unlocked({ date: strong(formatDate(at, false)) })] : [];
  };
</script>

<Panel title={t.account_badges_owned()} count={shown.length}>
  {#if owned.length === 0}
    <EmptyState text={accountUnread(account, PLATFORM_PLACES) ?? t.account_badges_empty_owned()} />
  {:else}
    <Filter search={true}>
      <SearchField
        placeholder={t.account_badges_search_placeholder()}
        aria-label={t.account_badges_search_placeholder()}
        bind:value={openSearch, showSearch}
        busy={false}
      />
    </Filter>
    {#if shown.length === 0}
      <EmptyState text={t.badges_empty()} />
    {:else}
      <!-- ! The only module of its tab: every tile, only the rows near the view drawn. -->
      <VirtualList
        items={shown}
        key={(badge) => badge.key}
        grid={OWNED_BADGE_GRID}
        estimate={OWNED_BADGE_ROW_ESTIMATE_PX}
        size={ListSize.WHOLE}
        role="list"
      >
        {#snippet item(badge)}
          {@const known = badge.badge}
          <div class="grid" role="listitem">
            <BadgeTile
              image={badge.image}
              title={badge.title}
              details={details(badge)}
              tooltip={true}
              onclick={known ? () => onopen(known) : undefined}
            />
          </div>
        {/snippet}
      </VirtualList>
    {/if}
  {/if}
</Panel>
