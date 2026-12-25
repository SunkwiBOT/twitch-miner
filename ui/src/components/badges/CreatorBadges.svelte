<script lang="ts">
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import { turnOnAlone } from "../../lib/accounts/farm-edits";
  import { campaignSwitches, openCampaignMaster } from "../../lib/accounts/farm-switches";
  import { BADGE_CARD_GRID } from "../../lib/badges/badges.constants";
  import {
    CREATOR_BADGE_CARD_ESTIMATE_PX,
    CREATOR_BADGE_FILTER_PARAM,
    CreatorBadgeFilter,
  } from "../../lib/badges/creator-badges.constants";
  import {
    creatorBadgesOf,
    creatorBadgeStates,
    matchingCreatorBadges,
    sortedCreatorBadges,
  } from "../../lib/badges/creator-badges.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { CreatorEventsRead } from "../../lib/bindings/CreatorEventsRead";
  import { minesDrop } from "../../lib/catalogue/campaign-progress.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { normalizeSearch } from "../../lib/search/search.utils";
  import { openSearch, openTab, showSearch, showTab } from "../../lib/state/router";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { linkMarker } from "../../lib/text.utils";
  import { creatorListLinks } from "../../platform/farm";
  import AccountListHeader from "../account/AccountListHeader.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import FeatureOff from "../ui/FeatureOff.svelte";
  import Filter from "../ui/Filter.svelte";
  import Notice from "../ui/Notice.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import VirtualList from "../ui/VirtualList.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import { ListSize } from "../ui/virtual-list.constants";
  import ChannelBadgesPicker from "./ChannelBadgesPicker.svelte";
  import CreatorBadgeCard from "./CreatorBadgeCard.svelte";

  // ! The badge events of one account's channels, apart from Twitch's global badges: what is said
  // first is where each badge shows.
  type CreatorBadgesPropsType = { account: AccountSnapshotType };

  let { account }: CreatorBadgesPropsType = $props();

  const query = $derived(openSearch());
  const filter = $derived(
    openTab(CREATOR_BADGE_FILTER_PARAM, Object.values(CreatorBadgeFilter), CreatorBadgeFilter.ALL),
  );
  const needle = $derived(normalizeSearch(query));

  const badges = $derived(creatorBadgesOf(account, ticker.now));
  const shown = $derived(
    sortedCreatorBadges(account, matchingCreatorBadges(badges, filter, needle)),
  );
  const states = $derived(creatorBadgeStates(account, badges, ticker.now));

  const LISTS = { list: linkMarker(0), followed: linkMarker(1) };
  const lists = $derived(creatorListLinks(account.id));

  const noEvents: Record<CreatorEventsRead, () => string> = {
    [CreatorEventsRead.UNREAD]: () => t.creator_badges_unread(),
    [CreatorEventsRead.READ]: () => t.creator_badges_none(LISTS),
    [CreatorEventsRead.FAILED]: () => t.creator_badges_failed(),
  };

  const filterLabels: Record<CreatorBadgeFilter, () => string> = {
    [CreatorBadgeFilter.WATCH]: () => t.badges_filter_watch(),
    [CreatorBadgeFilter.SUB]: () => t.badges_filter_sub(),
    [CreatorBadgeFilter.OWNED]: () => t.badges_filter_owned(),
    [CreatorBadgeFilter.ALL]: () => t.badges_filter_all(),
  };

  const filters = $derived(
    Object.values(CreatorBadgeFilter).map((value) => ({
      value,
      label: filterLabels[value](),
      count: matchingCreatorBadges(badges, value, needle).length,
      total: matchingCreatorBadges(badges, value, "").length,
    })),
  );
</script>

{#snippet logs()}<ErrorLogsLink accountId={account.id} />{/snippet}

<Notice tone={NoticeTone.INFO} text={t.creator_badges_only_in_chat()} />
<ChannelBadgesPicker {account} />
{#if !account.settings.farm.masters.creator_badges}
  <FeatureOff
    icon={IconName.AWARD}
    title={t.creator_badges_off_title()}
    text={t.farm_hint_master_off({ setting: linkMarker(0) })}
    links={[
      {
        label: t.farm_master_creator_badges(),
        open: () => openCampaignMaster(account.id, "creator_badges"),
      },
    ]}
    action={t.farm_off_action()}
    onaction={() => openCampaignMaster(account.id, "creator_badges")}
    turnOn={turnOnAlone(
      account,
      campaignSwitches().filter(({ key }) => key === "creator_badges"),
    )}
  />
{:else}
  <AccountListHeader
    {account}
    readAt={account.creator_events_read_at}
    intro={t.creator_badges_intro(LISTS)}
    introLinks={lists}
  />
  {#if badges.length > 0 && account.creator_events !== CreatorEventsRead.READ}
    <Notice
      tone={account.creator_events === CreatorEventsRead.FAILED
        ? NoticeTone.WARNING
        : NoticeTone.INFO}
      text={noEvents[account.creator_events]()}
      links={lists}
      after={account.creator_events === CreatorEventsRead.FAILED ? logs : undefined}
    />
  {/if}
  <div class="flex flex-wrap items-center gap-3">
    <Filter search={true}>
      <SearchField
        placeholder={t.creator_badges_search()}
        aria-label={t.creator_badges_search()}
        bind:value={openSearch, showSearch}
        busy={false}
      />
    </Filter>
    <Segmented
      value={filter}
      options={filters}
      label={t.badges_filter()}
      onchange={(next) => showTab(CREATOR_BADGE_FILTER_PARAM, next)}
    />
  </div>
  {#if shown.length === 0}
    <EmptyState
      text={badges.length === 0 ? noEvents[account.creator_events]() : t.badges_empty()}
      links={lists}
      icon={IconName.AWARD}
      action={badges.length === 0 && account.creator_events === CreatorEventsRead.FAILED
        ? logs
        : undefined}
    />
  {:else}
    <VirtualList
      items={shown}
      key={(badge) => badge.key}
      grid={BADGE_CARD_GRID}
      estimate={CREATOR_BADGE_CARD_ESTIMATE_PX}
      size={ListSize.WHOLE}
    >
      {#snippet item(badge)}
        <CreatorBadgeCard
          {badge}
          state={states.get(badge.key)}
          farmed={badge.drop !== null &&
            accountEarning(account, ticker.now) &&
            minesDrop(account, badge.drop.id)}
          now={ticker.now}
          onopen={() => openCampaignSheet(badge.event, account.id)}
        />
      {/snippet}
    </VirtualList>
  {/if}
{/if}
