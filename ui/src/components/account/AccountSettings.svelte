<script lang="ts">
  import { untrack } from "svelte";

  import { siteHost } from "../../lib/site-account/site.utils";
  import { AccountSource } from "../../lib/bindings/AccountSource";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { BonusChests } from "../../lib/bindings/BonusChests";
  import { accountRemoval } from "../../platform/accounts";
  import type { FollowsSettingsType } from "../../lib/bindings/FollowsSettingsType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { maskProxyCredentials } from "../../lib/accounts/accounts.utils";
  import { maskId } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { TWITCH_ANNUAL_RECAP_URL } from "../../lib/partners.constants";
  import { TWITCH_BONUS_CHEST_MINUTES } from "../../lib/points/points.constants";
  import { setSupportEnabled } from "../../lib/points/support.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { editsOf } from "../../lib/state/edits.svelte";
  import { navigate } from "../../lib/state/router";
  import { AccountSettingRow, AccountSettingsSection } from "../../lib/state/routes.constants";
  import { run } from "../../lib/state/session";
  import { AccountField, Page } from "../../lib/state/state.constants";
  import { linkMarker, strong } from "../../lib/text.utils";
  import AccountHeading from "../ui/AccountHeading.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import CopyButton from "../ui/CopyButton.svelte";
  import Meta from "../ui/Meta.svelte";
  import AccountSteamLinks from "./settings/AccountSteamLinks.svelte";
  import SiteConnectionNotice from "../site-account/SiteConnectionNotice.svelte";
  import Panel from "../ui/Panel.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { CopyLayout, MetaLayout } from "../ui/ui.constants";
  import { PROXY_EXAMPLE } from "./account.constants";
  import ExclusionModules from "./exclusions/ExclusionModules.svelte";
  import AccountSlotsSection from "./settings/AccountSlotsSection.svelte";
  import AccountProxySection from "./settings/AccountProxySection.svelte";
  import AccountSettingsSections from "./settings/AccountSettingsSections.svelte";
  import SupportRewards from "./points/SupportRewards.svelte";

  type AccountSettingsPropsType = { account: AccountSnapshotType; snapshot: SnapshotType };

  let { account, snapshot }: AccountSettingsPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    Page.ACCOUNT_SETTINGS,
  );
  const shown = $derived(edits.applied(account.settings));

  let confirming = $state(false);
  let removing = $state(false);
  let revokeToken = $state(true);

  type SwitchType = {
    key: string;
    title: string;
    description?: string;
    checked: boolean;
    field: AccountField;
    apply: (settings: AccountSettingsType, value: boolean) => void;
  };

  const dropsSwitches = $derived<SwitchType[]>([
    {
      key: "auto_claim",
      title: t.account_drops_auto_claim(),
      description: t.drops_auto_claim_hint(),
      checked: shown.drops.auto_claim,
      field: AccountField.AUTO_CLAIM,
      apply: (settings, value) => (settings.drops.auto_claim = value),
    },
    {
      key: "skip_unfinishable",
      title: t.account_drops_skip_unfinishable(),
      description: t.drops_skip_hint(),
      checked: shown.farm.skip_unfinishable,
      field: AccountField.SKIP_UNFINISHABLE,
      apply: (settings, value) => (settings.farm.skip_unfinishable = value),
    },
    {
      key: "streamers_first",
      title: t.drops_streamers_first(),
      description: t.drops_streamers_first_hint(),
      checked: shown.drops.streamers_first,
      field: AccountField.STREAMERS_FIRST,
      apply: (settings, value) => (settings.drops.streamers_first = value),
    },
    {
      key: "evolutions",
      title: t.badges_evolutions_title(),
      description: t.badges_evolutions_hint(),
      checked: shown.badges.evolutions,
      field: AccountField.BADGE_EVOLUTIONS,
      apply: (settings, value) => (settings.badges.evolutions = value),
    },
  ]);

  const pointsSwitches = $derived<SwitchType[]>([
    {
      key: AccountSettingRow.PREDICTION_HISTORY,
      title: t.account_points_prediction_history(),
      description: t.account_points_prediction_history_hint(),
      checked: shown.channel_points.prediction_history,
      field: AccountField.PREDICTION_HISTORY,
      apply: (settings, value) => (settings.channel_points.prediction_history = value),
    },
  ]);

  const FOLLOWS_FIELDS: Record<Exclude<keyof FollowsSettingsType, "enabled">, AccountField> = {
    claim_bonus: AccountField.FOLLOWS_CLAIM_BONUS,
    follow_raids: AccountField.FOLLOWS_RAIDS,
    claim_moments: AccountField.FOLLOWS_MOMENTS,
  };

  const followsSwitches = $derived<SwitchType[]>([
    {
      key: "claim_bonus",
      title: t.streamer_claim_bonus(),
      description: t.streamer_claim_bonus_hint({ minutes: strong(TWITCH_BONUS_CHEST_MINUTES) }),
      checked: shown.channel_points.follows.claim_bonus,
      field: FOLLOWS_FIELDS.claim_bonus,
      apply: (settings, value) => (settings.channel_points.follows.claim_bonus = value),
    },
    {
      key: "follow_raids",
      title: t.streamer_follow_raids(),
      description: t.streamer_follow_raids_hint(),
      checked: shown.channel_points.follows.follow_raids,
      field: FOLLOWS_FIELDS.follow_raids,
      apply: (settings, value) => (settings.channel_points.follows.follow_raids = value),
    },
    {
      key: "claim_moments",
      title: t.streamer_claim_moments(),
      description: t.streamer_claim_moments_hint(),
      checked: shown.channel_points.follows.claim_moments,
      field: FOLLOWS_FIELDS.claim_moments,
      apply: (settings, value) => (settings.channel_points.follows.claim_moments = value),
    },
  ]);

  const BONUS_CHESTS = $derived([
    {
      value: BonusChests.ALWAYS,
      label: t.farm_bonus_chests_always(),
      description: t.farm_bonus_chests_always_hint(),
    },
    {
      value: BonusChests.FOLLOWED,
      label: t.farm_bonus_chests_followed(),
      description: t.farm_bonus_chests_followed_hint(),
    },
    {
      value: BonusChests.NEVER,
      label: t.farm_bonus_chests_never(),
      description: t.farm_bonus_chests_never_hint(),
    },
  ]);

  const supportLogin = $derived(snapshot.support_channel ?? "");
  const supportReward = $derived(snapshot.support_reward);
  const supporting = $derived(
    shown.channel_points.streamers.some(
      (streamer) => streamer.login === supportLogin && streamer.enabled,
    ),
  );

  const remove = async (): Promise<void> => {
    removing = true;

    const removed = await run(accountRemoval.command(account, revokeToken));

    removing = false;

    if (removed) {
      confirming = false;
      navigate(Page.HOME);
    }
  };
</script>

{#snippet copy(field: string, value: string)}
  <CopyButton
    text={() => value}
    label={t.common_copy()}
    copiedLabel={t.common_copied()}
    name={t.common_copy_named({ copiedItem: field })}
    layout={CopyLayout.ICON}
    size={ButtonSize.SM}
  />
{/snippet}

{#snippet switches(items: SwitchType[], held: boolean)}
  <div>
    {#each items as item (item.key)}
      <div data-setting-row={item.key}>
        <Setting
          title={item.title}
          description={item.description}
          checked={item.checked}
          disabled={held}
          onchange={(value) => edits.set(item.field, (settings) => item.apply(settings, value))}
        />
      </div>
    {/each}
  </div>
{/snippet}

{#snippet accountSection()}
  <Panel title={t.settings_section_account_account()}>
    <AccountHeading
      {account}
      subtitle={account.status === AccountStatus.PAUSED
        ? t.account_state_paused_hint()
        : t.account_state_running_hint()}
    >
      {#snippet actions()}
        <PauseControl accounts={[account]} scope={PauseScope.ACCOUNT} align={MenuAlign.LEFT} />
        <TextButton
          label={t.accounts_login_again()}
          icon={IconName.REFRESH}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => (app.loginDialog = true)}
        />
      {/snippet}
    </AccountHeading>
    <dl
      class="m-0 grid grid-cols-[repeat(auto-fit,minmax(min(200px,100%),1fr))] gap-x-6 gap-y-3 border-t pt-4"
    >
      <Meta
        label={t.account_twitch_name()}
        value={account.display_name}
        layout={MetaLayout.STACKED}
        mono={false}
      >
        {#snippet after()}{@render copy(t.account_twitch_name(), account.display_name)}{/snippet}
      </Meta>
      <Meta
        label={t.account_twitch_login()}
        value={account.login}
        layout={MetaLayout.STACKED}
        mono={true}
      >
        {#snippet after()}{@render copy(t.account_twitch_login(), account.login)}{/snippet}
      </Meta>
      <Meta
        label={t.account_twitch_id()}
        value={maskId(account.id)}
        layout={MetaLayout.STACKED}
        mono={true}
      >
        {#snippet after()}{@render copy(t.account_twitch_id(), account.id)}{/snippet}
      </Meta>
    </dl>
    <p class="text-hint text-muted-foreground">
      {account.source === AccountSource.IMPORTED_TOKEN
        ? t.account_twitch_hint_imported_token()
        : t.account_twitch_hint()}
    </p>
    <div class="border-t pt-1" data-setting-row="sync_account">
      <Setting
        title={t.account_sync_account()}
        description={t.account_sync_account_hint({
          domain: strong(siteHost()),
          minutes: strong(snapshot.site_account.sync_minutes),
          recap: linkMarker(0),
        })}
        descriptionLinks={[{ label: t.account_sync_recap(), url: TWITCH_ANNUAL_RECAP_URL }]}
        checked={shown.sync_account}
        disabled={false}
        onchange={(value) =>
          edits.set(AccountField.SYNC_ACCOUNT, (settings) => (settings.sync_account = value))}
      />
    </div>
    <SiteConnectionNotice />
    <AccountSteamLinks {account} />
  </Panel>
{/snippet}

{#snippet proxySection()}
  <AccountProxySection
    {account}
    placeholder={maskProxyCredentials(snapshot.settings.default_proxy) || PROXY_EXAMPLE}
  />
{/snippet}

{#snippet slotsSection()}
  <AccountSlotsSection {account} />
{/snippet}

{#snippet dropsSection()}
  <Panel
    title={t.settings_section_account_drops()}
    description={t.settings_section_account_drops_hint()}
  >
    {@render switches(dropsSwitches, false)}
    <div class="flex flex-col gap-2 border-t pt-4" data-setting-row="bonus_chests">
      <span class="text-sm font-semibold">{t.farm_bonus_chests()}</span>
      <span class="text-hint text-muted-foreground">{t.farm_bonus_chests_hint()}</span>
      <span>
        <Select
          value={shown.drops.bonus_chests}
          label={t.farm_bonus_chests()}
          align={MenuAlign.LEFT}
          options={BONUS_CHESTS}
          onchange={(value) =>
            edits.set(
              AccountField.BONUS_CHESTS,
              (settings) => (settings.drops.bonus_chests = value),
            )}
        />
      </span>
    </div>
  </Panel>
{/snippet}

{#snippet pointsSection()}
  <Panel
    title={t.settings_section_account_points()}
    description={t.settings_section_account_points_hint()}
  >
    {@render switches(pointsSwitches, false)}
    {#if supportLogin && supportReward}
      <div class="flex flex-col gap-2 border-t pt-1" data-setting-row="support">
        <Setting
          title={t.support_enabled()}
          checked={supporting}
          disabled={false}
          onchange={(enabled) =>
            edits.set(AccountField.SUPPORT, (settings) =>
              setSupportEnabled(settings, supportLogin, enabled),
            )}
        />
        <SupportRewards />
      </div>
    {/if}
    <div class="flex flex-col gap-1 border-t pt-4">
      <span class="text-sm font-semibold">{t.channel_points_follows_title()}</span>
      <!-- ! The followed channels' options wait for them to be watched (the switch beside the channels). -->
      {@render switches(followsSwitches, !shown.channel_points.follows.enabled)}
    </div>
  </Panel>
{/snippet}

{#snippet exclusionsSection()}
  <ExclusionModules {account} focus={[]} />
{/snippet}

{#snippet removeSection()}
  <Panel title={t.account_remove()} description={t.settings_section_account_remove_hint()}>
    <div>
      <TextButton
        label={t.account_remove()}
        icon={IconName.TRASH}
        variant={ButtonVariant.DANGER}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => {
          revokeToken = true;
          confirming = true;
        }}
      />
    </div>
  </Panel>
{/snippet}

<AccountSettingsSections
  {account}
  sections={[
    {
      key: AccountSettingsSection.ACCOUNT,
      label: () => t.settings_section_account_account(),
      icon: IconName.USERS,
      body: accountSection,
    },
    {
      key: AccountSettingsSection.PROXY,
      label: () => t.settings_section_account_proxy(),
      icon: IconName.GLOBE,
      body: proxySection,
    },
    {
      key: AccountSettingsSection.SLOTS,
      label: () => t.account_slots_title(),
      icon: IconName.TV,
      body: slotsSection,
    },
    {
      key: AccountSettingsSection.DROPS,
      label: () => t.settings_section_account_drops(),
      icon: IconName.GIFT,
      body: dropsSection,
    },
    {
      key: AccountSettingsSection.POINTS,
      label: () => t.settings_section_account_points(),
      icon: IconName.CHANNEL_POINTS,
      body: pointsSection,
    },
    {
      key: AccountSettingsSection.EXCLUSIONS,
      label: () => t.settings_section_account_exclusions(),
      icon: IconName.EYE_OFF,
      body: exclusionsSection,
    },
    {
      key: AccountSettingsSection.REMOVE,
      label: () => t.account_remove(),
      icon: IconName.TRASH,
      body: removeSection,
      danger: true,
    },
  ]}
/>

{#snippet revokeLead()}
  {#if accountRemoval.revocable(account) && accountRemoval.revokeLabel}
    <Setting
      title={accountRemoval.revokeLabel(1)}
      checked={revokeToken}
      disabled={removing}
      onchange={(value) => (revokeToken = value)}
    />
  {/if}
{/snippet}

<ConfirmDialog
  open={confirming}
  title={t.accounts_remove_title()}
  text={accountRemoval.text([account])}
  people={[{ name: account.display_name, avatar: account.avatar_url, channel: null }]}
  confirmLabel={t.common_remove()}
  busyLabel={t.common_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={removing}
  extra={revokeLead}
  onconfirm={remove}
  oncancel={() => (confirming = false)}
/>
