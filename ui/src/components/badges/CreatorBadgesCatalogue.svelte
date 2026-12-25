<script lang="ts">
  import { accountOptions } from "../../lib/accounts/account-filter.utils";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { openTab, showTab } from "../../lib/state/router";
  import { RouteParam } from "../../lib/state/routes.constants";
  import type { TabGroupType } from "../../lib/state/tabs.utils";
  import { linkMarker, withoutLinks } from "../../lib/text.utils";
  import { creatorListLinks } from "../../platform/farm";
  import EmptyState from "../ui/EmptyState.svelte";
  import Notice from "../ui/Notice.svelte";
  import Select from "../ui/Select.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import CreatorBadges from "./CreatorBadges.svelte";

  // ! The creator badges kind of the global Drops & badges page: one account's channels at a time,
  // the first that farms them until another is chosen.
  type CreatorBadgesCataloguePropsType = { snapshot: SnapshotType };

  let { snapshot }: CreatorBadgesCataloguePropsType = $props();

  // ! In the address, as every choice of a page: it is found again on the next visit.
  const accountTab = $derived<TabGroupType<string>>({
    param: RouteParam.ACCOUNT,
    slugs: Object.fromEntries(snapshot.accounts.map(({ id, login }) => [id, login])),
  });
  const farming = $derived(
    snapshot.accounts.find(({ settings }) => settings.farm.masters.creator_badges),
  );
  const chosen = $derived(openTab(accountTab, Object.keys(accountTab.slugs), farming?.id ?? ""));
  const account = $derived(
    snapshot.accounts.find(({ id }) => id === chosen) ?? snapshot.accounts.at(0),
  );
</script>

{#if account}
  {#if snapshot.accounts.length > 1}
    <div class="w-full sm:w-64" data-creator-badges-account>
      <Select
        value={account.id}
        options={accountOptions(snapshot.accounts)}
        label={t.common_account()}
        align={MenuAlign.LEFT}
        searchable={true}
        onchange={(id) => showTab(accountTab, id)}
      />
    </div>
  {/if}
  <CreatorBadges {account} />
{:else}
  <Notice tone={NoticeTone.INFO} text={t.creator_badges_only_in_chat()} />
  <EmptyState
    text={withoutLinks(
      t.creator_badges_none({ list: linkMarker(0), followed: linkMarker(1) }),
      creatorListLinks(""),
    )}
    icon={IconName.AWARD}
  />
{/if}
