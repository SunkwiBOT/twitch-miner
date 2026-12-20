<script lang="ts">
  import type { StreamerListNotePropsType } from "../../../lib/accounts/streamer-slots.types";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import Badge from "../../ui/Badge.svelte";

  // ! The channels asking for live updates against the ones Twitch sends them for, beside the list
  // whose order decides which ones get them.
  let { account }: StreamerListNotePropsType = $props();

  const max = $derived(coreLimits().live_update_channels_max);
  const count = $derived(account.live_update_channels);
</script>

<span data-live-updates-count>
  <Badge
    text={t.channel_points_live_updates_count({
      count: strong(number(count)),
      max: strong(number(max)),
    })}
    meaning={count > max ? BadgeMeaning.ATTENTION : BadgeMeaning.COUNT}
    icon={IconName.RADIO}
    hint={t.channel_points_live_updates_hint({ max: strong(number(max)) })}
  />
</span>
