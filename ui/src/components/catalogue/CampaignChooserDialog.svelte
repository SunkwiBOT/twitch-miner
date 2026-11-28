<script lang="ts">
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import {
    campaignArtUrl,
    campaignChannelsText,
    campaignEnd,
  } from "../../lib/catalogue/campaign.utils";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import { BadgeTone } from "../../lib/tones.constants";
  import { IconName } from "../../lib/icons.constants";
  import Badge from "../ui/Badge.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { ThumbShape, ThumbSize } from "../ui/picture.constants";

  // ! A stacked calendar row names several campaigns of the same category: picking one opens its
  // own details, the same as a single-campaign row would have opened directly.
  type CampaignChooserDialogPropsType = {
    campaigns: CampaignType[] | null;
    onopen: (campaign: CampaignType) => void;
    onclose: () => void;
  };

  let { campaigns, onopen, onclose }: CampaignChooserDialogPropsType = $props();

  const title = $derived(campaigns?.[0]?.game.name ?? "");
</script>

<Dialog
  open={campaigns !== null}
  {title}
  wide={false}
  closable={true}
  closeOnOutside={true}
  closeLabel={t.common_close()}
  {onclose}
>
  {#if campaigns}
    <List>
      {#each campaigns as campaign (campaign.id)}
        <ListRow
          title={campaign.name}
          details={[campaignEnd(campaign.ends_at, ticker.now), campaignChannelsText(campaign)]}
          onopen={() => onopen(campaign)}
          muted={false}
        >
          {#snippet lead()}
            <!-- ! Every row here shares one category: its own promotional picture (not the
            category's box art, the same for all of them) is what tells them apart. -->
            <Thumb
              src={boxArt(campaign.image_url ?? campaignArtUrl(campaign), BoxArtSize.ROW)}
              round={false}
              contain={false}
              size={ThumbSize.MD}
              shape={ThumbShape.BOX_ART}
              fallback={IconName.GIFT}
            />
          {/snippet}
          {#snippet badges()}
            <Badge
              text={t.catalogue_rewards({
                rewardCount: campaign.drops.length,
                formattedRewardCount: strong(number(campaign.drops.length)),
              })}
              tone={BadgeTone.NEUTRAL}
            />
            {#if campaign.in_inventory}
              <Badge text={t.campaigns_filter_in_progress()} tone={BadgeTone.ACCENT} />
            {/if}
          {/snippet}
        </ListRow>
      {/each}
    </List>
  {/if}
</Dialog>
