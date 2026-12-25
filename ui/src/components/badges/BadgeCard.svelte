<script lang="ts">
  import { cn } from "$lib/utils";
  import { badgeCategories, badgeChannels } from "../../lib/badges/badge-details.utils";
  import {
    badgeEnded,
    badgeIsNew,
    badgeMinable,
    badgeSubs,
    collectionText,
  } from "../../lib/badges/badges.utils";
  import { BadgeSource } from "../../lib/bindings/BadgeSource";
  import type { GlobalBadgeType } from "../../lib/bindings/GlobalBadgeType";
  import { categoryUrl, watchText } from "../../lib/catalogue/campaign.utils";
  import { catalogueCampaign } from "../../lib/catalogue/catalogue.svelte";
  import { tilePicture } from "../../lib/catalogue/campaign-picture.utils";
  import { categoryArt } from "../../lib/catalogue/categories.utils";
  import { ensureChannels, knownChannels } from "../../lib/channels/channels.svelte";
  import { minutes } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { nameText, picturedName, strong, type TextCategoryType } from "../../lib/text.utils";
  import { formatDate } from "../../lib/time/time.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import Badge from "../ui/Badge.svelte";
  import LinkText from "../ui/LinkText.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import SubRequiredBadge from "../catalogue/SubRequiredBadge.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import CategoryName from "../ui/CategoryName.svelte";
  import OverflowNames from "../ui/OverflowNames.svelte";
  import { CARD_NAMES_SHOWN } from "../ui/name-list.constants";
  import { NEW_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import Thumb from "../ui/Thumb.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { CARD_LIFT_CLASSES, RAISED_CLASSES, STRETCHED_BUTTON_CLASSES } from "../ui/ui.constants";
  import { IconName } from "../../lib/icons.constants";
  import { LinkMark, LinkSize, LinkTone } from "../ui/link.constants";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";

  type BadgeCardPropsType = {
    badge: GlobalBadgeType;
    now: number;
    evolvesFrom: GlobalBadgeType | undefined;
    onopen: () => void;
  };

  let { badge, now, evolvesFrom, onopen }: BadgeCardPropsType = $props();

  const requirement = $derived(badge.requirement);
  const linkedCampaign = $derived(
    requirement?.campaign_id ? catalogueCampaign(requirement.campaign_id) : undefined,
  );
  const ended = $derived(badgeEnded(badge, now));

  const categories = $derived(requirement ? badgeCategories(requirement) : []);
  const channels = $derived(requirement ? badgeChannels(requirement, linkedCampaign) : []);
</script>

<!-- ! The title button covers the whole card; links, hinted badges and the details button sit above it. -->
<div class="group flex min-w-0">
  <article
    class="relative flex min-w-0 flex-1 gap-3 rounded-lg border bg-card p-3 {CARD_LIFT_CLASSES}"
  >
    <Thumb
      src={badge.image_url}
      kind={PictureKind.TILE}
      size={ThumbSize.XL}
      fallback={{ name: badge.title }}
    />
    <div class="flex min-w-0 flex-1 flex-col gap-1.5">
      <h3 class="flex min-w-0 text-sm font-semibold">
        <Tip text={nameText(badge.title)} whenCut={true}>
          {#snippet children(props)}
            <button
              {...props}
              class={[
                STRETCHED_BUTTON_CLASSES,
                "group/link block min-w-0 truncate after:rounded-lg",
              ]}
              type="button"
              onclick={onopen}
            >
              <LinkText text={badge.title} mark={LinkMark.NONE} size={LinkSize.MD} fit={true} />
            </button>
          {/snippet}
        </Tip>
      </h3>
      <TextButton
        label={t.campaign_details()}
        icon={IconName.EYE}
        name={t.badge_card_details({ badge: badge.title })}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        class="absolute top-2 right-2 z-10 opacity-0 group-hover:opacity-100 group-has-focus-visible:opacity-100"
        onclick={onopen}
      />
      <div class={[RAISED_CLASSES, "flex flex-wrap gap-1.5 empty:hidden"]}>
        {#if badgeMinable(badge, now)}
          <Badge
            text={t.badges_minable()}
            meaning={BadgeMeaning.ACTIVE}
            icon={IconName.CHECK}
            hint={t.badge_hint_badge_minable()}
          />
        {/if}
        {#if badgeSubs(badge) > 0}
          <SubRequiredBadge count={badgeSubs(badge)} />
        {/if}
        {#if evolvesFrom}
          {@const named: TextCategoryType[] = []}
          {@const from = picturedName(evolvesFrom.title, tilePicture(evolvesFrom.image_url), named)}
          <Badge
            text={t.badge_evolution({ badge: from })}
            meaning={BadgeMeaning.LABEL}
            hint={t.badge_hint_evolution({ badge: from })}
            categories={named}
          />
        {/if}
        {#if requirement?.ends_at && ended}
          <Badge text={t.campaign_ended()} meaning={BadgeMeaning.ENDED} />
        {/if}
        {#if badgeIsNew(badge, now)}
          <Badge {...badgeProps(NEW_VIEW)} />
        {/if}
      </div>
      {#if badge.description}
        <p class="line-clamp-2 text-xs text-muted-foreground">{shownName(badge.description)}</p>
      {/if}
      {#if requirement}
        <div class="flex flex-col gap-0.5 text-xs">
          <div class="flex min-w-0 flex-wrap items-center gap-x-1.5">
            {#if requirement.required_minutes > 0}
              <RichText
                text={watchText(minutes(requirement.required_minutes), requirement.repeat)}
              />
            {/if}
            {#if categories.length > 0}
              <OverflowNames
                items={categories}
                shown={CARD_NAMES_SHOWN}
                title={t.list_categories_title()}
                key={(category) => category.name}
                words={(category) => [category.name]}
                class="contents"
                itemClass={cn(RAISED_CLASSES, "inline-flex max-w-full min-w-0")}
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
            {/if}
          </div>
          {#if requirement.source === BadgeSource.DROPS}
            <div class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-muted-foreground">
              {#if requirement.channel_count > 0}
                <RichText
                  text={t.campaign_channels_some({
                    channelCount: strong(requirement.channel_count),
                  })}
                />
                <OverflowNames
                  items={channels}
                  shown={CARD_NAMES_SHOWN}
                  title={t.list_channels_title()}
                  key={(login) => login}
                  words={(login) => [login, knownChannels[login]?.display_name ?? login]}
                  class="contents"
                  itemClass={RAISED_CLASSES}
                  onshow={ensureChannels}
                >
                  {#snippet item(login)}
                    {@const channel = knownChannels[login]}
                    <ChannelLink
                      {login}
                      name={channel?.display_name ?? login}
                      avatar={channel?.avatar_url}
                    />
                  {/snippet}
                </OverflowNames>
              {:else if requirement.categories.length > 1}
                <RichText
                  text={t.campaign_channels_categories({
                    categoryCount: strong(requirement.categories.length),
                  })}
                />
              {:else}
                {t.campaign_channels_any()}
              {/if}
            </div>
          {/if}
          {#if requirement.collection}
            <span class="text-muted-foreground">
              <RichText text={collectionText(requirement)} />
            </span>
          {:else if requirement.campaign_name}
            {#if linkedCampaign}
              <span class={[RAISED_CLASSES, "min-w-0 truncate text-muted-foreground"]}>
                <TextLink
                  text={requirement.campaign_name}
                  target={{ open: () => openCampaignSheet(linkedCampaign, null) }}
                  size={LinkSize.SM}
                  tone={LinkTone.MUTED}
                />
              </span>
            {:else}
              <span class="truncate text-muted-foreground">
                {shownName(requirement.campaign_name)}
              </span>
            {/if}
          {/if}
          {#if requirement.ends_at && !ended}
            <span class="text-muted-foreground">
              <RichText
                text={requirement.starts_at
                  ? campaignDates(requirement.starts_at, requirement.ends_at)
                  : t.badges_until({ date: strong(formatDate(requirement.ends_at, true)) })}
              />
            </span>
          {/if}
        </div>
      {/if}
    </div>
  </article>
</div>
