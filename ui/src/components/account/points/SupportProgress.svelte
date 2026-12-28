<script lang="ts">
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { supportChannelOf } from "../../../platform/support";
  import type { StreamerBadgePropsType } from "../../../lib/accounts/streamer-slots.types";
  import type { AccountSettingsType } from "../../../lib/bindings/AccountSettingsType";
  import { streamerExcluded } from "../../../lib/accounts/exclusions.utils";
  import { number, points } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { updateAccountSettings } from "../../../lib/state/account-settings.svelte";
  import { app } from "../../../lib/state/app.svelte";
  import { accountChange, changedWhenSaved } from "../../../lib/state/bulk.svelte";
  import { ChangeKind } from "../../../lib/state/state.constants";
  import { strong } from "../../../lib/text.utils";
  import ProgressLine from "../../ui/ProgressLine.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SupportRedeem from "./SupportRedeem.svelte";
  import { ProgressFill, ProgressLayout, ProgressLook } from "../../ui/ui.constants";

  let { account, login, view }: StreamerBadgePropsType = $props();

  const reward = $derived(app.snapshot?.support_reward);
  // ! Known the moment the row exists, before any telemetry does: a freshly turned on DropsAlerts
  // still gets its own bar, empty, rather than none at all.
  const balance = $derived(view?.points.balance ?? 0);

  const excluded = $derived(streamerExcluded(account, login));
  const full = $derived(!!reward && balance >= reward.cost);
  const automatic = $derived(account.settings.channel_points.support_redeem);

  // ! The only place the automatic redeem is turned on or off, saved at once like the row's own
  // switch.
  const setRedeem = (redeem: boolean): void => {
    const apply = (settings: AccountSettingsType): void => {
      settings.channel_points.support_redeem = redeem;
    };

    void changedWhenSaved(
      updateAccountSettings(account.id, apply),
      account.id,
      accountChange(ChangeKind.SETTINGS),
      apply,
    );
  };
</script>

{#if reward && login === supportChannelOf(account)}
  <!-- ! Under the row, across its whole width (`PLATFORM_STREAMER_FOOTERS`), apart from it. Its
       count stays written once full, beside the redeem moment. -->
  <div class="flex flex-col gap-2 pt-3 pb-1" data-support-progress>
    <ProgressLine
      current={Math.min(balance, reward.cost)}
      required={reward.cost}
      label={t.support_progress({
        balance: points(balance, login),
        cost: strong(number(reward.cost)),
        days: strong(reward.days),
      })}
      reached={t.support_progress_reached()}
      layout={ProgressLayout.UNDER}
      fill={ProgressFill.PREMIUM}
      look={view?.watching ? ProgressLook.MINED : ProgressLook.PLAIN}
    />
    {#if excluded}
      <p class="text-xs text-muted-foreground" data-support-excluded>
        {t.streamer_excluded_hint()}
      </p>
    {:else}
      <SupportRedeem {account} {login} days={reward.days} offered={full && !automatic} />
      <label
        class="flex w-fit cursor-pointer items-center gap-2 text-xs"
        data-support-redeem
        data-setting-title
      >
        <Checkbox checked={automatic} onCheckedChange={(checked) => setRedeem(checked === true)} />
        <!-- ! A setting's title: DropsAlerts stays its brand's link, as in a switch's (`Setting`);
           a click on the link follows it, never the box. -->
        <span><RichText text={t.support_redeem()} /></span>
      </label>
      {#if full && automatic}
        <p class="text-xs text-muted-foreground" data-support-soon>{t.support_redeem_soon()}</p>
      {/if}
    {/if}
  </div>
{/if}
