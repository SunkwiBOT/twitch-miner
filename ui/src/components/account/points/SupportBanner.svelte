<script lang="ts">
  import { NoticeKey } from "../../../lib/bindings/NoticeKey";
  import { number, points } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import type { PointsBannerPropsType } from "../../../lib/points/points.utils";
  import { SUPPORT_BOTS } from "../../../lib/points/support.constants";
  import { supportOn } from "../../../lib/points/support.svelte";
  import { supportDays, supportHours } from "../../../lib/points/support.utils";
  import { app } from "../../../lib/state/app.svelte";
  import { linkMarker, strong } from "../../../lib/text.utils";
  import { supportOffer } from "../../../platform/support";
  import SupportOfferButtons from "../../SupportOfferButtons.svelte";
  import DismissibleNotice from "../../ui/DismissibleNotice.svelte";
  import RichText from "../../ui/RichText.svelte";
  import { NoticeTone } from "../../ui/ui.constants";

  // ! An account that does not watch DropsAlerts, until the user closes it for that account.
  // `besideChannels`: shown above the channels list itself, « below » instead of a link to it.
  let { account, besideChannels, onchannels, help = false }: PointsBannerPropsType = $props();

  const login = $derived(app.snapshot?.support_channel ?? null);
  const reward = $derived(app.snapshot?.support_reward ?? null);
  const offer = $derived(supportOffer?.(account) ?? null);
  const hours = $derived(reward ? supportHours(reward.cost) : null);
  const days = $derived(hours ? supportDays(hours) : null);
</script>

{#if login !== null && !supportOn(account, login) && reward && offer && hours && days}
  <!-- ! Where DropsAlerts is watched, what its points unlock and how long that takes read as one
       paragraph. -->
  {#snippet body()}
    <p>
      <RichText
        text={besideChannels
          ? t.support_banner_where_below()
          : t.support_banner_where_tab({ channels: linkMarker(0) })}
        links={[{ label: t.account_points_streamers(), open: onchannels }]}
      />
      <RichText
        text={t.support_banner_rewards({
          cost: points(reward.cost, login),
          days: strong(reward.days),
          bots: strong(SUPPORT_BOTS),
          servers: strong(reward.servers),
        })}
      />
      <RichText
        text={t.support_banner_time({
          cost: points(reward.cost, login),
          fast: strong(number(hours.fast)),
          slow: strong(number(hours.slow)),
          fastDays: strong(number(days.fast)),
          slowDays: strong(number(days.slow)),
          days: strong(reward.days),
        })}
      />
    </p>
  {/snippet}
  {#snippet actions()}<SupportOfferButtons {offer} more={false} />{/snippet}
  <DismissibleNotice
    accounts={[account]}
    notice={NoticeKey.SUPPORT_BANNER}
    tone={NoticeTone.INFO}
    label={t.support_banner_title()}
    title={t.support_banner_title()}
    {body}
    {actions}
    {help}
  />
{/if}
