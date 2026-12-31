<script lang="ts">
  import { tick } from "svelte";

  import {
    badgeCampaign,
    badgeCategories,
    badgeChannels,
    badgeEvolution,
    badgeProgress,
    chestBadges,
    type BadgeProgressType,
  } from "../../lib/badges/badge-details.utils";
  import {
    badgeEnded,
    badgeIsNew,
    badgeKey,
    badgeMinable,
    badgeSubs,
    collectionText,
  } from "../../lib/badges/badges.utils";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { BadgeRefType } from "../../lib/bindings/BadgeRefType";
  import type { GlobalBadgeType } from "../../lib/bindings/GlobalBadgeType";
  import { tilePicture } from "../../lib/catalogue/campaign-picture.utils";
  import { categoryUrl, periodsText, watchText } from "../../lib/catalogue/campaign.utils";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { NEW_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import { ProgressState } from "../../lib/catalogue/progress.constants";
  import { categoryArt } from "../../lib/catalogue/categories.utils";
  import { openBadgeLink } from "../../platform/client";
  import { openAndNotify } from "../../lib/state/toasts";
  import { liveFirst } from "../../lib/channels/channel-list.utils";
  import { ensureChannels, knownChannels } from "../../lib/channels/channels.svelte";
  import { uniqueBy } from "../../lib/compare.utils";
  import { minutes, number } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { app, type SheetType } from "../../lib/state/app.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import {
    linkMarker,
    picturedName,
    strong,
    type SentenceType,
    type TextCategoryType,
    type TextLinkType,
  } from "../../lib/text.utils";
  import { formatDate, relativeTime } from "../../lib/time/time.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import AccountProgressList from "../catalogue/AccountProgressList.svelte";
  import { ProgressFill } from "../ui/ui.constants";
  import CampaignActions from "../catalogue/CampaignActions.svelte";
  import { CampaignAction } from "../catalogue/catalogue.constants";
  import Badge from "../ui/Badge.svelte";
  import SubRequiredBadge from "../catalogue/SubRequiredBadge.svelte";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import CategoryName from "../ui/CategoryName.svelte";
  import OverflowNames from "../ui/OverflowNames.svelte";
  import { NAMES_SHOWN } from "../ui/name-list.constants";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import BadgeTile from "../ui/BadgeTile.svelte";
  import { AvatarSize, PictureExemption, ThumbSize } from "../ui/picture.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";

  type BadgeDialogPropsType = {
    badge: GlobalBadgeType | null;
    badges: GlobalBadgeType[];
    sheet: SheetType | null;
    onopencampaign: (campaign: CampaignType) => void;
    onclose: () => void;
  };

  let { badge, badges, sheet, onopencampaign, onclose }: BadgeDialogPropsType = $props();

  const keyOf = (item: GlobalBadgeType): string => badgeKey(item.set_id, item.version_id);

  const accounts = $derived(app.snapshot?.accounts ?? []);
  const context = $derived(accounts.find((a) => a.id === sheet?.accountId) ?? null);
  const known = $derived(new Map(badges.map((item) => [keyOf(item), item])));

  // ! The badges opened inside this sheet, on top of the one it was opened on: another opening starts over.
  let visited = $state<{ root: string | null; trail: GlobalBadgeType[] }>({
    root: null,
    trail: [],
  });

  const root = $derived(badge ? keyOf(badge) : null);
  const trail = $derived(visited.root === root ? visited.trail : []);
  const shown = $derived(trail.at(-1) ?? badge);
  const shownKey = $derived(shown ? keyOf(shown) : null);
  const previous = $derived(trail.length > 0 ? (trail.at(-2) ?? badge) : null);

  let body = $state<HTMLElement | null>(null);

  const requirement = $derived(shown?.requirement);
  const campaign = $derived(shown ? badgeCampaign(shown, accounts) : null);
  const chest = $derived(chestBadges(campaign));
  const evolution = $derived(shown ? badgeEvolution(shown, badges, accounts) : null);
  const fromKey = $derived(
    evolution?.from ? badgeKey(evolution.from.set_id, evolution.from.version) : null,
  );
  const from = $derived(fromKey ? known.get(fromKey) : undefined);

  let chosen = $state<string[] | null>(null);
  let busy = $state<CampaignAction | null>(null);

  // ! The state belongs to one opening, never to the live badge a reload rebuilds: whatever closes
  // or replaces the sheet (its button, a page change, the session ending), the next one starts over.
  $effect.pre(() => {
    void sheet;
    chosen = null;
    visited = { root: null, trail: [] };
  });

  const selected = $derived(chosen ?? (context ? [context.id] : accounts.map((a) => a.id)));
  const progress = $derived(
    shown
      ? accounts
          .filter((a) => selected.includes(a.id))
          .map((account) => badgeProgress(account, shown, from))
      : [],
  );

  const running = $derived.by((): string | null => {
    const id = requirement?.campaign_id;
    const ends =
      campaign?.ends_at ??
      accounts.flatMap((a) => a.quests).find((quest) => quest.id === id)?.ends_at;

    return id && ends && Date.parse(ends) > ticker.now ? id : null;
  });
  const categories = $derived(requirement ? badgeCategories(requirement) : []);

  const channels = $derived(requirement ? badgeChannels(requirement, campaign) : []);
  const live = $derived(uniqueBy(requirement?.live_channels ?? [], (channel) => channel.login));

  const dates = $derived.by((): string => {
    const starts = requirement?.starts_at;
    const ends = requirement?.ends_at;

    if (starts && ends) {
      return campaignDates(starts, ends);
    }

    if (ends) {
      return t.badges_until({ date: strong(formatDate(ends, true)) });
    }

    return starts ? t.badge_dialog_from({ date: strong(formatDate(starts, true)) }) : "";
  });

  const lacksFrom = (entry: BadgeProgressType): boolean =>
    fromKey !== null &&
    entry.state !== ProgressState.OWNED &&
    !entry.account.owned_badges.some((owned) => badgeKey(owned.set_id, owned.version) === fromKey);

  const minable = $derived(
    progress.some(
      (entry) =>
        entry.minable &&
        (evolution === null || (!lacksFrom(entry) && entry.account.settings.badges.evolutions)),
    ),
  );

  const openable = (key: string): GlobalBadgeType | undefined =>
    key === shownKey ? undefined : known.get(key);

  const focus = async (selector: string): Promise<void> => {
    await tick();
    body?.querySelector<HTMLElement>(selector)?.focus();
  };

  const openBadge = (next: GlobalBadgeType): Promise<void> => {
    visited = { root, trail: [...trail, next] };

    return focus("[data-badge-back] button");
  };

  // ! The badge an evolution comes from, its picture beside its name: a link where the list knows it.
  const sourceSentence = (
    source: BadgeRefType,
    known: GlobalBadgeType | undefined,
  ): SentenceType => {
    const links: TextLinkType[] = [];
    const categories: TextCategoryType[] = [];
    const picture = tilePicture(source.image_url);
    const badge = known
      ? linkMarker(links.push({ label: source.title, picture, open: () => openBadge(known) }) - 1)
      : picturedName(source.title, picture, categories);

    return { text: t.badge_dialog_evolves_from({ badge }), links, people: [], categories };
  };

  const back = (): Promise<void> => {
    const left = shownKey ?? "";

    visited = { root, trail: trail.slice(0, -1) };

    return focus(`[data-badge="${CSS.escape(left)}"] button`);
  };

  let failedImage = $state<string | null>(null);

  // ! The backend resolves the badge's link from its own list by key, never from the raw `url`.
  const followBadgeLink = (event: MouseEvent, linkUrl: string): void => {
    event.preventDefault();

    if (shownKey) {
      const key = shownKey;

      void openAndNotify(linkUrl, () => openBadgeLink(key, linkUrl));
    }
  };
</script>

{#snippet section(title: string, count: number | null)}
  <h3 class="flex items-center gap-2 text-xs font-semibold text-muted-foreground">
    {shownName(title)}{#if count !== null}<Badge
        text={strong(number(count))}
        meaning={BadgeMeaning.COUNT}
      />{/if}
  </h3>
{/snippet}

{#snippet actions()}
  {#if shown}
    <CampaignActions
      campaignId={running}
      name={campaign?.name ?? requirement?.campaign_name ?? shown.title}
      {selected}
      {minable}
      bind:busy
      onselect={(values) => (chosen = values)}
    />
  {/if}
{/snippet}

<Dialog
  open={badge !== null}
  title={shown?.title ?? ""}
  wide={true}
  dismissible={true}
  dirty={false}
  busy={busy !== null}
  closeLabel={t.common_close()}
  {onclose}
  footer={accounts.length > 0 ? actions : undefined}
>
  <div class="contents" bind:this={body}>
    {#if shown}
      {#if previous}
        <span class="w-fit" data-badge-back>
          <TextButton
            label={t.common_back()}
            icon={IconName.ARROW_LEFT}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={back}
          />
        </span>
      {/if}
      <div class="flex items-start gap-4">
        <span
          class="grid size-24 shrink-0 place-items-center rounded-lg border bg-muted/40 text-muted-foreground"
        >
          {#if shown.image_url && failedImage !== shown.image_url}<img
              data-picture-exempt={PictureExemption.IN_TILE}
              class="size-18 object-contain"
              src={shown.image_url}
              alt=""
              onerror={() => (failedImage = shown?.image_url ?? null)}
            />{:else}<Icon name={IconName.AWARD} size={40} />{/if}
        </span>
        <div class="flex min-w-0 flex-1 flex-col gap-2.5">
          <div class="flex flex-wrap gap-1.5 empty:hidden">
            {#if badgeMinable(shown, ticker.now)}
              <Badge
                text={t.badges_minable()}
                meaning={BadgeMeaning.ACTIVE}
                icon={IconName.CHECK}
                hint={t.badge_hint_badge_minable()}
              />
            {/if}
            {#if badgeSubs(shown) > 0}
              <SubRequiredBadge count={badgeSubs(shown)} />
            {/if}
            {#if requirement?.ends_at && badgeEnded(shown, ticker.now)}
              <Badge text={t.campaign_ended()} meaning={BadgeMeaning.ENDED} />
            {/if}
            {#if badgeIsNew(shown, ticker.now)}
              <Badge {...badgeProps(NEW_VIEW)} />
            {/if}
          </div>
          {#if shown.description}
            <p class="text-hint text-muted-foreground">{shownName(shown.description)}</p>
          {/if}
          {#if requirement}
            <div class="flex flex-col gap-1 text-hint">
              {#if requirement.required_minutes > 0}
                <RichText
                  text={watchText(minutes(requirement.required_minutes), requirement.repeat)}
                />
              {/if}
              {#if requirement.required_subs > 0}
                <span class="text-muted-foreground">
                  <RichText
                    text={t.badge_dialog_subs({ subCount: strong(requirement.required_subs) })}
                  />
                </span>
              {/if}
              {#if dates}
                <span class="text-muted-foreground"><RichText text={dates} /></span>
              {/if}
              <span class="text-muted-foreground">
                <RichText
                  text={requirement.channel_count > 0
                    ? t.campaign_channels_some({ channelCount: strong(requirement.channel_count) })
                    : categories.length > 1
                      ? t.campaign_channels_categories({ categoryCount: strong(categories.length) })
                      : t.campaign_channels_any()}
                />
              </span>
            </div>
          {/if}
          <div class="flex flex-wrap gap-2 empty:hidden">
            {#if campaign}
              {@const linked = campaign}
              <TextButton
                label={t.badge_dialog_open_campaign()}
                icon={IconName.GIFT}
                variant={ButtonVariant.PRIMARY}
                size={ButtonSize.SM}
                type={ButtonType.BUTTON}
                disabled={false}
                onclick={() => onopencampaign(linked)}
              />
            {/if}
            {#if shown.click_url}
              <ExternalButton
                url={shown.click_url}
                follow={followBadgeLink}
                label={t.campaign_open_twitch()}
                variant={campaign ? ButtonVariant.OUTLINE : ButtonVariant.PRIMARY}
                size={ButtonSize.SM}
                icon={IconName.TWITCH}
              />
            {/if}
            {#if shown.web_url}
              {@const webUrl = shown.web_url}
              <ExternalButton
                url={webUrl}
                label={t.campaign_view_details()}
                ariaLabel={t.campaign_view_details_web({ domain: siteHost() })}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                icon={IconName.GLOBE}
              />
            {/if}
          </div>
        </div>
      </div>

      {#if requirement?.collection || chest.length > 0}
        <section class="flex flex-col gap-2">
          {@render section(t.badge_dialog_collection(), null)}
          {#if requirement?.collection}
            <p class="text-hint text-muted-foreground">
              <RichText text={collectionText(requirement)} />
            </p>
          {/if}
          {#if chest.length > 0}
            <ul class="grid grid-cols-[repeat(auto-fill,minmax(min(170px,100%),1fr))] gap-2">
              {#each chest as possible (badgeKey(possible.set_id, possible.version))}
                {@const key = badgeKey(possible.set_id, possible.version)}
                {@const target = openable(key)}
                <li class="grid" data-badge={key}>
                  <BadgeTile
                    image={possible.image_url}
                    title={possible.title}
                    small={true}
                    onclick={target ? () => openBadge(target) : undefined}
                  />
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      {/if}

      {#if categories.length > 0}
        <section class="flex flex-col gap-2">
          {@render section(t.list_categories_title(), categories.length)}
          <OverflowNames
            items={categories}
            shown={NAMES_SHOWN}
            title={t.list_categories_title()}
            key={(category) => category.name}
            words={(category) => [category.name]}
            class="gap-x-4 gap-y-2 text-hint"
            itemClass="min-w-0"
          >
            {#snippet item(category)}
              <CategoryName
                name={category.name}
                url={categoryUrl(category.name, category.slug)}
                art={categoryArt(category.name, category.box_art_url)}
                size={ThumbSize.XS}
              />
            {/snippet}
          </OverflowNames>
        </section>
      {/if}

      {#if requirement && channels.length > 0}
        {@const liveByLogin = new Map(live.map((channel) => [channel.login, channel]))}
        {@const merged = liveFirst([...liveByLogin.keys()], channels, (login) => login)}
        <section class="flex flex-col gap-2">
          {@render section(
            t.list_channels_title(),
            Math.max(requirement.channel_count, merged.length),
          )}
          <OverflowNames
            items={merged}
            shown={NAMES_SHOWN}
            title={t.list_channels_title()}
            key={(login) => login}
            words={(login) => [
              login,
              (liveByLogin.get(login) ?? knownChannels[login])?.display_name ?? login,
            ]}
            class="gap-x-4 gap-y-2 text-hint"
            itemClass="min-w-0"
            onshow={(logins) => ensureChannels(logins.filter((login) => !liveByLogin.has(login)))}
          >
            {#snippet item(login)}
              {@const channel = liveByLogin.get(login) ?? knownChannels[login]}
              <ChannelLink
                {login}
                name={channel?.display_name ?? login}
                avatar={channel?.avatar_url}
                size={AvatarSize.SM}
                live={liveByLogin.has(login)}
              />
            {/snippet}
          </OverflowNames>
          {#if liveByLogin.size > 0 && requirement.live_channels_read_at}
            <span class="text-hint text-muted-foreground">
              <RichText
                text={t.live_channels_updated({
                  time: strong(relativeTime(requirement.live_channels_read_at, ticker.now)),
                })}
              />
            </span>
          {/if}
        </section>
      {:else if requirement}
        <section class="flex flex-col gap-2">
          {@render section(t.live_channels_title(), live.length || null)}
          {#if live.length > 0}
            <OverflowNames
              items={live}
              shown={NAMES_SHOWN}
              title={t.live_channels_title()}
              key={(channel) => channel.login}
              words={(channel) => [channel.login, channel.display_name]}
              class="gap-x-4 gap-y-2 text-hint"
              itemClass="min-w-0"
            >
              {#snippet item(channel)}
                <ChannelLink
                  login={channel.login}
                  name={channel.display_name}
                  avatar={channel.avatar_url}
                  size={AvatarSize.SM}
                  live={true}
                />
              {/snippet}
            </OverflowNames>
            {#if requirement.live_channels_read_at}
              <span class="text-hint text-muted-foreground">
                <RichText
                  text={t.live_channels_updated({
                    time: strong(relativeTime(requirement.live_channels_read_at, ticker.now)),
                  })}
                />
              </span>
            {/if}
          {:else}
            <span class="text-hint text-muted-foreground">{t.live_channels_empty()}</span>
          {/if}
        </section>
      {/if}

      {#if evolution}
        <section class="flex flex-col gap-2">
          {@render section(t.badge_dialog_evolution(), null)}
          {#if evolution.from}
            {@const source = evolution.from}
            <p class="text-hint text-muted-foreground" data-badge={from && fromKey}>
              <RichText {...sourceSentence(source, from)} />
            </p>
          {:else}
            <p class="text-hint text-muted-foreground">{t.badge_hint_evolution_unknown()}</p>
          {/if}
        </section>
      {/if}

      {#if progress.length > 0}
        <AccountProgressList entries={progress} fill={ProgressFill.BADGES}>
          {#snippet tags(entry)}
            {#if entry.repeat && entry.state !== ProgressState.OWNED}
              <Badge
                text={periodsText(entry.done, entry.repeat)}
                meaning={BadgeMeaning.COUNT}
                icon={IconName.CALENDAR}
              />
            {/if}
            {#if evolution?.from && lacksFrom(entry)}
              {@const { title, image_url } = evolution.from}
              {@const named: TextCategoryType[] = []}
              {@const badge = picturedName(title, tilePicture(image_url), named)}
              <Badge
                text={t.badge_evolution_locked({ badge })}
                meaning={BadgeMeaning.ATTENTION}
                icon={IconName.LOCK}
                hint={t.badge_hint_evolution_locked({ badge })}
                categories={named}
              />
            {/if}
          {/snippet}
        </AccountProgressList>
      {/if}
    {/if}
  </div>
</Dialog>
