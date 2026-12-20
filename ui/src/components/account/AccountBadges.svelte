<script lang="ts">
  import { badgeList } from "../../lib/badges/badges.svelte";
  import { ownedBadges } from "../../lib/badges/badges.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { openBadgeSheet } from "../../platform/sheets";
  import Notice from "../ui/Notice.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import AccountListHeader from "./AccountListHeader.svelte";
  import OwnedBadgesTab from "./badges/OwnedBadgesTab.svelte";

  type AccountBadgesPropsType = { account: AccountSnapshotType };

  let { account }: AccountBadgesPropsType = $props();

  const owned = $derived(ownedBadges(account, badgeList.badges));
</script>

<AccountListHeader {account} readAt={account.badges_read_at} />
{#if !account.badges_read_at}
  <Notice tone={NoticeTone.INFO} text={t.account_badges_not_read()} />
{/if}
<OwnedBadgesTab {account} {owned} onopen={(badge) => openBadgeSheet(badge, account.id)} />
