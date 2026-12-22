<script lang="ts">
  import { badgeChannelsText, badgeKey, badgeOwnedByAny } from "../../lib/badges/badges.utils";
  import type { GlobalBadgeType } from "../../lib/bindings/GlobalBadgeType";
  import { campaignEnd } from "../../lib/catalogue/campaign.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Badge from "../ui/Badge.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";

  // ! A stacked calendar row names several badges of the same category or collection: picking one
  // opens its own details, the same as a single-badge row would have opened directly.
  type BadgeChooserDialogPropsType = {
    group: GlobalBadgeType[] | null;
    onopen: (badge: GlobalBadgeType) => void;
    onclose: () => void;
  };

  let { group, onopen, onclose }: BadgeChooserDialogPropsType = $props();

  const accounts = $derived(app.snapshot?.accounts ?? []);
  const title = $derived(group?.[0]?.requirement?.category_name ?? group?.[0]?.title ?? "");
</script>

<Dialog
  open={group !== null}
  {title}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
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
            ? [
                requirement.starts_at
                  ? campaignDates(requirement.starts_at, requirement.ends_at)
                  : "",
                campaignEnd(requirement.ends_at, ticker.now),
                badgeChannelsText(requirement),
              ]
            : requirement
              ? [badgeChannelsText(requirement)]
              : []}
          onopen={() => onopen(badge)}
          muted={false}
        >
          {#snippet lead()}
            <Thumb
              src={badge.image_url}
              kind={PictureKind.TILE}
              size={ThumbSize.MD}
              fallback={{ name: badge.title }}
            />
          {/snippet}
          {#snippet badges()}
            {#if badgeOwnedByAny(badge, accounts)}
              <Badge text={t.campaigns_filter_in_progress()} meaning={BadgeMeaning.PENDING} />
            {/if}
          {/snippet}
        </ListRow>
      {/each}
    </List>
  {/if}
</Dialog>
