<script lang="ts">
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { PREMIUM_BOTS } from "../../../lib/partners.constants";
  import { points } from "../../../lib/format.utils";
  import {
    DASHBOARD_PATH,
    SUPPORT_BOTS,
    SUPPORT_VOTE_URLS,
  } from "../../../lib/points/support.constants";
  import { app } from "../../../lib/state/app.svelte";
  import { strong } from "../../../lib/text.utils";
  import EmptyValue from "../../ui/EmptyValue.svelte";
  import ExternalButton from "../../ui/ExternalButton.svelte";
  import RichText from "../../ui/RichText.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";

  const reward = $derived(app.snapshot?.support_reward);

  const COLUMN_CLASSES: Record<number, string> = {
    1: "grid-cols-[max-content]",
    2: "grid-cols-[repeat(2,max-content)]",
    3: "grid-cols-[repeat(3,max-content)]",
  };

  let room = $state(0);
  let gap = $state(0);
  // ! The name's, the dashboard's and the vote's widest cell.
  let widths = $state<number[]>([]);
  let table = $state<HTMLElement | null>(null);
  // ! As many columns as fit: the name and both links on one line, else the name above its two
  // links, else everything one under the other.
  const columns = $derived.by(() => {
    const [name, dashboard, vote] = widths;

    if (widths.length === 0) {
      return 1;
    }

    if (name + dashboard + vote + 2 * gap <= room) {
      return 3;
    }

    return dashboard + vote + gap <= room ? 2 : 1;
  });

  // ! A name or a button keeps its own width in any layout, so each column's need is its widest
  // one, measured again on any resize; by layout width, never the box a popover's opening scale
  // draws.
  $effect(() => {
    if (!table) {
      return;
    }

    const element = table;
    const cells = ["[data-bot-name]", "[data-bot-dashboard] > *", "[data-bot-vote] > *"];
    const widest = (selector: string): number =>
      Math.max(
        ...[...element.querySelectorAll<HTMLElement>(selector)].map((cell) => cell.offsetWidth),
      );
    const observer = new ResizeObserver(() => {
      gap = parseFloat(getComputedStyle(element).columnGap);
      widths = cells.map((selector) => Math.ceil(widest(selector)));
    });

    for (const cell of element.querySelectorAll(cells.join(", "))) {
      observer.observe(cell);
    }

    return () => observer.disconnect();
  });
</script>

<div class="flex flex-col gap-3 text-hint">
  <!-- ! What DropsAlerts is and what its points unlock read as one paragraph. -->
  <p class="text-muted-foreground">
    <RichText text={t.support_hint()} />
    {#if reward}<RichText
        text={t.support_rewards({
          cost: points(reward.cost, app.snapshot?.support_channel),
          days: strong(reward.days),
          bots: strong(SUPPORT_BOTS),
          servers: strong(reward.servers),
        })}
      />{/if}
  </p>
  <!-- ! A table, one row per bot: its name, its dashboard and its top.gg vote (none for a bot top.gg
       does not list), each in a column of its own. A box too narrow for the three puts the name
       above its two buttons, which keep their columns. -->
  <div bind:clientWidth={room}>
    <div
      class={["grid items-center gap-x-3 gap-y-2", COLUMN_CLASSES[columns]]}
      role="table"
      aria-label={t.support_title()}
      data-support-bots
      bind:this={table}
    >
      {#each PREMIUM_BOTS as bot (bot.product)}
        <div class="contents" role="row">
          <span
            class={["font-semibold text-foreground", columns === 2 && "col-span-2"]}
            role="rowheader"
          >
            <span class="inline-flex" data-bot-name><RichText text={bot.product} /></span>
          </span>
          <span class="flex" role="cell" data-bot-dashboard>
            <ExternalButton
              url={`${bot.url}${DASHBOARD_PATH}`}
              label={t.support_link_dashboard()}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.SM}
              icon={IconName.GLOBE}
            />
          </span>
          {#if bot.id}
            <span class="flex" role="cell" data-bot-vote>
              <ExternalButton
                url={SUPPORT_VOTE_URLS[bot.id]}
                label={t.support_link_vote()}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
              />
            </span>
          {:else if columns > 1}
            <span class="flex justify-center" role="cell"><EmptyValue /></span>
          {/if}
        </div>
      {/each}
    </div>
  </div>
</div>
