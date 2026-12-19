<script lang="ts">
  import { saveValue } from "../../../lib/accounts/farm-edits";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { listAll, number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { app } from "../../../lib/state/app.svelte";
  import { AccountSettingsSection } from "../../../lib/state/routes.constants";
  import { openSettingsSection } from "../../../lib/state/section-spy.svelte";
  import { Page } from "../../../lib/state/state.constants";
  import { steamLinkName, steamLinksOf } from "../../../lib/steam.utils";
  import { strong } from "../../../lib/text.utils";
  import MultiSelect from "../../ui/MultiSelect.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { MenuAlign } from "../../ui/menu.constants";

  type SteamLinksPickerPropsType = { account: AccountSnapshotType };

  let { account }: SteamLinksPickerPropsType = $props();

  // ! The Steam accounts linked on the site, each one's games joining the accounts that choose it;
  // with none linked yet, the way to « Account & connection », where one is linked.
  const links = $derived(app.snapshot?.steam.links ?? []);
  const chosen = $derived(
    app.snapshot
      ? steamLinksOf(app.snapshot, account.settings.steam_links).map((link) => link.steam_id)
      : [],
  );

  const choose = (values: string[]): Promise<void> => {
    const names = links.filter((link) => values.includes(link.steam_id)).map(steamLinkName);

    return saveValue(
      account,
      t.steam_links_title(),
      names.length > 0 ? listAll(names) : t.steam_links_none(),
      (settings) => (settings.steam_links = [...values]),
    );
  };
</script>

<div data-steam-links-picker>
  {#if links.length > 0}
    <MultiSelect
      values={chosen}
      options={links.map((link) => ({
        value: link.steam_id,
        label: steamLinkName(link),
        description: t.steam_links_option({
          owned: strong(number(link.owned)),
          matched: strong(number(link.twitch_games.length)),
        }),
        image: link.avatar_url,
        icon: link.avatar_url ? undefined : IconName.STEAM,
      }))}
      label={t.steam_links_title()}
      allLabel={t.steam_links_all()}
      noneLabel={t.steam_links_none()}
      countLabel={(count) => t.steam_links_count({ count: strong(number(count)) })}
      align={MenuAlign.LEFT}
      searchable={true}
      onchange={(values) => void choose(values)}
    />
  {:else}
    <TextButton
      label={t.steam_links_connect()}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() =>
        openSettingsSection(Page.ACCOUNT_SETTINGS, AccountSettingsSection.ACCOUNT, account.id)}
    />
  {/if}
</div>
