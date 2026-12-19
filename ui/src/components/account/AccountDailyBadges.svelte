<script lang="ts">
  import { openBadgeLink } from "../../platform/client";
  import { unlockNotices } from "../../lib/badges/daily-watch.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { openAndNotify } from "../../lib/state/toasts";
  import { strong } from "../../lib/text.utils";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Notice from "../ui/Notice.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import DailyWatchPanel from "./badges/DailyWatchPanel.svelte";

  // ! The farm order tab's middle column: the badges watched each day, after the ones to unlock.
  type AccountDailyBadgesPropsType = { account: AccountSnapshotType };

  let { account }: AccountDailyBadgesPropsType = $props();
</script>

<div class="flex min-w-0 flex-col gap-5" data-daily-column>
  {#each unlockNotices(account) as notice (notice.key)}
    <Notice
      tone={NoticeTone.INFO}
      text={t.daily_watch_unlock({ badge: strong(notice.badge), next: strong(notice.next) })}
    >
      {#snippet actions()}
        <ExternalButton
          url={notice.url}
          label={t.daily_watch_unlock_open()}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          icon={IconName.TWITCH}
          follow={(event, linkUrl) => {
            event.preventDefault();
            void openAndNotify(linkUrl, () => openBadgeLink(notice.key, linkUrl));
          }}
        />
      {/snippet}
    </Notice>
  {/each}
  <DailyWatchPanel {account} />
</div>
