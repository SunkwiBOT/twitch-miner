<script lang="ts">
  import type { StreamerBadgePropsType } from "../../../lib/accounts/streamer-slots.types";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import Badge from "../../ui/Badge.svelte";

  // ! A channel turned on whose live updates find no room in the account's: off for them, with why.
  let { account, login, view }: StreamerBadgePropsType = $props();

  const missed = $derived(
    view?.channel !== undefined &&
      !view.live_updates &&
      account.settings.channel_points.streamers.some((s) => s.login === login && s.enabled),
  );
</script>

{#if missed}<Badge
    text={t.badge_live_updates_missed()}
    meaning={BadgeMeaning.OFF}
    icon={IconName.RADIO}
    hint={t.badge_hint_live_updates_missed()}
  />{/if}
