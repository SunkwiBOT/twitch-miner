<script lang="ts">
  import { badgeList } from "../../lib/badges/badges.svelte";
  import { ownedBadges } from "../../lib/badges/badges.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { openBadgeSheet } from "../../platform/sheets";
  import Notice from "../ui/Notice.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import AccountListHeader from "./AccountListHeader.svelte";
  import AccountStoppedAction from "./AccountStoppedAction.svelte";
  import OwnedBadgesTab from "./badges/OwnedBadgesTab.svelte";

  type AccountBadgesPropsType = { account: AccountSnapshotType };

  let { account }: AccountBadgesPropsType = $props();

  const owned = $derived(ownedBadges(account, badgeList.badges));
  const stopped = $derived(
    account.status === AccountStatus.LOGIN_REQUIRED || account.status === AccountStatus.PAUSED,
  );
</script>

{#snippet start()}<AccountStoppedAction {account} />{/snippet}

<AccountListHeader {account} readAt={account.badges_read_at} />
{#if !account.badges_read_at}
  <Notice
    tone={NoticeTone.INFO}
    text={t.account_badges_not_read()}
    actions={stopped ? start : undefined}
  />
{/if}
<OwnedBadgesTab {account} {owned} onopen={(badge) => openBadgeSheet(badge, account.id)} />
