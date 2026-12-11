<script lang="ts">
  import { untrack } from "svelte";

  import { editsOf } from "../../lib/state/edits.svelte";
  import { AccountField } from "../../lib/state/state.constants";
  import AccountSaveBar from "./AccountSaveBar.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import { CopySection, type StreamerOption } from "../../lib/accounts/accounts.constants";
  import { placeOf } from "../../lib/accounts/changes.utils";
  import { differingOptions } from "../../lib/accounts/options.utils";
  import { maxWatchedChannelsParams } from "../../lib/accounts/slots.utils";
  import {
    moveStreamer,
    removeStreamer,
    setStreamerDefaults,
    setStreamerEnabled,
    setStreamersOptions,
  } from "../../lib/accounts/points.utils";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import {
    accountChannel,
    ensureChannels,
    rememberChannels,
  } from "../../lib/channels/channels.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { subscriberPriorityHint } from "../../lib/points/points.utils";
  import { personMarker, type TextPersonType } from "../../lib/text.utils";
  import {
    accountChange,
    type ChangeToastType,
    changedWhenSaved,
    streamerChange,
    streamerMoved,
    streamersCounted,
  } from "../../lib/state/bulk.svelte";
  import { ChangeKind } from "../../lib/state/state.constants";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import { app } from "../../lib/state/app.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import Panel from "../ui/Panel.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import CopyFromDialog from "./CopyFromDialog.svelte";
  import DefaultsOfferDialog from "./points/DefaultsOfferDialog.svelte";
  import GroupEditDialog from "./points/GroupEditDialog.svelte";
  import ImportDialog from "./points/ImportDialog.svelte";
  import StreamerList from "./points/StreamerList.svelte";
  import StreamerDialog from "./StreamerDialog.svelte";

  type AccountPointsPropsType = { account: AccountSnapshotType };

  let { account }: AccountPointsPropsType = $props();

  const streamers = $derived(account.settings.points.streamers);
  const hasOthers = $derived((app.snapshot?.accounts.length ?? 0) > 1);

  const channelOf = (login: string): ChannelType | undefined => accountChannel(account, login);

  $effect(() => {
    ensureChannels(streamers.map((s) => s.login).filter((login) => !channelOf(login)));
  });

  const subjectOf = (login: string): TextPersonType => {
    const channel = channelOf(login);

    return { avatar: channel?.avatar_url, name: channel?.display_name ?? login, channel: login };
  };

  const saveChange = (
    said: ChangeToastType,
    apply: (settings: AccountSettingsType) => void,
  ): void => {
    void changedWhenSaved(updateAccountSettings(account.id, apply), account.id, said, apply);
  };

  let adding = $state(false);
  let editing = $state<string | null>(null);
  let importing = $state(false);
  let copying = $state(false);

  const members = $derived(
    streamers
      .map((s) => s.login)
      .sort()
      .join("\n"),
  );

  let picked = $state<{ members: string; logins: string[] }>({ members: "", logins: [] });
  const selected = $derived(picked.members === members ? picked.logins : []);

  const select = (logins: string[]): void => {
    picked = { members, logins };
  };

  let grouping = $state(false);

  let offer = $state<{ options: StreamerOption[]; values: StreamerSettingsType } | null>(null);
  let offering = $state(false);

  const saveGroup = (values: StreamerSettingsType, changes: StreamerOption[]): void => {
    const logins = new Set(selected);

    grouping = false;
    select([]);

    if (changes.length === 0) {
      return;
    }

    saveChange(streamersCounted(ChangeKind.STREAMERS_EDITED, logins.size), (settings) =>
      setStreamersOptions(settings, logins, values, changes),
    );

    const offered =
      logins.size > 1
        ? differingOptions(values, account.settings.points.streamer_defaults, changes)
        : [];

    if (offered.length > 0) {
      offer = { options: offered, values };
      offering = true;
    }
  };

  const takeDefaults = (): void => {
    offering = false;

    if (!offer) {
      return;
    }

    const { options, values } = offer;

    saveChange(accountChange(ChangeKind.STREAMER_DEFAULTS), (settings) =>
      setStreamerDefaults(settings, values, options),
    );
  };

  const setEnabled = (login: string, enabled: boolean): void => {
    saveChange(
      streamerChange(
        enabled ? ChangeKind.STREAMER_ENABLED : ChangeKind.STREAMER_DISABLED,
        subjectOf(login),
      ),
      (settings) => setStreamerEnabled(settings, login, enabled),
    );
  };

  let removing = $state<string | null>(null);
  const removingChannel = $derived(removing ? channelOf(removing) : undefined);

  const remove = (login: string): void => {
    saveChange(streamerChange(ChangeKind.STREAMER_REMOVED, subjectOf(login)), (settings) =>
      removeStreamer(settings, login),
    );
  };

  const reorder = (list: StreamerSettingsType[], moved: StreamerSettingsType): void => {
    const place = placeOf(
      list.map((item) => item.login),
      moved.login,
    );

    saveChange(streamerMoved(subjectOf(moved.login), place.index), (settings) =>
      moveStreamer(settings, moved.login, place),
    );
  };

  const edits = editsOf(untrack(() => account.id));

  const shown = $derived(edits.applied(account.settings).points);

  const setStreakPriority = (value: boolean): void => {
    edits.set(
      AccountField.STREAK_PRIORITY,
      (settings) => (settings.points.streak_priority = value),
    );
  };

  const setSubscriberPriority = (value: boolean): void => {
    edits.set(
      AccountField.SUBSCRIBER_PRIORITY,
      (settings) => (settings.points.subscriber_priority = value),
    );
  };

  const setSkipDropsStreams = (value: boolean): void => {
    edits.set(
      AccountField.SKIP_DROPS_STREAMS,
      (settings) => (settings.points.skip_drops_streams = value),
    );
  };

  const setPredictionHistory = (value: boolean): void => {
    edits.set(
      AccountField.PREDICTION_HISTORY,
      (settings) => (settings.points.prediction_history = value),
    );
  };
</script>

<PageBody>
  <Panel
    title={t.account_points_streamers()}
    count={streamers.length}
    description={t.account_points_streamers_hint(maxWatchedChannelsParams())}
  >
    {#snippet actions()}
      {#if hasOthers}
        <TextButton
          label={t.copy_points_from_account()}
          icon={IconName.COPY}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          class="@max-[39rem]/card-header:hidden"
          onclick={() => (copying = true)}
        />
        <IconButton
          icon={IconName.COPY}
          label={t.copy_points_from_account()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          class="@min-[39rem]/card-header:hidden"
          onclick={() => (copying = true)}
        />
      {/if}
      <TextButton
        label={t.points_import()}
        icon={IconName.IMPORT}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (importing = true)}
      />
      <TextButton
        label={t.points_add_title()}
        icon={IconName.PLUS}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (adding = true)}
      />
    {/snippet}
    <div>
      <Setting
        title={t.account_points_streak_priority()}
        description={t.points_streak_priority_hint()}
        checked={shown.streak_priority}
        disabled={false}
        onchange={setStreakPriority}
      />
      <Setting
        title={t.points_subscriber_priority()}
        description={subscriberPriorityHint()}
        checked={shown.subscriber_priority}
        disabled={false}
        onchange={setSubscriberPriority}
      />
      <Setting
        title={t.points_skip_drops_streams()}
        description={t.points_skip_drops_streams_hint()}
        checked={shown.skip_drops_streams}
        disabled={false}
        onchange={setSkipDropsStreams}
      />
      <Setting
        title={t.account_points_prediction_history()}
        description={t.account_points_prediction_history_hint()}
        checked={shown.prediction_history}
        disabled={false}
        onchange={setPredictionHistory}
      />
    </div>
    <StreamerList
      {account}
      {channelOf}
      {selected}
      onselect={select}
      oneditselected={() => (grouping = true)}
      onreorder={reorder}
      ontoggle={setEnabled}
      onedit={(login) => (editing = login)}
      onremove={(login) => (removing = login)}
    />
  </Panel>
  <AccountSaveBar {account} />
</PageBody>

<ConfirmDialog
  open={removing !== null}
  title={t.confirm_remove_streamer_title()}
  text={t.confirm_remove_streamer_text({ streamer: personMarker(0) })}
  people={[
    {
      name: removingChannel?.display_name ?? removing ?? "",
      avatar: removingChannel?.avatar_url,
      channel: removing,
    },
  ]}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  busy={false}
  onconfirm={() => {
    if (removing) {
      remove(removing);
    }

    removing = null;
  }}
  oncancel={() => (removing = null)}
/>

<StreamerDialog
  open={adding || editing !== null}
  {account}
  login={editing}
  known={editing ? channelOf(editing) : undefined}
  onfound={(channel) => rememberChannels([channel])}
  onclose={() => {
    adding = false;
    editing = null;
  }}
/>

<ImportDialog open={importing} {account} onclose={() => (importing = false)} />

<GroupEditDialog
  open={grouping}
  {account}
  logins={selected}
  {channelOf}
  onsave={saveGroup}
  onclose={() => (grouping = false)}
/>

<DefaultsOfferDialog
  open={offering}
  options={offer?.options ?? []}
  onyes={takeDefaults}
  onno={() => (offering = false)}
/>

<CopyFromDialog
  open={copying}
  {account}
  section={CopySection.POINTS}
  onclose={() => (copying = false)}
/>
