<script lang="ts">
  import { DEMO_MODE } from "../../lib/demo/demo.constants";
  import type { LoginFlowViewType } from "../../lib/bindings/LoginFlowViewType";
  import { countdown } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { TWITCH_CONNECTIONS_URL } from "../../platform/platform.constants";
  import { refresh } from "../../lib/state/session";
  import { linkMarker } from "../../lib/text.utils";
  import { secondClock } from "../../lib/time/clock.svelte";
  import { Progress } from "$lib/components/ui/progress";
  import { cn } from "$lib/utils";
  import CopyButton from "../ui/CopyButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import RichText from "../ui/RichText.svelte";
  import StatusDot from "../ui/StatusDot.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ButtonSize } from "../ui/button.constants";
  import { CopyLayout } from "../ui/ui.constants";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { LOW_TIME_MS } from "./accounts.constants";

  type LoginCodePropsType = { flow: LoginFlowViewType };

  let { flow }: LoginCodePropsType = $props();

  const clock = secondClock();

  const total = $derived(new Date(flow.expires_at).getTime() - new Date(flow.issued_at).getTime());
  const left = $derived(Math.max(0, new Date(flow.expires_at).getTime() - clock.now));
  const share = $derived(Math.max(0, Math.min(100, (left / total) * 100)));
  const shortLink = $derived(flow.verification_uri.replace(/^https:\/\/(www\.)?/, ""));

  $effect(() => {
    if (left === 0) {
      void refresh();
    }
  });
</script>

<div class="flex flex-col gap-4">
  <div class="flex items-start gap-3">
    <span
      class="grid size-6 shrink-0 place-items-center rounded-full border border-primary/50 bg-primary/15 text-xs font-bold text-link"
    >
      1
    </span>
    <div class="flex min-w-0 flex-1 flex-col gap-1">
      <span class="font-semibold">{t.login_step_open()}</span>
      <span class="text-hint text-muted-foreground">{t.login_step_open_hint()}</span>
      <span class="mt-1.5 flex min-w-0 items-center gap-1.5">
        {#if DEMO_MODE}
          <span class="truncate text-sm font-medium text-muted-foreground">{shortLink}</span>
        {:else}
          <TextLink
            text={shortLink}
            target={{ url: flow.verification_uri, mark: LinkMark.END }}
            size={LinkSize.MD}
          />
        {/if}
        <CopyButton
          text={() => flow.verification_uri}
          label={t.common_copy()}
          copiedLabel={t.common_copied()}
          name={t.common_copy_named({ copiedItem: t.login_link() })}
          layout={CopyLayout.ICON}
          size={ButtonSize.SM}
        />
      </span>
    </div>
  </div>
  <div class="flex items-start gap-3">
    <span
      class="grid size-6 shrink-0 place-items-center rounded-full border border-primary/50 bg-primary/15 text-xs font-bold text-link"
    >
      2
    </span>
    <div class="flex min-w-0 flex-1 flex-col gap-1">
      <span class="font-semibold">{t.login_step_check()}</span>
      <div
        class="mt-1.5 flex items-center justify-between gap-3 rounded-lg border border-input bg-background px-4 py-3.5"
      >
        <span class="font-mono text-3xl leading-none font-bold tracking-[0.22em]">
          {flow.user_code}
        </span>
        <CopyButton
          text={() => flow.user_code}
          label={t.common_copy()}
          copiedLabel={t.common_copied()}
          name={t.common_copy_named({ copiedItem: t.login_code() })}
          layout={CopyLayout.ICON}
          size={ButtonSize.MD}
        />
      </div>
    </div>
  </div>
  <div class="flex flex-col gap-1.5">
    <div class="flex items-center justify-between text-hint text-muted-foreground">
      <span class="flex items-center gap-2">
        <StatusDot meaning={BadgeMeaning.PENDING} />{t.login_waiting()}
      </span>
      <span class="font-mono font-semibold text-foreground tabular-nums">{countdown(left)}</span>
    </div>
    <Progress
      value={share}
      aria-label={t.login_waiting()}
      class={cn("h-2", left < LOW_TIME_MS && "[&>[data-slot=progress-indicator]]:bg-destructive")}
    />
  </div>
  <p class="text-hint text-muted-foreground">
    {#if DEMO_MODE}
      {t.login_demo_note()}
    {:else}
      <RichText
        text={t.login_note({ settings: linkMarker(0) })}
        links={[{ label: t.login_note_settings(), url: TWITCH_CONNECTIONS_URL }]}
      />
    {/if}
  </p>
</div>
