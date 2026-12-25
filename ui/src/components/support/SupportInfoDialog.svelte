<script lang="ts">
  import { number, points } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { SUPPORT_BOTS } from "../../lib/points/support.constants";
  import {
    closeSupportInfo,
    showSupportRow,
    supportInfo,
  } from "../../lib/points/support-info.svelte";
  import { supportDays, supportHours } from "../../lib/points/support.utils";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import { supportOffer } from "../../platform/support";
  import SupportEnableButton from "../SupportEnableButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  // ! What DropsAlerts unlocks, opened by « More info » beside the offer of a free place, with
  // its own « Turn on » and the way to its row in the account's channel list.
  const account = $derived(
    app.snapshot?.accounts.find((a) => a.id === supportInfo.accountId) ?? null,
  );
  const reward = $derived(app.snapshot?.support_reward ?? null);
  const login = $derived(app.snapshot?.support_channel ?? null);
  const offer = $derived(account ? (supportOffer?.(account) ?? null) : null);
  const hours = $derived(reward ? supportHours(reward.cost) : null);
  const days = $derived(hours ? supportDays(hours) : null);
</script>

<Dialog
  open={account !== null && reward !== null}
  title={t.support_banner_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={closeSupportInfo}
>
  {#if account && reward && hours && days}
    <div class="flex flex-col gap-3 text-sm text-muted-foreground" data-support-info>
      <p class="m-0"><RichText text={t.support_hint()} /></p>
      <p class="m-0">
        <RichText
          text={t.support_banner_rewards({
            cost: points(reward.cost, login ?? undefined),
            days: strong(reward.days),
            bots: strong(SUPPORT_BOTS),
            servers: strong(reward.servers),
          })}
        />
      </p>
      <p class="m-0">
        <RichText
          text={t.support_banner_time({
            cost: points(reward.cost, login ?? undefined),
            fast: strong(number(hours.fast)),
            slow: strong(number(hours.slow)),
            fastDays: strong(number(days.fast)),
            slowDays: strong(number(days.slow)),
            days: strong(reward.days),
          })}
        />
      </p>
      <div class="flex flex-wrap gap-2">
        {#if offer}
          <SupportEnableButton
            {offer}
            onclick={() => {
              void offer.enable();
              closeSupportInfo();
            }}
          />
        {/if}
        {#if login}
          {@const channel = login}
          <TextButton
            label={t.overview_support_row()}
            icon={IconName.CHANNEL_POINTS}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => showSupportRow(account.id, channel)}
          />
        {/if}
      </div>
    </div>
  {/if}
</Dialog>
