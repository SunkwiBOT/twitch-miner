<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import type { SearchChannelType } from "../../../lib/bindings/SearchChannelType";
  import { openChannelList } from "../../../lib/accounts/farm-switches";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { SpamHistoryRowType } from "../../../lib/spam/spam.types";
  import { accountPerson, linkMarker, personMarker, strong } from "../../../lib/text.utils";
  import { channelVerified } from "../../../platform/search";
  import AddPicker from "../../ui/AddPicker.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import ChipRemoveButton from "../../ui/ChipRemoveButton.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import Icon from "../../ui/Icon.svelte";
  import Panel from "../../ui/Panel.svelte";
  import PointsAmount from "../../ui/PointsAmount.svelte";
  import PointsIcon from "../../ui/PointsIcon.svelte";
  import VerifiedBadge from "../../ui/VerifiedBadge.svelte";
  import { AvatarSize } from "../../ui/picture.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { SPAM_ROW_CLASS } from "../../../lib/spam/spam.constants";
  import { edgeFade, overscrollWhenScrollable } from "../../ui/edge-fade.utils";
  import {
    RAISED_CLASSES,
    ROW_HOVER_CLASSES,
    ROW_SURFACE_CLASSES,
    STRETCHED_BUTTON_CLASSES,
  } from "../../ui/ui.constants";
  import VirtualList from "../../ui/VirtualList.svelte";
  import { ListSize } from "../../ui/virtual-list.constants";

  // ! A row before it is measured: a channel's picture and name on one line.
  const SPAM_ROW_ESTIMATE_PX = 53;

  type SpamChannelListPropsType = {
    account: AccountSnapshotType;
    entries: SpamHistoryRowType[];
    selected: string | null;
    onselect: (login: string) => void;
    onpick: (channel: SearchChannelType) => void;
    onremove: (login: string) => Promise<boolean>;
    // ! Right after the title: the « ? » of the page's guide once it was closed.
    help?: Snippet;
  };

  let { account, entries, selected, onselect, onpick, onremove, help }: SpamChannelListPropsType =
    $props();

  let panel = $state<HTMLElement | null>(null);
  let list = $state<HTMLElement | null>(null);
  let leaving = $state<{ login: string; index: number } | null>(null);

  const focusAdd = (): void =>
    panel
      ?.closest("[data-slot=card]")
      ?.querySelector<HTMLElement>("[data-add-picker] button")
      ?.focus();

  const remove = async (login: string, index: number): Promise<void> => {
    leaving = { login, index };

    if (!(await onremove(login))) {
      leaving = null;
    }
  };

  // ! The × leaves with its row: the focus goes to the row now in its place, unless the user moved it.
  $effect(() => {
    if (!leaving || entries.some((entry) => entry.login === leaving?.login)) {
      return;
    }

    const focused = document.activeElement;
    const lost = !focused || focused === document.body || list?.contains(focused);

    if (lost) {
      const after = entries[Math.min(leaving.index, entries.length - 1)];
      const next =
        after &&
        list?.querySelector<HTMLElement>(`[data-channel-row="${CSS.escape(after.login)}"]`);

      if (next) {
        next.focus();
      } else {
        focusAdd();
      }
    }

    leaving = null;
  });
</script>

{#snippet found(c: SearchChannelType)}
  <ChannelAvatar url={c.avatar_url} name={c.display_name} size={AvatarSize.MD} live={c.live} />
{/snippet}

{#snippet verified(c: SearchChannelType)}
  {#if channelVerified(c)}<VerifiedBadge />{/if}
{/snippet}

{#snippet actions()}
  <AddPicker
    label={t.channel_points_add_title()}
    placeholder={t.spam_search_placeholder()}
    description={t.spam_add_text({
      account: personMarker(0),
      page: strong(t.nav_account_channel_points()),
    })}
    people={[accountPerson(account)]}
    remote={true}
    offers={(_, results) => results.channels}
    key={(c) => c.login}
    name={(c) => c.display_name}
    taken={() => false}
    details={(c) => {
      const known = entries.find((entry) => entry.login === c.login);

      return known ? [known.in_points ? t.spam_in_points() : t.spam_in_history()] : [];
    }}
    lead={found}
    badges={verified}
    {onpick}
  />
{/snippet}

<Panel title={t.spam_channels()} count={entries.length} class="h-full min-h-0" {actions} {help}>
  <div bind:this={panel} class="contents">
    {#if entries.length === 0}
      <EmptyState
        text={t.spam_search_hint({ page: linkMarker(0) })}
        links={[
          {
            label: t.nav_account_channel_points(),
            open: () => openChannelList(account.id),
          },
        ]}
      />
    {:else}
      <!-- ! The column's own box scrolls the list, only its rows near the view drawn. -->
      <div
        bind:this={list}
        class="flex min-h-0 flex-1 flex-col overflow-y-auto rounded-lg border"
        role="list"
        {@attach edgeFade}
        {@attach overscrollWhenScrollable}
      >
        <VirtualList
          items={entries}
          key={(entry) => entry.login}
          estimate={SPAM_ROW_ESTIMATE_PX}
          size={ListSize.WHOLE}
        >
          {#snippet item(e, index)}
            {@const current = e.login === selected}
            <div
              class={cn(
                SPAM_ROW_CLASS,
                ROW_SURFACE_CLASSES,
                current
                  ? "before:bg-primary/15 before:shadow-[inset_3px_0_0_var(--primary)]"
                  : ROW_HOVER_CLASSES,
              )}
              role="listitem"
            >
              <button
                type="button"
                class={cn(STRETCHED_BUTTON_CLASSES, "flex min-w-0 flex-1 items-center gap-3")}
                aria-current={current ? "true" : undefined}
                data-channel-row={e.login}
                onclick={() => onselect(e.login)}
              >
                <ChannelAvatar url={e.avatar} name={e.name} size={AvatarSize.MD} live={e.live} />
                <span class={cn("min-w-0 flex-1 truncate font-semibold", current && "text-link")}>
                  {e.name}
                </span>
                {#if e.own}<span
                    class="inline-flex shrink-0 items-center gap-1 text-hint font-semibold"
                    role="img"
                    aria-label={t.spam_balance_unlimited()}
                  >
                    <PointsIcon login={e.login} /><Icon name={IconName.INFINITY} size={16} />
                  </span>{:else if e.balance !== undefined}<span class="shrink-0 text-hint">
                    <PointsAmount text={number(e.balance)} login={e.login} named />
                  </span>{/if}
              </button>
              {#if !e.in_points}
                <span class={cn(RAISED_CLASSES, "flex shrink-0")}>
                  <ChipRemoveButton
                    label={t.spam_remove_history()}
                    name={e.name}
                    iconSize={14}
                    onclick={() => void remove(e.login, index)}
                  />
                </span>
              {:else}
                <span class="size-5 shrink-0" aria-hidden="true"></span>
              {/if}
            </div>
          {/snippet}
        </VirtualList>
      </div>
    {/if}
  </div>
</Panel>
