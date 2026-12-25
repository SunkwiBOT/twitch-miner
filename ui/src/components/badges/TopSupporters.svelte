<script lang="ts">
  import type { TopSupportersType } from "../../lib/bindings/TopSupportersType";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import RichText from "../ui/RichText.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";

  type TopSupportersPropsType = { supporters: TopSupportersType };

  let { supporters }: TopSupportersPropsType = $props();
</script>

<div class="flex min-w-0 items-center gap-2.5" data-top-supporters>
  <Thumb
    src={supporters.badge.image_url}
    kind={PictureKind.TILE}
    size={ThumbSize.MD}
    fallback={{ name: supporters.badge.title }}
  />
  <span class="flex min-w-0 flex-col text-hint">
    <span class="font-semibold">{shownName(supporters.badge.title)}</span>
    <span><RichText text={t.creator_badge_top({ places: strong(supporters.places) })} /></span>
    <span class="text-muted-foreground">{t.creator_badge_top_reason()}</span>
  </span>
</div>
