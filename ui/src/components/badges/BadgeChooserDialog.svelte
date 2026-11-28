<script lang="ts">
  import { badgeChannelsText, badgeKey, badgeOwnedByAny } from "../../lib/badges/badges.utils";
  import type { GlobalBadgeType } from "../../lib/bindings/GlobalBadgeType";
  import { campaignEnd } from "../../lib/catalogue/campaign.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { BadgeTone } from "../../lib/tones.constants";
  import { IconName } from "../../lib/icons.constants";
  import Badge from "../ui/Badge.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { ThumbShape, ThumbSize } from "../ui/picture.constants";

  // ! A stacked calendar row names several badges of the same category or collection: picking one
  // opens its own details, the same as a single-badge row would have opened directly.
  type BadgeChooserDialogPropsType = {
    group: GlobalBadgeType[] | null;
    onopen: (badge: GlobalBadgeType) => void;
    onclose: () => void;
  };

  let { group, onopen, onclose }: BadgeChooserDialogPropsType = $props();

  const accounts = $derived(app.snapshot?.accounts ?? []);
  const title = $derived(group?.[0]?.requirement?.game_name ?? group?.[0]?.title ?? "");
</script>

<Dialog
  open={group !== null}
  {title}
  wide={false}
  closable={true}
  closeOnOutside={true}
  closeLabel={t.common_close()}
  {onclose}
>
  {#if group}
    <List>
      {#each group as badge (badgeKey(badge.set_id, badge.version_id))}
        {@const requirement = badge.requirement}
        <ListRow
          title={badge.title}
          details={requirement?.ends_at
            ? [campaignEnd(requirement.ends_at, ticker.now), badgeChannelsText(requirement)]
            : requirement
              ? [badgeChannelsText(requirement)]
              : []}
          onopen={() => onopen(badge)}
          muted={false}
        >
          {#snippet lead()}
            <Thumb
              src={badge.image_url}
              round={false}
              contain={true}
              size={ThumbSize.MD}
              shape={ThumbShape.SQUARE}
              fallback={IconName.AWARD}
            />
          {/snippet}
          {#snippet badges()}
            {#if badgeOwnedByAny(badge, accounts)}
              <Badge text={t.campaigns_filter_in_progress()} tone={BadgeTone.ACCENT} />
            {/if}
          {/snippet}
        </ListRow>
      {/each}
    </List>
  {/if}
</Dialog>
