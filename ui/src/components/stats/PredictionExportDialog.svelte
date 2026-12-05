<script lang="ts">
  import { exportPredictionsToFile } from "../../lib/api/client";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { ExportFormat } from "../../lib/bindings/ExportFormat";
  import { describeError } from "../../lib/errors/errors.utils";
  import { listAll, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { code, strong } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import MultiSelect from "../ui/MultiSelect.svelte";
  import Notice from "../ui/Notice.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import type { StatsPeriodDaysType } from "./stats.types";
  import { periodRange } from "./stats.utils";

  type PredictionExportDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    accountIds: string[] | undefined;
    period: StatsPeriodDaysType;
    onclose: () => void;
  };

  let { open, accounts, accountIds, period, onclose }: PredictionExportDialogPropsType = $props();

  const notRecording = $derived(
    accounts.filter((account) => !account.settings.points.prediction_history),
  );

  const channels = $derived(
    [
      ...new Set(
        accounts.flatMap((account) => account.streamers.map((streamer) => streamer.login)),
      ),
    ].sort(),
  );

  let hidden = $state<string[]>([]);
  let format = $state(ExportFormat.CSV);
  let exporting = $state(false);

  const ticked = $derived(channels.filter((login) => !hidden.includes(login)));

  const exportPredictions = async (): Promise<void> => {
    exporting = true;

    try {
      const { since, until } = periodRange(period, Date.now());
      const filename = `predictions-${new Date().toISOString().slice(0, 10)}.${format.toLowerCase()}`;
      const result = await exportPredictionsToFile(
        {
          account_ids: accountIds,
          channels: ticked.length === channels.length ? undefined : ticked,
          since,
          until,
          format,
        },
        filename,
      );

      if (!result) {
        return;
      }

      if (result.predictions === 0) {
        toast(ToastKind.INFO, t.predictions_export_empty());
      } else if (result.truncated) {
        toast(
          ToastKind.INFO,
          t.predictions_export_truncated({ predictionCount: strong(number(result.predictions)) }),
        );
      }

      if (result.path) {
        toast(ToastKind.SUCCESS, t.export_csv_saved(), { description: code(result.path) });
      }

      onclose();
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    } finally {
      exporting = false;
    }
  };
</script>

<Dialog
  {open}
  title={t.predictions_export_button()}
  wide={false}
  closable={!exporting}
  closeOnOutside={true}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-3">
    <p class="text-hint text-muted-foreground">{t.predictions_export_text()}</p>
    {#if notRecording.length > 0 && notRecording.length === accounts.length}
      <Notice tone={NoticeTone.WARNING} text={t.predictions_export_off()} />
    {:else if notRecording.length > 0}
      <Notice
        tone={NoticeTone.WARNING}
        text={t.predictions_export_off_for({
          accounts: listAll(notRecording.map((account) => strong(account.display_name))),
        })}
      />
    {/if}
    <div class="flex flex-wrap items-center gap-2.5">
      <div class="w-56">
        <MultiSelect
          values={ticked}
          options={channels.map((login) => ({ value: login, label: login }))}
          label={t.predictions_export_channels()}
          allLabel={t.predictions_export_channels_all()}
          noneLabel={t.predictions_export_channels_none()}
          countLabel={(count) =>
            t.predictions_export_channels_count({ channelCount: strong(count) })}
          align={MenuAlign.LEFT}
          onchange={(values) => (hidden = channels.filter((login) => !values.includes(login)))}
        />
      </div>
      <Segmented
        value={format}
        options={Object.values(ExportFormat).map((value) => ({ value, label: value }))}
        label={t.predictions_export_format()}
        onchange={(next) => (format = next)}
      />
    </div>
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={exporting}
      onclick={onclose}
    />
    <ActionButton
      icon={IconName.FILE}
      label={t.predictions_export_button()}
      busyLabel={t.export_csv_downloading()}
      busy={exporting}
      disabled={channels.length > 0 && ticked.length === 0}
      variant={ButtonVariant.DEFAULT}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={exportPredictions}
    />
  {/snippet}
</Dialog>
