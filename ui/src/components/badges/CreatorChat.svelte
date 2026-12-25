<script lang="ts">
  import type { CreatorType } from "../../lib/bindings/CreatorType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { linkMarker } from "../../lib/text.utils";
  import { channelUrl } from "../../platform/links";
  import ChannelAvatar from "../ui/ChannelAvatar.svelte";
  import LinkPair from "../ui/LinkPair.svelte";
  import LinkTwin from "../ui/LinkTwin.svelte";
  import RichText from "../ui/RichText.svelte";
  import { AvatarSize } from "../ui/picture.constants";

  type CreatorChatPropsType = { creator: CreatorType };

  let { creator }: CreatorChatPropsType = $props();

  const target = $derived({ url: channelUrl(creator.login) });
</script>

<!-- ! Under it, the room of the LIVE mark that stands out of the picture. -->
<span class="flex w-fit max-w-full items-center gap-2.5 pb-1 text-hint" data-only-in-chat>
  <LinkPair>
    <LinkTwin {target} live={creator.live}>
      <ChannelAvatar
        url={creator.avatar_url}
        name={creator.display_name}
        size={AvatarSize.LG}
        live={creator.live}
      />
    </LinkTwin>
    <span class="min-w-0">
      <RichText
        text={t.creator_badge_only_in({ channel: linkMarker(0) })}
        links={[{ label: creator.display_name, ...target }]}
      />
    </span>
  </LinkPair>
</span>
