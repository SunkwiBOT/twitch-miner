<script lang="ts">
  import type { StreamerListNotePropsType } from "../../../lib/accounts/streamer-slots.types";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { LiveUpdatesState } from "../../../lib/bindings/LiveUpdatesState";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { strong } from "../../../lib/text.utils";
  import Badge from "../../ui/Badge.svelte";

  // ! The channels Twitch sends live updates for, among those asking for them, beside the list whose
  // order decides which ones get them.
  let { account }: StreamerListNotePropsType = $props();

  const counted = $derived({
    count: strong(number(account.live_updated_channels)),
    max: strong(number(account.live_update_channels)),
  });
  const view = $derived.by(() => {
    switch (account.live_updates_state) {
      case LiveUpdatesState.OFF:
        return {
          text: t.channel_points_live_updates_off(),
          hint: t.channel_points_live_updates_off_hint(),
          meaning: BadgeMeaning.OFF,
        };
      case LiveUpdatesState.CONNECTING:
        return {
          text: t.channel_points_live_updates_count(counted),
          hint: t.channel_points_live_updates_connecting_hint(),
          meaning: BadgeMeaning.ATTENTION,
        };
      case LiveUpdatesState.ON:
        return {
          text: t.channel_points_live_updates_count(counted),
          hint: t.channel_points_live_updates_hint(),
          meaning:
            account.live_updated_channels < account.live_update_channels
              ? BadgeMeaning.ATTENTION
              : BadgeMeaning.COUNT,
        };
    }
  });
</script>

<span data-live-updates-count={account.live_updates_state}>
  <Badge text={view.text} meaning={view.meaning} icon={IconName.RADIO} hint={view.hint} />
</span>
