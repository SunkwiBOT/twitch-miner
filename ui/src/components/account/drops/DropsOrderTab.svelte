<script lang="ts">
  import { cn } from "$lib/utils";
  import { DropsGameList } from "../../../lib/accounts/accounts.constants";
  import {
    linkNotice,
    queueReasonView,
    queueStateView,
  } from "../../../lib/accounts/campaign-states.utils";
  import { miningOrder, reorderBy } from "../../../lib/accounts/changes.utils";
  import {
    catalogueGame,
    gameEntryKey,
    runningGames,
    textCategory,
  } from "../../../lib/catalogue/games.utils";
  import {
    editDropsGames,
    movePriorityGame,
    reorderWithin,
    resetQueue,
    setIgnored,
    setSelected,
  } from "../../../lib/accounts/drops-edits.utils";
  import { ignoredCampaign, queueProgress } from "../../../lib/accounts/drops.utils";
  import { campaignOf } from "../../../lib/catalogue/catalogue.svelte";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { GameEntryType } from "../../../lib/bindings/GameEntryType";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import {
    campaignArtUrl,
    campaignEnd,
    campaignHeading,
    campaignSubtitle,
    categoryUrl,
  } from "../../../lib/catalogue/campaign.utils";
  import { BoxArtSize } from "../../../lib/format.constants";
  import { boxArt, formatPercent } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { categoryMarker, escapeEmphasis, strong } from "../../../lib/text.utils";
  import TextButton from "../../ui/TextButton.svelte";
  import LinkBadge from "../../catalogue/LinkBadge.svelte";
  import LinkNotice from "../../catalogue/LinkNotice.svelte";
  import { LinkFacet } from "../../../lib/accounts/campaign-groups.constants";
  import { linkFacet } from "../../../lib/accounts/campaign-groups.utils";
  import Badge from "../../ui/Badge.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import DetailLine from "../../ui/DetailLine.svelte";
  import GameName from "../../ui/GameName.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import LinkText from "../../ui/LinkText.svelte";
  import Panel from "../../ui/Panel.svelte";
  import ProgressLine from "../../ui/ProgressLine.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import TiledArt from "../../ui/TiledArt.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { LinkMark, LinkSize } from "../../ui/link.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { ThumbShape, ThumbSize } from "../../ui/picture.constants";
  import { RAISED_CLASSES, STRETCHED_BUTTON_CLASSES } from "../../ui/ui.constants";
  import GameDialog from "../GameDialog.svelte";

  type DropsOrderTabPropsType = {
    account: AccountSnapshotType;
    onopen: (campaign: CampaignType) => void;
  };

  let { account, onopen }: DropsOrderTabPropsType = $props();

  const drops = $derived(account.settings.drops);

  const queue = $derived(
    reorderBy(account.queue, (item) => item.campaign_id, miningOrder(account.settings, account)),
  );

  const running = $derived(runningGames(ticker.now));

  let adding = $state(false);
  let removing = $state<GameEntryType | null>(null);
</script>

<div class="grid items-start gap-5 xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
  <Panel title={t.drops_priority_games()} description={t.account_drops_priority_hint()}>
    {#snippet actions()}
      <TextButton
        label={t.drops_add_game()}
        icon={IconName.PLUS}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (adding = true)}
      />
    {/snippet}
    <SortableList
      items={drops.priority_games}
      key={gameEntryKey}
      empty={t.drops_priority_empty()}
      upLabel={t.common_up()}
      downLabel={t.common_down()}
      onreorder={(list, moved) => movePriorityGame(account, list, moved)}
    >
      {#snippet background(game)}
        {@const art = boxArt(
          catalogueGame(game.name)?.box_art_url ?? game.box_art_url,
          BoxArtSize.ROW,
        )}
        {#if art}<TiledArt url={art} shape={ThumbShape.BOX_ART} grey={false} />{/if}
      {/snippet}
      {#snippet row(game)}
        {@const known = catalogueGame(game.name)}
        <span class="flex min-w-0 flex-1">
          <GameName
            name={game.name}
            url={categoryUrl(game.name, known?.slug)}
            art={known?.box_art_url ?? game.box_art_url}
            size={ThumbSize.SM}
          />
        </span>
      {/snippet}
      {#snippet actions(game)}
        <IconButton
          icon={IconName.TRASH}
          label={t.confirm_remove()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.DANGER_GHOST}
          size={ButtonSize.SM}
          onclick={() => (removing = game)}
        />
      {/snippet}
    </SortableList>
  </Panel>
  <Panel title={t.queue_title()} description={t.queue_hint()}>
    {#snippet actions()}
      {#if drops.campaign_order.length > 0}
        <TextButton
          label={t.queue_reset()}
          icon={IconName.REFRESH}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => resetQueue(account)}
        />
      {/if}
    {/snippet}
    <SortableList
      items={queue}
      key={(item) => item.campaign_id}
      empty={t.queue_empty()}
      upLabel={t.common_up()}
      downLabel={t.common_down()}
      onreorder={(items, moved) =>
        reorderWithin(
          account,
          items.map((item) => item.campaign_id),
          moved.campaign_id,
        )}
    >
      {#snippet row(item)}
        {@const c = campaignOf(account, item.campaign_id)}
        {@const done = queueProgress(account, item.campaign_id)}
        <Thumb
          src={boxArt(c && campaignArtUrl(c), BoxArtSize.ROW)}
          round={false}
          contain={false}
          size={ThumbSize.XL}
          shape={ThumbShape.BOX_ART}
          fallback={IconName.GIFT}
        />
        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
          <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
            {#if c}
              <button
                class={cn(STRETCHED_BUTTON_CLASSES, "group/link block min-w-0 truncate")}
                type="button"
                onclick={() => onopen(c)}
              >
                <LinkText
                  text={campaignHeading(c)}
                  mark={LinkMark.NONE}
                  size={LinkSize.MD}
                  fit={true}
                />
              </button>
            {:else}
              <span class="truncate font-semibold">{item.campaign_id}</span>
            {/if}
            <span
              class={cn(RAISED_CLASSES, "inline-flex max-w-full flex-wrap items-center gap-1.5")}
            >
              <Badge
                {...queueStateView(account, item, ticker.now) ?? queueReasonView(item.reason)}
              />
              {#if c && linkFacet(c, item.linked) !== LinkFacet.LINKED}<LinkBadge
                  link={linkFacet(c, item.linked)}
                />{/if}
            </span>
          </span>
          <DetailLine
            parts={[
              escapeEmphasis(c ? campaignSubtitle(c) : ""),
              t.dashboard_remaining({ minutes: strong(item.remaining_minutes) }),
              campaignEnd(item.ends_at, ticker.now),
            ]}
            categories={[]}
          />
          <span class="mt-1 block">
            <ProgressLine
              current={done}
              required={100}
              label={formatPercent(done)}
              stacked={false}
            />
          </span>
          {#if c}
            {@const notice = linkNotice(account, c)}
            {#if notice}
              <span class={cn(RAISED_CLASSES, "mt-2 block")}>
                <LinkNotice {account} campaign={c} text={notice} />
              </span>
            {/if}
          {/if}
        </span>
      {/snippet}
      {#snippet actions(item)}
        {@const on = drops.selected_campaign_ids.includes(item.campaign_id)}
        <IconButton
          icon={on ? IconName.STAR_FILLED : IconName.STAR}
          label={on ? t.campaign_unselect() : t.campaign_select()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.GHOST}
          size={ButtonSize.SM}
          onclick={() =>
            setSelected(
              account,
              item.campaign_id,
              campaignOf(account, item.campaign_id)?.name ?? item.campaign_id,
              !on,
            )}
        />
        <IconButton
          icon={IconName.EYE_OFF}
          label={t.queue_ignore()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.GHOST}
          size={ButtonSize.SM}
          onclick={() => setIgnored(account, ignoredCampaign(account, item.campaign_id), true)}
        />
      {/snippet}
    </SortableList>
  </Panel>
</div>

<ConfirmDialog
  open={removing !== null}
  title={t.confirm_remove_game_title()}
  text={t.confirm_remove_game_text({ category: categoryMarker(0) })}
  categories={removing ? [textCategory(removing)] : []}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  busy={false}
  onconfirm={() => {
    const game = removing;
    removing = null;

    if (game) {
      editDropsGames(
        account,
        DropsGameList.PRIORITY_GAMES,
        drops.priority_games.filter((g) => gameEntryKey(g) !== gameEntryKey(game)),
      );
    }
  }}
  oncancel={() => (removing = null)}
/>

<GameDialog
  open={adding}
  catalogue={running}
  taken={drops.priority_games.map((game) => game.name)}
  onadd={(offer) => {
    adding = false;
    editDropsGames(account, DropsGameList.PRIORITY_GAMES, [
      ...drops.priority_games,
      { id: offer.id, name: offer.name, box_art_url: offer.art },
    ]);
  }}
  onclose={() => (adding = false)}
/>
