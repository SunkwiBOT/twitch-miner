<script lang="ts">
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import { subsRequiredOf } from "../../lib/accounts/drops.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import {
    READY_VIEW,
    REWARD_WAITING_VIEW,
    subRequiredText,
  } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import { BADGE_OWNED_VIEW } from "../../lib/badges/creator-badges.constants";
  import {
    creatorBadgeObtained,
    creatorBadgeWatched,
    type CreatorBadgeType,
  } from "../../lib/badges/creator-badges.utils";
  import { rewardCount } from "../../lib/catalogue/campaign-progress.utils";
  import { campaignEnd } from "../../lib/catalogue/campaign.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { nameText, strong } from "../../lib/text.utils";
  import { dropClaimable } from "../../platform/drops";
  import CreatorChat from "./CreatorChat.svelte";
  import Badge from "../ui/Badge.svelte";
  import LinkText from "../ui/LinkText.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import RichText from "../ui/RichText.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import Tip from "../ui/Tip.svelte";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import {
    CARD_LIFT_CLASSES,
    dropLook,
    ProgressFill,
    ProgressLayout,
    RAISED_CLASSES,
    STRETCHED_BUTTON_CLASSES,
  } from "../ui/ui.constants";

  // ! `state`: what it waits for on this account, none for a badge no watching earns or while the
  // core has not said yet.
  type CreatorBadgeCardPropsType = {
    badge: CreatorBadgeType;
    state: CampaignStateViewType | undefined;
    farmed: boolean;
    now: number;
    onopen: () => void;
  };

  let { badge, state, farmed, now, onopen }: CreatorBadgeCardPropsType = $props();

  const drop = $derived(badge.drop);
  const watched = $derived(creatorBadgeWatched(badge));
  const count = $derived(drop ? rewardCount(drop) : null);
</script>

<!-- ! The title button covers the whole card; the channel's link and the hinted badges sit above it. -->
<div class="group flex min-w-0" data-creator-badge={badge.key}>
  <article
    class="relative flex min-w-0 flex-1 gap-3 rounded-lg border bg-card p-3 {CARD_LIFT_CLASSES}"
  >
    <Thumb
      src={badge.image}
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
      <span class={[RAISED_CLASSES, "w-fit max-w-full"]}>
        <CreatorChat creator={badge.creator} />
      </span>
      <div class={[RAISED_CLASSES, "flex w-fit max-w-full flex-wrap gap-1.5 empty:hidden"]}>
        {#if creatorBadgeObtained(badge)}
          <Badge {...badgeProps(BADGE_OWNED_VIEW)} wraps={true} />
        {:else if drop && dropClaimable(drop)}
          <Badge {...badgeProps(READY_VIEW)} wraps={true} />
        {:else if state}
          <Badge {...state} wraps={true} />
        {:else if watched}
          {#if badge.creator.live}
            <Badge {...badgeProps(REWARD_WAITING_VIEW)} wraps={true} />
          {/if}
        {:else if drop}
          <Badge
            text={subRequiredText(subsRequiredOf([drop]))}
            meaning={BadgeMeaning.ATTENTION}
            icon={IconName.ALERT}
            wraps={true}
          />
        {:else if badge.places !== null}
          <Badge
            text={t.creator_badge_top({ places: strong(badge.places) })}
            meaning={BadgeMeaning.ATTENTION}
            icon={IconName.TROPHY}
            wraps={true}
          />
        {/if}
      </div>
      {#if !creatorBadgeObtained(badge)}
        {#if count && watched}
          <ProgressLine
            current={count.current}
            required={count.required}
            label={count.label}
            stated={true}
            layout={ProgressLayout.BESIDE}
            look={dropLook(farmed)}
            fill={ProgressFill.BADGES}
          />
        {:else}
          <p class="text-xs text-muted-foreground">
            {drop ? t.creator_badge_subs_reason() : t.creator_badge_top_reason()}
          </p>
        {/if}
      {/if}
      <Parts class="text-xs text-muted-foreground">
        <Part>
          <RichText text={campaignDates(badge.event.starts_at, badge.event.ends_at)} />
        </Part><Part><RichText text={campaignEnd(badge.event.ends_at, now)} /></Part>
      </Parts>
    </div>
  </article>
</div>
