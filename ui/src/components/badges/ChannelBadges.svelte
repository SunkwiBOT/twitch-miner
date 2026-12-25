<script lang="ts">
  import { onDestroy } from "svelte";

  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { describeCode, isLogged, toApiError } from "../../lib/errors/errors.utils";
  import { sessionEndedBy } from "../../lib/state/session";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelBadgesResponseType } from "../../lib/bindings/ChannelBadgesResponseType";
  import { badgeProps } from "../../lib/badge-views.utils";
  import {
    channelBadgeSections,
    LEADERS_PERIOD_LABELS,
    type ChannelOfferType,
  } from "../../lib/badges/channel-badges.utils";
  import { BADGE_OWNED_VIEW } from "../../lib/badges/creator-badges.constants";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { number } from "../../lib/format.utils";
  import { personMarker, strong } from "../../lib/text.utils";
  import { fetchChannelBadges } from "../../platform/client";
  import Badge from "../ui/Badge.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Icon from "../ui/Icon.svelte";
  import LoadingSkeleton from "../ui/LoadingSkeleton.svelte";
  import Notice from "../ui/Notice.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import RetryButton from "../ui/RetryButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import {
    dropLook,
    NoticeTone,
    ProgressFill,
    ProgressLayout,
    TILE_CLASSES,
  } from "../ui/ui.constants";

  // ! One channel's badges outside its events, read when it is opened: shown, never farmed.
  type ChannelBadgesPropsType = { account: AccountSnapshotType; channel: ChannelOfferType };

  let { account, channel }: ChannelBadgesPropsType = $props();

  const SKELETON_ROWS = 6;
  const RANKING_ICON_PX = 20;

  let read = $state.raw<ChannelBadgesResponseType | null>(null);
  let problem = $state<ErrorApiMessage | null>(null);

  const people = $derived([
    { name: channel.display_name, avatar: channel.avatar_url, channel: channel.login },
  ]);
  const sections = $derived(read ? channelBadgeSections(read.badges, read.given) : []);
  const rankings = $derived(
    [
      {
        title: t.channel_badges_gifters(),
        leaders: read?.gift_leaders,
        given: read?.given.gifts,
      },
      {
        title: t.channel_badges_senders(),
        leaders: read?.bits_leaders,
        given: read?.given.bits,
      },
    ].flatMap(({ title, leaders, given }) => (leaders ? [{ title, leaders, given }] : [])),
  );

  // ! An answer to an older request, or to a window closed since, is dropped.
  let asked = 0;

  onDestroy(() => (asked += 1));

  const load = async (accountId: string, login: string): Promise<void> => {
    asked += 1;

    const request = asked;

    read = null;
    problem = null;

    try {
      const answer = await fetchChannelBadges(accountId, login);

      if (request === asked) {
        read = answer;
      }
    } catch (error: unknown) {
      if (!sessionEndedBy(error) && request === asked) {
        problem = toApiError(error).code;
      }
    }
  };

  const accountId = $derived(account.id);
  const login = $derived(channel.login);

  $effect(() => {
    void load(accountId, login);
  });
</script>

{#snippet heading(title: string)}
  <h3 class="text-xs font-semibold text-muted-foreground">{title}</h3>
{/snippet}

{#snippet held()}<Badge {...badgeProps(BADGE_OWNED_VIEW)} />{/snippet}

<div class="flex flex-col gap-4" data-channel-badges={channel.login}>
  <Notice
    tone={NoticeTone.INFO}
    text={t.channel_badges_only_in({ channel: personMarker(0) })}
    {people}
  />
  {#if problem !== null}
    {#snippet logs()}<ErrorLogsLink accountId={account.id} />{/snippet}
    <Notice
      tone={NoticeTone.WARNING}
      text={`${t.channel_badges_failed({ channel: personMarker(0) })} ${describeCode(problem)}`}
      {people}
      after={isLogged(problem) ? logs : undefined}
    >
      {#snippet actions()}
        <RetryButton onclick={() => load(account.id, channel.login)} />
      {/snippet}
    </Notice>
  {:else if read === null}
    <LoadingSkeleton rows={SKELETON_ROWS} />
  {:else}
    {#each sections as section (section.title)}
      <section class="flex flex-col gap-2">
        {@render heading(section.title)}
        <ul class="grid grid-cols-2 gap-2 sm:grid-cols-3">
          {#each section.badges as badge (badge.key)}
            <li class={TILE_CLASSES} data-channel-badge={badge.key}>
              <Thumb
                src={badge.image}
                kind={PictureKind.TILE}
                size={ThumbSize.SM}
                fallback={{ name: badge.title }}
              />
              <span class="flex min-w-0 flex-1 flex-col items-start gap-1 text-hint">
                <span class="max-w-full font-semibold break-words">{shownName(badge.title)}</span>
                {#if badge.held}{@render held()}{/if}
                {#if badge.progress}<ProgressLine
                    {...badge.progress}
                    stated={true}
                    layout={ProgressLayout.UNDER}
                    look={dropLook(false)}
                    fill={ProgressFill.BADGES}
                  />{/if}
              </span>
            </li>
          {/each}
        </ul>
      </section>
    {:else}
      <EmptyState text={t.channel_badges_none()} icon={IconName.AWARD} />
    {/each}
    {#if rankings.length > 0}
      <section class="flex flex-col gap-2">
        {@render heading(t.channel_badges_rankings())}
        <ul class="grid gap-2 sm:grid-cols-2">
          {#each rankings as { title, leaders, given } (title)}
            <li class={TILE_CLASSES} data-channel-ranking>
              <Icon
                name={IconName.TROPHY}
                size={RANKING_ICON_PX}
                class="shrink-0 text-muted-foreground"
              />
              <span class="flex min-w-0 flex-col items-start gap-0.5 text-hint">
                <span class="font-semibold">{title}</span>
                <span class="text-muted-foreground">{LEADERS_PERIOD_LABELS[leaders.period]()}</span>
                {#if given !== undefined}<span class="text-muted-foreground">
                    <RichText text={t.channel_badges_given({ count: strong(number(given)) })} />
                  </span>{/if}
                {#if leaders.held}{@render held()}{/if}
              </span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}
</div>
