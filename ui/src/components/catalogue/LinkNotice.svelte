<script lang="ts">
  import { linkNotice } from "../../lib/accounts/campaign-states.utils";
  import { refreshWhenBack } from "../../lib/accounts/refresh.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Notice from "../ui/Notice.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import { ResolveKind } from "../ui/external-button.constants";
  import { NoticeTone } from "../ui/ui.constants";

  type LinkNoticePropsType = { account: AccountSnapshotType; campaign: CampaignType };

  let { account, campaign }: LinkNoticePropsType = $props();

  const text = $derived(linkNotice(account, campaign));
</script>

{#if text}
  <Notice tone={NoticeTone.WARNING} {text}>
    {#snippet actions()}
      {#if campaign.link_url}
        <ExternalButton
          url={campaign.link_url}
          resolve={{ kind: ResolveKind.CAMPAIGN, accountId: account.id, campaignId: campaign.id }}
          label={t.campaign_link_game()}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          icon={IconName.LINK}
          onfollow={() => refreshWhenBack(account.id)}
        />
      {/if}
    {/snippet}
  </Notice>
{/if}
