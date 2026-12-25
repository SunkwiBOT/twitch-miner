<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";

  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { CommandName } from "../../lib/bindings/CommandName";
  import type { SearchChannelType } from "../../lib/bindings/SearchChannelType";
  import {
    accountChannel,
    ensureChannels,
    rememberChannels,
    searchedChannel,
  } from "../../lib/channels/channels.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { cancelBursts } from "../../lib/spam/spam.svelte";
  import type { SpamChannelType, SpamHistoryRowType } from "../../lib/spam/spam.types";
  import { ToastKind } from "../../lib/state/state.constants";
  import { run } from "../../lib/state/session";
  import { openLink, toast } from "../../lib/state/toasts";
  import { personMarker } from "../../lib/text.utils";
  import EmptyState from "../ui/EmptyState.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import Panel from "../ui/Panel.svelte";
  import StickyColumn from "../ui/StickyColumn.svelte";
  import { StickyFrom } from "../ui/sticky-column.constants";
  import { IconName } from "../../lib/icons.constants";
  import SpamChannelList from "./spam/SpamChannelList.svelte";
  import SpamChannelPanel from "./spam/SpamChannelPanel.svelte";
  import SpamSupportHint from "./spam/SpamSupportHint.svelte";
  import { NoticeKey } from "../../lib/bindings/NoticeKey";
  import { dismissNotice, noticeDismissed } from "../../lib/notices/notices.svelte";
  import { supportOn } from "../../lib/points/support.svelte";
  import { channelUrl } from "../../platform/links";

  type AccountSpamPointsPropsType = { account: AccountSnapshotType; snapshot: SnapshotType };

  let { account, snapshot }: AccountSpamPointsPropsType = $props();

  let selected = $state<string | null>(null);
  let list = $state<HTMLElement | null>(null);
  let panel = $state<HTMLElement | null>(null);

  // ! In one column (a phone, a narrow window) the rewards open under the list, out of sight.
  const show = (login: string): void => {
    selected = login;
    void tick().then(() => {
      if (
        list &&
        panel &&
        panel.getBoundingClientRect().top >= list.getBoundingClientRect().bottom
      ) {
        panel.scrollIntoView({ block: "start", behavior: "smooth" });
      }
    });
  };

  const channelOf = (login: string): ChannelType | undefined => accountChannel(account, login);

  $effect(() => {
    ensureChannels(
      account.spam_channels.map((entry) => entry.login).filter((login) => !channelOf(login)?.id),
    );
  });

  // ! DropsAlerts, switched off in the points list, reads as a recent search to try the page on,
  // above the Points channels: cleared, it stays away for this account.
  const supportLogin = $derived(snapshot.support_channel);
  const suggested = (login: string): boolean =>
    login === supportLogin && !supportOn(account, supportLogin);

  const entries = $derived.by((): SpamHistoryRowType[] => {
    const rows = account.spam_channels
      .filter(
        (entry) => !suggested(entry.login) || !noticeDismissed(account, NoticeKey.SPAM_SUGGESTION),
      )
      .map((entry): SpamHistoryRowType => {
        const channel = channelOf(entry.login);

        return {
          login: entry.login,
          name: channel?.display_name ?? entry.login,
          avatar: channel?.avatar_url,
          live: channel?.live === true,
          balance: entry.balance,
          in_points: entry.in_points && !suggested(entry.login),
          own: entry.login === account.login,
        };
      });
    const at = rows.findIndex((row) => suggested(row.login));
    const firstPoints = rows.findIndex((row) => row.in_points);

    if (at > firstPoints && firstPoints >= 0) {
      rows.splice(firstPoints, 0, ...rows.splice(at, 1));
    }

    return rows;
  });

  const current = $derived.by((): SpamChannelType | null => {
    if (!selected) {
      return null;
    }

    const channel = channelOf(selected);

    return {
      login: selected,
      name: channel?.display_name ?? selected,
      avatar: channel?.avatar_url,
      live: channel?.live === true,
      category: channel?.category,
      viewers: channel?.viewers,
    };
  });

  // ! The channel with the most points opens at once: the rewards side is never an empty box.
  $effect(() => {
    const richest = entries.reduce<SpamHistoryRowType | null>(
      (best, entry) => ((entry.balance ?? 0) > (best?.balance ?? -1) ? entry : best),
      null,
    );

    untrack(() => {
      if (selected === null && richest) {
        selected = richest.login;
      }
    });
  });

  // ! The guide's DropsAlerts opens its rewards and keeps it in « Channels » like a search, one
  // click away the next time.
  const tryOn = async (login: string): Promise<void> => {
    // ! Following it gives the points to try with. Before any `await`: a browser opens a tab from
    // the click itself only.
    void openLink(channelUrl(login));

    show(login);

    if (!entries.some((entry) => entry.login === login)) {
      await run({ command: CommandName.ADD_SPAM_CHANNEL, account_id: account.id, login });
    }
  };

  const pick = async (found: SearchChannelType): Promise<void> => {
    if (!channelOf(found.login)) {
      rememberChannels([searchedChannel(found)]);
    }

    show(found.login);

    if (!entries.some((entry) => entry.login === found.login && entry.in_points)) {
      await run({
        command: CommandName.ADD_SPAM_CHANNEL,
        account_id: account.id,
        login: found.login,
      });
    }
  };

  const forget = async (login: string): Promise<boolean> => {
    if (suggested(login)) {
      dismissNotice([account], NoticeKey.SPAM_SUGGESTION);

      return true;
    }

    return run({
      command: CommandName.FORGET_SPAM_CHANNEL,
      account_id: account.id,
      login,
    });
  };

  const remove = async (login: string): Promise<boolean> => {
    const known = channelOf(login);
    const removed = await forget(login);

    if (!removed) {
      return false;
    }

    if (selected === login) {
      selected = null;
    }

    toast(ToastKind.SUCCESS, t.spam_removed_title(), {
      description: t.spam_removed({ channel: personMarker(0) }),
      people: [{ name: known?.display_name ?? login, avatar: known?.avatar_url, channel: login }],
    });

    return true;
  };

  onDestroy(() => cancelBursts(account.id));
</script>

{#snippet help()}<SpamSupportHint {account} onopen={() => tryOn(supportLogin)} help />{/snippet}

<PageBody>
  <SpamSupportHint {account} onopen={() => tryOn(supportLogin)} />
  <div class="@container">
    <div class="grid items-start gap-5 @4xl:grid-cols-[minmax(0,21rem)_minmax(0,1fr)]">
      <StickyColumn bind:ref={list} from={StickyFrom.W4XL} fill={true} class="max-h-[70cqh]">
        <SpamChannelList
          {account}
          {entries}
          {selected}
          onselect={show}
          onpick={pick}
          onremove={remove}
          {help}
        />
      </StickyColumn>
      <div bind:this={panel} class="min-w-0 scroll-mt-3">
        {#if current}
          {#key current.login}
            <SpamChannelPanel
              {account}
              channel={current}
              settings={snapshot.settings.spam_points}
            />
          {/key}
        {:else}
          <Panel title={t.spam_rewards()}>
            <EmptyState title={t.spam_pick_title()} text={t.spam_pick_text()} icon={IconName.ZAP} />
          </Panel>
        {/if}
      </div>
    </div>
  </div>
</PageBody>
