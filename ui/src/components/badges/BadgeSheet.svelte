<script lang="ts">
  import { badgeList } from "../../lib/badges/badges.svelte";
  import { badgeKey } from "../../lib/badges/badges.utils";
  import type { GlobalBadgeType } from "../../lib/bindings/GlobalBadgeType";
  import { app } from "../../lib/state/app.svelte";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import BadgeDialog from "./BadgeDialog.svelte";

  // ! A sheet keeps no frozen copy: a badge gone from the data closes the dialog on its own.
  const liveBadge = $derived.by((): GlobalBadgeType | null => {
    const sheet = app.badgeSheet;

    if (!sheet) {
      return null;
    }

    const match = (badge: GlobalBadgeType): boolean =>
      badgeKey(badge.set_id, badge.version_id) === sheet.key;

    return badgeList.badges.find(match) ?? null;
  });
</script>

<BadgeDialog
  badge={liveBadge}
  badges={badgeList.badges}
  sheet={app.badgeSheet}
  onopencampaign={(campaign) => openCampaignSheet(campaign, app.badgeSheet?.accountId ?? null)}
  onclose={() => (app.badgeSheet = null)}
/>
