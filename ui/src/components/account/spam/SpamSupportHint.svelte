<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { NoticeKey } from "../../../lib/bindings/NoticeKey";
  import { points } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { app } from "../../../lib/state/app.svelte";
  import ActionButton from "../../ui/ActionButton.svelte";
  import DismissibleNotice from "../../ui/DismissibleNotice.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { NoticeTone } from "../../ui/ui.constants";

  // ! The page's guide on top, until its × closes it for this account; with `help`, its « ? » by
  // the channels' title once closed.
  type SpamSupportHintPropsType = {
    account: AccountSnapshotType;
    onopen: () => Promise<void>;
    help?: boolean;
  };

  let { account, onopen, help = false }: SpamSupportHintPropsType = $props();

  let opening = $state(false);

  const open = async (): Promise<void> => {
    opening = true;

    try {
      await onopen();
    } finally {
      opening = false;
    }
  };

  // ! Twitch's own reward for a new follow, and what each of DropsAlerts' test rewards costs.
  const FOLLOW_POINTS = 300;
  const TEST_REWARD_COST = 1;

  const support = $derived(app.snapshot?.support_channel);
</script>

{#snippet actions()}
  <ActionButton
    icon={IconName.ZAP}
    label={t.spam_support_try()}
    busyLabel={t.common_opening()}
    busy={opening}
    disabled={false}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    external={true}
    onclick={open}
  />
{/snippet}

<DismissibleNotice
  accounts={[account]}
  notice={NoticeKey.SPAM_GUIDE}
  tone={NoticeTone.INFO}
  label={t.spam_support_title()}
  title={t.spam_support_title()}
  text={t.spam_support_text({
    points: points(FOLLOW_POINTS, support),
    cost: points(TEST_REWARD_COST, support),
  })}
  {actions}
  {help}
/>
