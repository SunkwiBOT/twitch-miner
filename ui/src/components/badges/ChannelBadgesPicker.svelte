<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { channelOffers, type ChannelOfferType } from "../../lib/badges/channel-badges.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { accountPerson, personMarker } from "../../lib/text.utils";
  import AddPicker from "../ui/AddPicker.svelte";
  import ChannelAvatar from "../ui/ChannelAvatar.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import { AvatarSize } from "../ui/picture.constants";
  import ChannelBadges from "./ChannelBadges.svelte";

  // ! Apart from the events, which are farmed: the badges any other means earns, one channel at a time.
  type ChannelBadgesPickerPropsType = { account: AccountSnapshotType };

  let { account }: ChannelBadgesPickerPropsType = $props();

  let chosen = $state.raw<ChannelOfferType | null>(null);
</script>

{#snippet lead(channel: ChannelOfferType)}
  <ChannelAvatar
    url={channel.avatar_url}
    name={channel.display_name}
    size={AvatarSize.MD}
    live={channel.live}
  />
{/snippet}

<section
  class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-card p-3"
  data-channel-badges-picker
>
  <div class="flex min-w-0 flex-[1_1_16rem] flex-col gap-0.5">
    <h2 class="text-sm font-semibold">{t.channel_badges_title()}</h2>
    <p class="text-hint text-muted-foreground">{t.channel_badges_text()}</p>
  </div>
  <AddPicker
    label={t.channel_badges_pick()}
    icon={IconName.EYE}
    placeholder={t.spam_search_placeholder()}
    description={t.channel_badges_pick_text({ account: personMarker(0) })}
    people={[accountPerson(account)]}
    remote={true}
    offers={(query, found) => channelOffers(account, query, found.channels)}
    key={(channel) => channel.login}
    name={(channel) => channel.display_name}
    taken={() => false}
    details={() => []}
    {lead}
    onpick={(channel) => (chosen = channel)}
  />
</section>

<Dialog
  open={chosen !== null}
  title={t.channel_badges_title()}
  wide={true}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={() => (chosen = null)}
>
  {#if chosen}<ChannelBadges {account} channel={chosen} />{/if}
</Dialog>
