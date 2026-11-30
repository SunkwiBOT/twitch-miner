<script lang="ts">
  import PanelColumns from "../../ui/PanelColumns.svelte";
  import { DropsGameList, DropsList } from "../../../lib/accounts/accounts.constants";
  import {
    editBadgesExcludedGames,
    editDropsGames,
    editDropsList,
    setIgnored,
    suggestedBadgeExclusion,
  } from "../../../lib/accounts/drops-edits.utils";
  import type { IgnoredType } from "../../../lib/accounts/drops.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import type { GameEntryType } from "../../../lib/bindings/GameEntryType";
  import {
    catalogueGameTags,
    categoryLine,
    gameEntryKey,
    lineCategories,
    textCategory,
  } from "../../../lib/catalogue/games.utils";
  import { BoxArtSize } from "../../../lib/format.constants";
  import { boxArt } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { categoryMarker, strong } from "../../../lib/text.utils";
  import TextButton from "../../ui/TextButton.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import FormField from "../../ui/FormField.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import List from "../../ui/List.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import Notice from "../../ui/Notice.svelte";
  import Panel from "../../ui/Panel.svelte";
  import TagInput from "../../ui/TagInput.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { NoticeTone, PanelWidth } from "../../ui/ui.constants";
  import { ThumbShape, ThumbSize } from "../../ui/picture.constants";

  type DropsExclusionsTabPropsType = {
    account: AccountSnapshotType;
    ignored: IgnoredType[];
    onopen: (campaign: CampaignType) => void;
  };

  let { account, ignored, onopen }: DropsExclusionsTabPropsType = $props();

  const drops = $derived(account.settings.drops);
  const games = $derived(catalogueGameTags());
  let suggestBadge = $state<GameEntryType | null>(null);

  const onExcludeGamesChange = (list: GameEntryType[]): void => {
    suggestBadge = suggestedBadgeExclusion(
      drops.exclude_games,
      list,
      account.settings.badges.exclude_games,
    );
    editDropsGames(account, DropsGameList.EXCLUDE_GAMES, list);
  };

  const addSuggestedBadgeExclusion = (): void => {
    if (!suggestBadge) {
      return;
    }

    editBadgesExcludedGames(account, [...account.settings.badges.exclude_games, suggestBadge]);
    suggestBadge = null;
  };
</script>

<PanelColumns width={PanelWidth.LG}>
  <Panel title={t.ignored_title()} description={t.ignored_hint()}>
    {#if ignored.length === 0}
      <EmptyState text={t.ignored_empty()} />
    {:else}
      <List>
        {#each ignored as item (item.id)}
          {@const campaign = item.campaign}
          <ListRow
            title={item.name}
            subtitle={campaign
              ? categoryLine(campaign.game, item.drop ? [campaign.name] : [])
              : undefined}
            categories={lineCategories(campaign?.game ?? null)}
            onopen={campaign ? () => onopen(campaign) : undefined}
            muted={true}
          >
            {#snippet lead()}
              <Thumb
                src={item.drop
                  ? campaign?.drops.find((d) => d.id === item.id)?.benefits.at(0)?.image_url
                  : boxArt(campaign?.game.box_art_url, BoxArtSize.ROW)}
                round={false}
                contain={item.drop}
                size={ThumbSize.MD}
                shape={item.drop ? ThumbShape.SQUARE : ThumbShape.BOX_ART}
                fallback={item.drop ? IconName.GIFT : IconName.CALENDAR}
              />
            {/snippet}
            {#snippet trailing()}
              <TextButton
                label={t.ignored_restore()}
                icon={IconName.EYE}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                type={ButtonType.BUTTON}
                disabled={false}
                onclick={() => setIgnored(account, item, false)}
              />
            {/snippet}
          </ListRow>
        {/each}
      </List>
    {/if}
  </Panel>
  <Panel title={t.drops_exclusions_title()}>
    <FormField id="drops-exclude-games" label={t.account_drops_exclude_games()}>
      <TagInput
        id="drops-exclude-games"
        items={drops.exclude_games}
        key={gameEntryKey}
        label={(game) => game.name}
        category={textCategory}
        make={(suggestion) => ({
          id: suggestion.id,
          name: suggestion.label,
          box_art_url: suggestion.image,
        })}
        suggestions={games}
        placeholder={t.account_drops_priority_placeholder()}
        addLabel={t.common_add()}
        removeLabel={t.common_remove()}
        confirmTitle={t.confirm_remove_excluded_game_title()}
        confirmText={() => t.confirm_remove_excluded_game_text({ category: categoryMarker(0) })}
        onchange={onExcludeGamesChange}
        remote={true}
      />
    </FormField>
    {#if suggestBadge}
      {@const category = suggestBadge}
      <Notice
        tone={NoticeTone.INFO}
        text={t.drops_exclude_also_badges_hint({ category: strong(category.name) })}
      >
        {#snippet actions()}
          <TextButton
            label={t.drops_exclude_also_badges_add()}
            icon={IconName.PLUS}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={addSuggestedBadgeExclusion}
          />
          <IconButton
            icon={IconName.X}
            label={t.drops_exclude_also_badges_dismiss()}
            busy={false}
            disabled={false}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            onclick={() => (suggestBadge = null)}
          />
        {/snippet}
      </Notice>
    {/if}
    <FormField
      id="drops-exclude-names"
      label={t.account_drops_exclude_names()}
      hint={t.account_drops_exclude_names_hint()}
    >
      <TagInput
        id="drops-exclude-names"
        items={drops.exclude_names}
        key={(word) => word}
        label={(word) => word}
        category={null}
        make={(suggestion) => suggestion.label}
        suggestions={[]}
        placeholder={t.drops_exclude_names_placeholder()}
        addLabel={t.common_add()}
        removeLabel={t.common_remove()}
        confirmTitle={t.confirm_remove_excluded_word_title()}
        confirmText={(word) => t.confirm_remove_excluded_word_text({ word: strong(word) })}
        onchange={(list) => editDropsList(account, DropsList.EXCLUDE_NAMES, list)}
        remote={false}
      />
    </FormField>
  </Panel>
</PanelColumns>
