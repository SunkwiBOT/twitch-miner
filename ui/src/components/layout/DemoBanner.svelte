<script lang="ts">
  import { renderSVG } from "uqr";

  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import {
    DROPS_WEB_HOST,
    DROPS_WEB_URL,
    LATEST_RELEASE_URL,
    PARTNERS,
    REPO_URL,
  } from "../../lib/partners.constants";
  import {
    simulateDropFinish,
    simulateStreamStart,
    simulateTwitchOutage,
  } from "../../lib/demo/demo-backend";
  import { DEMO_SPEED_MULTIPLIER } from "../../lib/demo/demo.constants";
  import { wideLayout } from "../../lib/state/viewport.svelte";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { TooltipProvider } from "$lib/components/ui/tooltip";
  import Icon from "../ui/Icon.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import Tip from "../ui/Tip.svelte";
  import {
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
    ICON_BUTTON_SIZES,
  } from "../ui/button.constants";
  import { MENU_EDGE_GAP } from "../ui/menu.constants";
  import DemoTour from "./DemoTour.svelte";

  let tourOpen = $state(false);
  let simulateOpen = $state(false);
  let qrOpen = $state(false);

  const runScenario = (fn: () => void): void => {
    fn();
    simulateOpen = false;
  };

  const qrSvg = $derived(qrOpen ? renderSVG(location.href, { border: 1, ecc: "M" }) : "");
  const dropsAlertsMark = PARTNERS.find((partner) => partner.id === "drops")?.mark;
</script>

<!-- A separate component tree (`main.ts` mounts it beside `App`, not inside it): its own
`TooltipProvider`, independent of `App`'s, lets `Tip` work for the banner's own popovers. -->
<TooltipProvider>
  <!-- Fixed height; `App.svelte` is not touched, `main.ts` reserves the space (`.demo-mode #app`).
  Three columns (`auto 1fr auto`): the site's own button on the left, the sentence centered in the
  middle, the demo's actions on the right. The sentence is the only item allowed to shrink
  (`min-w-0 truncate`): on a narrow viewport or a long translation it loses characters to an
  ellipsis first, so the buttons on either side (`shrink-0`) never move or overlap. Below `sm`
  every button drops its label (kept for screen readers through `aria-label`) and shows only its
  icon. -->
  <div
    class="fixed inset-x-0 top-0 z-50 grid h-9 grid-cols-[auto_1fr_auto] items-center gap-2 bg-primary px-3 text-xs font-medium text-primary-foreground sm:gap-3"
  >
    <a
      class="inline-flex shrink-0 items-center gap-1 underline underline-offset-2"
      href={DROPS_WEB_URL}
      aria-label={t.demo_banner_home({ site: DROPS_WEB_HOST })}
    >
      {#if dropsAlertsMark}
        <img class="size-3.5 shrink-0 rounded-full" src={dropsAlertsMark} alt="" />
      {/if}
      <span class="max-sm:hidden">{DROPS_WEB_HOST}</span>
    </a>

    <span class="min-w-0 truncate text-center">
      {t.demo_banner_text({ speed: DEMO_SPEED_MULTIPLIER })}
    </span>

    <div class="flex shrink-0 items-center gap-1 sm:gap-2">
      <Button
        variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
        size={BUTTON_SIZES[ButtonSize.SM]}
        type={ButtonType.BUTTON}
        class="h-6 border-primary-foreground/40 bg-transparent px-2 text-primary-foreground hover:bg-primary-foreground/10"
        aria-label={t.demo_tour_button()}
        onclick={() => (tourOpen = true)}
      >
        <Icon name={IconName.HELP} size={14} />
        <span class="max-sm:hidden">{t.demo_tour_button()}</span>
      </Button>

      <Popover bind:open={simulateOpen}>
        <Tip text={t.demo_simulate_button()}>
          {#snippet children(tip)}
            <PopoverTrigger {...tip}>
              {#snippet child({ props })}
                <Button
                  {...props}
                  variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
                  size={BUTTON_SIZES[ButtonSize.SM]}
                  class="h-6 border-primary-foreground/40 bg-transparent px-2 text-primary-foreground hover:bg-primary-foreground/10"
                  aria-label={t.demo_simulate_button()}
                  aria-expanded={simulateOpen}
                >
                  <Icon name={IconName.ZAP} size={14} />
                  <span class="max-sm:hidden">{t.demo_simulate_button()}</span>
                </Button>
              {/snippet}
            </PopoverTrigger>
          {/snippet}
        </Tip>
        <PopoverContent
          class="flex w-64 flex-col gap-1 p-2"
          align="center"
          collisionPadding={{
            top: MENU_EDGE_GAP,
            right: MENU_EDGE_GAP,
            left: MENU_EDGE_GAP,
            bottom: overlay.bottom + MENU_EDGE_GAP,
          }}
        >
          <TextButton
            label={t.demo_simulate_drop()}
            icon={IconName.GIFT}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            class="justify-start"
            onclick={() => runScenario(simulateDropFinish)}
          />
          <TextButton
            label={t.demo_simulate_stream()}
            icon={IconName.RADIO}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            class="justify-start"
            onclick={() => runScenario(simulateStreamStart)}
          />
          <TextButton
            label={t.demo_simulate_outage()}
            icon={IconName.OCTAGON_X}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            class="justify-start"
            onclick={() => runScenario(simulateTwitchOutage)}
          />
        </PopoverContent>
      </Popover>

      {#if wideLayout.current}
        <Popover bind:open={qrOpen}>
          <Tip text={t.demo_qr_button()}>
            {#snippet children(tip)}
              <PopoverTrigger {...tip}>
                {#snippet child({ props })}
                  <Button
                    {...props}
                    variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
                    size={ICON_BUTTON_SIZES[ButtonSize.SM]}
                    class="h-6 border-primary-foreground/40 bg-transparent px-2 text-primary-foreground hover:bg-primary-foreground/10"
                    aria-label={t.demo_qr_button()}
                    aria-expanded={qrOpen}
                  >
                    <Icon name={IconName.EXTERNAL} size={14} />
                  </Button>
                {/snippet}
              </PopoverTrigger>
            {/snippet}
          </Tip>
          <PopoverContent
            class="w-56 gap-2 p-3 text-center text-popover-foreground"
            align="center"
            collisionPadding={{
              top: MENU_EDGE_GAP,
              right: MENU_EDGE_GAP,
              left: MENU_EDGE_GAP,
              bottom: overlay.bottom + MENU_EDGE_GAP,
            }}
          >
            <p class="text-hint font-medium">{t.demo_qr_title()}</p>
            <!-- eslint-disable-next-line svelte/no-at-html-tags -->
            {@html qrSvg}
          </PopoverContent>
        </Popover>
      {/if}

      <a
        class="inline-flex items-center gap-1 underline underline-offset-2"
        href={REPO_URL}
        rel="noopener"
        target="_blank"
        aria-label="GitHub"
      >
        <Icon name={IconName.GITHUB} size={14} />
        <span class="max-sm:hidden">GitHub</span>
      </a>
      <a
        class="inline-flex items-center gap-1 underline underline-offset-2"
        href={LATEST_RELEASE_URL}
        rel="noopener"
        target="_blank"
        aria-label={t.demo_banner_download()}
      >
        <Icon name={IconName.IMPORT} size={14} />
        <span class="max-sm:hidden">{t.demo_banner_download()}</span>
      </a>
    </div>
  </div>
</TooltipProvider>

<DemoTour open={tourOpen} onclose={() => (tourOpen = false)} />
