<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { NoticeKey } from "../../../lib/bindings/NoticeKey";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { strong } from "../../../lib/text.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import DismissibleNotice from "../../ui/DismissibleNotice.svelte";
  import Icon from "../../ui/Icon.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Value from "../../ui/Value.svelte";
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
  // ! The cost is drawn as the channel points icon then the bold number, cut out of the sentence.
  const COST_MARK = "\u0000";

  const [before, after] = $derived(
    t
      .spam_support_text({ points: strong(number(FOLLOW_POINTS)), cost: COST_MARK })
      .split(COST_MARK),
  );
</script>

{#snippet body()}
  <p>
    <RichText text={before ?? ""} /><span class="inline-flex items-center gap-0.5">
      <span class="text-link"><Icon name={IconName.CHANNEL_POINTS} size={13} /></span><Value
        text={number(TEST_REWARD_COST)}
      />
    </span><RichText text={after ?? ""} />
  </p>
{/snippet}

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
    onclick={open}
  />
{/snippet}

<DismissibleNotice
  accounts={[account]}
  notice={NoticeKey.SPAM_GUIDE}
  tone={NoticeTone.INFO}
  label={t.spam_support_title()}
  title={t.spam_support_title()}
  {body}
  {actions}
  {help}
/>
