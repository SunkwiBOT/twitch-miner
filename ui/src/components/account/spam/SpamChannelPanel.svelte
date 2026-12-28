<script lang="ts">
  import { onDestroy, onMount } from "svelte";

  import { Card } from "$lib/components/ui/card";
  import { tilePicture } from "../../../lib/catalogue/campaign-picture.utils";
  import { fetchSpamBalance, fetchSpamChannel } from "../../../platform/client";
  import { rememberPointsLook } from "../../../platform/points-look.svelte";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { SpamPointsSettingsType } from "../../../lib/bindings/SpamPointsSettingsType";
  import type { SpamRewardType } from "../../../lib/bindings/SpamRewardType";
  import { ensureBanners, knownBanners } from "../../../platform/banners.svelte";
  import { categoryArt, categoryPageUrl } from "../../../lib/catalogue/categories.utils";
  import { ErrorApiMessage } from "../../../lib/bindings/ErrorApiMessage";
  import { describeCode, toApiError } from "../../../lib/errors/errors.utils";
  import { channelUrl } from "../../../platform/links";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { BalanceTracker } from "../../../lib/spam/balance.svelte";
  import { UNAVAILABLE_STATUSES } from "../../../lib/spam/spam.constants";
  import { redeemBurst } from "../../../lib/spam/spam.svelte";
  import type { SpamChannelType, SpamRewardItemType } from "../../../lib/spam/spam.types";
  import { burstSentence, rewardStatus, shownUnavailable } from "../../../lib/spam/spam.utils";
  import { ToastKind } from "../../../lib/state/state.constants";
  import { saveSpamSettings } from "../../../lib/state/preferences.svelte";
  import { isLocked, reportFailure, sessionEndedBy } from "../../../lib/state/session";
  import { logsAction, toast } from "../../../lib/state/toasts";
  import {
    accountPerson,
    personMarker,
    picturedName,
    strong,
    type TextCategoryType,
  } from "../../../lib/text.utils";
  import { secondClock } from "../../../lib/time/clock.svelte";
  import { SECOND_MS } from "../../../lib/time/time.constants";
  import Badge from "../../ui/Badge.svelte";
  import CategoryName from "../../ui/CategoryName.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import FailedState from "../../ui/FailedState.svelte";
  import LinkPair from "../../ui/LinkPair.svelte";
  import LinkTwin from "../../ui/LinkTwin.svelte";
  import TextLink from "../../ui/TextLink.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import ViewerCount from "../../ui/ViewerCount.svelte";
  import { AvatarSize, ThumbSize } from "../../ui/picture.constants";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { LinkMark, LinkSize } from "../../ui/link.constants";
  import SpamBalance from "./SpamBalance.svelte";
  import SpamRewardCard from "./SpamRewardCard.svelte";
  import SpamRewardSkeleton from "./SpamRewardSkeleton.svelte";
  import SpamSettingsPopover from "./SpamSettingsPopover.svelte";

  type SpamChannelPanelPropsType = {
    account: AccountSnapshotType;
    channel: SpamChannelType;
    settings: SpamPointsSettingsType;
  };

  let { account, channel, settings }: SpamChannelPanelPropsType = $props();

  let rewards = $state<SpamRewardType[] | null>(null);
  let problem = $state<ErrorApiMessage | null>(null);
  let loading = $state(false);
  let gone = false;
  const clock = secondClock();

  const balance = new BalanceTracker(
    () => fetchSpamBalance(account.id, channel.login),
    () => rewards !== null,
  );

  const load = async (): Promise<void> => {
    loading = true;

    try {
      const read = await fetchSpamChannel(account.id, channel.login);

      if (!gone) {
        rewards = read.rewards;
        rememberPointsLook(channel.login, read.look);
        balance.loaded(read.balance);
        problem = null;
      }
    } catch (e: unknown) {
      if (gone) {
        sessionEndedBy(e);
      } else if (rewards) {
        reportFailure(e);
      } else if (!sessionEndedBy(e)) {
        problem = toApiError(e).code;
      }
    } finally {
      loading = false;
    }
  };

  onMount(() => {
    void load();
  });

  onDestroy(() => (gone = true));

  $effect(() => {
    ensureBanners([channel.login]);
  });

  const cards = $derived(
    (rewards ?? []).map((reward): SpamRewardItemType => ({
      reward,
      status: rewardStatus(reward, clock.now),
    })),
  );
  const ready = $derived(cards.filter((item) => !UNAVAILABLE_STATUSES.has(item.status)));
  const unavailable = $derived(
    cards.filter(
      (item) => UNAVAILABLE_STATUSES.has(item.status) && shownUnavailable(item.reward, settings),
    ),
  );

  // ! The toast follows the user anywhere but over a lock screen: it names the account.
  const report = (
    kind: ToastKind,
    title: string,
    text: string,
    categories: TextCategoryType[],
    failure?: ErrorApiMessage,
  ): void => {
    if (!isLocked()) {
      toast(kind, title, {
        description: text,
        action: failure && logsAction(failure),
        categories,
        people: [
          accountPerson(account),
          { name: channel.name, avatar: channel.avatar, channel: channel.login },
        ],
      });
    }
  };

  const redeem = async (reward: SpamRewardType, count: number, text: string): Promise<number> => {
    let sent = 0;
    let repriced = false;
    const named: TextCategoryType[] = [];
    const rewardName = picturedName(
      reward.title,
      tilePicture(reward.image_url, reward.background_color),
      named,
    );

    try {
      const burst = await redeemBurst(
        {
          account_id: account.id,
          login: channel.login,
          reward_id: reward.id,
          count,
          cost: reward.cost,
          text: text || undefined,
        },
        settings.delay_ms,
      );

      if (burst) {
        sent = burst.sent;
        report(
          burst.sent === count ? ToastKind.SUCCESS : ToastKind.ERROR,
          burst.sent === count ? t.spam_sent_title() : t.spam_send_failed_title(),
          burstSentence(count, burst, rewardName),
          named,
        );
      } else {
        report(
          ToastKind.INFO,
          t.spam_result_unknown_title(),
          t.spam_result_lost({ reward: rewardName, account: personMarker(0) }),
          named,
        );
      }
    } catch (e: unknown) {
      const { code } = toApiError(e);

      if (!sessionEndedBy(e)) {
        report(ToastKind.ERROR, t.spam_send_failed_title(), describeCode(code), [], code);
      }

      repriced = code === ErrorApiMessage.REWARD_PRICE_RAISED;
    }

    if (gone) {
      return sent;
    }

    // ! The card shows the new price before the next click agrees to it.
    if (repriced) {
      await load();
    }

    if (sent > 0 && reward.cooldown_seconds && rewards) {
      const until = new Date(Date.now() + reward.cooldown_seconds * SECOND_MS).toISOString();

      rewards = rewards.map((item) =>
        item.id === reward.id ? { ...item, cooldown_expires_at: until } : item,
      );
    }

    await balance.read();

    return sent;
  };
</script>

{#snippet rewardSection(id: string, title: string, items: SpamRewardItemType[])}
  <section class="flex flex-col gap-3" aria-labelledby={id}>
    <h3 {id} class="flex items-center gap-2 text-sm font-semibold">
      {title}<Badge text={strong(number(items.length))} meaning={BadgeMeaning.COUNT} />
    </h3>
    {#if items.length > 0}
      <div class="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-2.5">
        {#each items as item (item.reward.id)}
          <SpamRewardCard
            accountId={account.id}
            login={channel.login}
            reward={item.reward}
            status={item.status}
            balance={balance.current?.balance ?? 0}
            free={channel.login === account.login}
            now={clock.now}
            onredeem={(count, text) => redeem(item.reward, count, text)}
          />
        {/each}
      </div>
    {:else}
      <EmptyState text={t.spam_no_rewards()} />
    {/if}
  </section>
{/snippet}

<Card class="gap-0 overflow-visible py-0">
  <!-- ! -top-6 / max-md:-top-3 undo PageBody's padding: stuck, the header sits on the very top edge. -->
  <header
    class="sticky -top-6 z-10 isolate flex flex-wrap items-center gap-x-4 gap-y-3 overflow-hidden rounded-t-xl border-b bg-card px-5 py-4 max-md:-top-3 max-md:px-3.5"
    data-picture-ground
  >
    {#if knownBanners[channel.login]}
      <span
        class="absolute inset-0 -z-10 bg-cover bg-center opacity-20 [mask-image:linear-gradient(to_right,black,transparent_75%)] dark:opacity-30"
        style:background-image="url({knownBanners[channel.login]})"
        aria-hidden="true"
        data-picture-layer
      ></span>
    {/if}
    <LinkPair>
      <LinkTwin target={{ url: channelUrl(channel.login) }} live={channel.live}>
        <ChannelAvatar
          url={channel.avatar}
          name={channel.name}
          size={AvatarSize.LG}
          live={channel.live}
        />
      </LinkTwin>
      <div class="flex min-w-0 flex-[1_1_12rem] flex-col gap-1">
        <div class="flex min-w-0 flex-wrap items-center gap-x-2">
          <h2 class="flex min-w-0 text-lg font-semibold">
            <TextLink
              text={channel.name}
              target={{ url: channelUrl(channel.login), mark: LinkMark.END }}
              size={LinkSize.LG}
            />
          </h2>
          {#if channel.live && channel.viewers !== undefined}<span class="text-xs">
              <ViewerCount count={channel.viewers} />
            </span>{/if}
        </div>
        <span class="flex min-w-0 flex-wrap items-center gap-x-2 text-xs text-muted-foreground">
          {#if channel.live}
            {#if channel.category}<CategoryName
                name={channel.category.name}
                url={categoryPageUrl(channel.category.name, channel.category.slug)}
                art={categoryArt(channel.category.name, channel.category.box_art_url)}
                size={ThumbSize.XS}
              />{/if}
          {:else}
            <span>{t.channel_points_offline_hint()}</span>
          {/if}
        </span>
      </div>
    </LinkPair>
    <div class="flex shrink-0 items-center gap-4">
      {#if balance.current}
        <SpamBalance
          login={channel.login}
          balance={balance.current.balance}
          changedAt={balance.current.changed_at}
          tracking={balance.tracking}
          free={channel.login === account.login}
          now={clock.now}
        />
      {/if}
      <div class="flex items-center gap-2">
        <IconButton
          icon={IconName.REFRESH}
          label={t.spam_refresh()}
          busy={loading}
          disabled={false}
          variant={ButtonVariant.DEFAULT}
          size={ButtonSize.MD}
          onclick={load}
        />
        <SpamSettingsPopover {settings} onchange={(next) => void saveSpamSettings(next)} />
      </div>
    </div>
  </header>

  <div class="flex flex-col gap-5 p-5">
    {#if problem && !rewards}
      <FailedState title={t.spam_load_failed()} code={problem} onretry={load} />
    {:else if !rewards}
      <SpamRewardSkeleton />
    {:else}
      {@render rewardSection("spam-ready", t.spam_rewards(), ready)}
      {#if unavailable.length > 0}
        {@render rewardSection("spam-unavailable", t.spam_unavailable(), unavailable)}
      {/if}
    {/if}
  </div>
</Card>
