<script lang="ts">
  import { untrack } from "svelte";

  import { Input } from "$lib/components/ui/input";
  import { fetchSteamLibrary } from "../../../platform/client";
  import { AccountConnectionKind } from "../../../lib/bindings/AccountConnectionKind";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { CategoryEntryType } from "../../../lib/bindings/CategoryEntryType";
  import { CommandName } from "../../../lib/bindings/CommandName";
  import { FarmRowKind } from "../../../lib/bindings/FarmRowKind";
  import type { SteamLinkViewType } from "../../../lib/bindings/SteamLinkViewType";
  import type { SteamOwnedGameType } from "../../../lib/bindings/SteamOwnedGameType";
  import { SteamSource } from "../../../lib/bindings/SteamSource";
  import { sameCategory, textCategory } from "../../../lib/catalogue/categories.utils";
  import type { ErrorApiMessage } from "../../../lib/bindings/ErrorApiMessage";
  import { describeCode, isLogged, toApiError } from "../../../lib/errors/errors.utils";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { siteHost } from "../../../lib/site-account/site.utils";
  import { isSignedIn } from "../../../lib/site-account/site-account.utils";
  import { requestSection, sectionRequest } from "../../../lib/state/address.svelte";
  import { app } from "../../../lib/state/app.svelte";
  import { showSpotlight } from "../../../lib/spotlight.svelte";
  import { openSearch, showSearch } from "../../../lib/state/router";
  import { run } from "../../../lib/state/session";
  import { ToastKind } from "../../../lib/state/state.constants";
  import { toast } from "../../../lib/state/toasts";
  import {
    STEAM_API_KEY_PATTERN,
    STEAM_GAMES_PAGE,
    STEAM_ID_PATTERN,
    STEAM_KEY_SECTION,
    STEAM_KEY_URL,
    SteamKeyPlace,
    steamProblemText,
  } from "../../../lib/steam.constants";
  import { readSteamLinks, refreshSteamLink, unlinkSteamLink } from "../../../lib/steam-actions";
  import {
    noSteamAccount,
    steamKeyLink,
    steamLinkName,
    steamLinksOf,
  } from "../../../lib/steam.utils";
  import { openFarmRow } from "../../../lib/accounts/farm-switches";
  import { excludedCategories } from "../../../lib/accounts/exclusions.utils";
  import { CAMPAIGN_PAGE_SIDES } from "../../../platform/exclusions";
  import { categoryMarker, linkMarker, strong } from "../../../lib/text.utils";
  import { formatDate } from "../../../lib/time/time.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import ActionButton from "../../ui/ActionButton.svelte";
  import Badge from "../../ui/Badge.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import ErrorLogsLink from "../../ui/ErrorLogsLink.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import ExternalButton from "../../ui/ExternalButton.svelte";
  import FormField from "../../ui/FormField.svelte";
  import List from "../../ui/List.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import LoadMoreSentinel from "../../ui/LoadMoreSentinel.svelte";
  import Notice from "../../ui/Notice.svelte";
  import Panel from "../../ui/Panel.svelte";
  import PanelColumns from "../../ui/PanelColumns.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SearchField from "../../ui/SearchField.svelte";
  import Filter from "../../ui/Filter.svelte";
  import SearchNoResult from "../../ui/SearchNoResult.svelte";
  import SecretInput from "../../ui/SecretInput.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";
  import { NoticeTone, PanelWidth } from "../../ui/ui.constants";

  type DropsSteamTabPropsType = { account: AccountSnapshotType };

  let { account }: DropsSteamTabPropsType = $props();

  const domain = $derived(strong(siteHost()));

  const snapshot = $derived(app.snapshot);
  const steam = $derived(snapshot?.steam);
  const settings = $derived(snapshot?.settings.steam);
  const signedIn = $derived(snapshot ? isSignedIn(snapshot.site_account.connection) : false);
  const excluded = $derived(excludedCategories(account.settings.exclusions, CAMPAIGN_PAGE_SIDES));
  const chosen = $derived(snapshot ? steamLinksOf(snapshot, account.settings.steam_links) : []);
  const keyBelow = $derived(steamKeyLink(account.id, SteamKeyPlace.BELOW));

  // ! A warning's « below » link, here or from another page: the key card comes into view and
  // its key takes the focus.
  let keyCard = $state<HTMLFormElement | null>(null);

  $effect(() => {
    if (sectionRequest.section !== STEAM_KEY_SECTION || !keyCard) {
      return;
    }

    const form = keyCard;
    const smooth = sectionRequest.smooth;
    const spotlight = sectionRequest.spotlight;
    const focusKey = (): void => {
      form.querySelector<HTMLInputElement>("#steam-key")?.focus({ preventScroll: true });
    };

    requestSection("", false);

    // ! Arriving from another page: the spotlight, not just a scroll; the
    // same-page « ci-dessous » link keeps its plain scroll.
    if (spotlight) {
      void showSpotlight([() => form]).then(focusKey);

      return;
    }

    requestAnimationFrame(() => {
      (form.closest<HTMLElement>("[data-slot='card']") ?? form).scrollIntoView({
        block: "start",
        behavior: smooth ? "smooth" : "instant",
      });
      focusKey();
    });
  });

  const status = (link: SteamLinkViewType): string[] =>
    link.read_at
      ? [
          t.steam_owned({ owned: strong(number(link.owned)) }),
          t.steam_matched({ matched: strong(number(link.twitch_games.length)) }),
          t.steam_read_at({ date: strong(formatDate(link.read_at, false)) }),
        ]
      : [];

  // ! Every owned game of this account's Steam accounts, each app once, asked again after each
  // read: the snapshot only holds the Twitch ones. Read as text, so a snapshot pushed with the
  // same reads asks nothing.
  let games = $state<SteamOwnedGameType[]>([]);
  let gamesError = $state<ErrorApiMessage | null>(null);
  const reads = $derived(chosen.map((link) => `${link.steam_id}@${link.read_at ?? ""}`).join(","));

  $effect(() => {
    const read = reads;

    untrack(() => {
      if (read === "") {
        games = [];

        return;
      }

      fetchSteamLibrary()
        .then((library) => {
          const ids = new Set(chosen.map((link) => link.steam_id));
          const owned = new Map<number, SteamOwnedGameType>();

          for (const link of library.links.filter((one) => ids.has(one.steam_id))) {
            for (const game of link.games) {
              if (!owned.has(game.app_id)) {
                owned.set(game.app_id, game);
              }
            }
          }

          games = [...owned.values()];
          gamesError = null;
        })
        .catch((e: unknown) => {
          gamesError = toApiError(e).code;
        });
    });
  });

  const twitchEntry = (game: SteamOwnedGameType): CategoryEntryType | null =>
    game.twitch_game_id && game.twitch_game_name
      ? { id: game.twitch_game_id, name: game.twitch_game_name }
      : null;

  // ! Those on Twitch first, then by name.
  const sortedGames = $derived(
    [...games].sort(
      (a, b) =>
        Number(twitchEntry(b) !== null) - Number(twitchEntry(a) !== null) ||
        a.name.localeCompare(b.name),
    ),
  );

  const query = $derived(openSearch());
  let shown = $state(STEAM_GAMES_PAGE);

  const matching = $derived.by((): SteamOwnedGameType[] => {
    const wanted = query.trim().toLowerCase();

    return wanted === ""
      ? sortedGames
      : sortedGames.filter(
          (game) =>
            game.name.toLowerCase().includes(wanted) ||
            (game.twitch_game_name?.toLowerCase().includes(wanted) ?? false),
        );
  });

  let refreshing = $state<string | null>(null);
  let unlinkAsked = $state<SteamLinkViewType | null>(null);
  let unlinking = $state(false);
  // ! Sent to the site to link one more: « Check again » reads its list.
  let waiting = $state(false);
  let checking = $state(false);

  const checkAgain = async (): Promise<void> => {
    if (!snapshot) {
      return;
    }

    checking = true;

    const joined = await readSteamLinks(snapshot);

    if (joined) {
      waiting = false;
    } else if (joined === false) {
      toast(ToastKind.INFO, t.steam_not_linked_yet(), {
        description: t.steam_not_linked_yet_hint({ domain }),
      });
    }

    checking = false;
  };

  // ! The command answers once the read is over: a problem shows on its row.
  const refresh = async (link: SteamLinkViewType): Promise<void> => {
    refreshing = link.steam_id;
    await refreshSteamLink(link);
    refreshing = null;
  };

  const unlink = async (): Promise<void> => {
    if (!unlinkAsked) {
      return;
    }

    unlinking = true;

    if (await unlinkSteamLink(unlinkAsked)) {
      unlinkAsked = null;
    }

    unlinking = false;
  };

  // ! Edited here, saved on its own: the snapshot's copy follows once saved.
  let apiKey = $state(untrack(() => settings?.api_key ?? ""));
  let steamId = $state(untrack(() => settings?.steam_id ?? ""));
  let savingKey = $state(false);

  const keyWrong = $derived(apiKey.trim() !== "" && !STEAM_API_KEY_PATTERN.test(apiKey.trim()));
  const idWrong = $derived(steamId.trim() !== "" && !STEAM_ID_PATTERN.test(steamId.trim()));
  const keyChanged = $derived(
    apiKey.trim() !== (settings?.api_key ?? "") || steamId.trim() !== (settings?.steam_id ?? ""),
  );

  const saveKey = async (): Promise<void> => {
    savingKey = true;
    await run(
      { command: CommandName.SET_STEAM_KEY, api_key: apiKey.trim(), steam_id: steamId.trim() },
      t.steam_key_saved(),
    );
    savingKey = false;
  };
</script>

{#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}

{#if snapshot && steam && settings}
  <PanelColumns width={PanelWidth.LG}>
    <Panel
      title={t.steam_links_title()}
      description={t.steam_links_intro({
        domain,
        hours: strong(number(Math.round(steam.refresh_minutes / 60))),
      })}
      count={steam.links.length || undefined}
    >
      <div class="flex flex-col gap-3" data-steam>
        {#if steam.problem}
          {@const problem = steamProblemText(steam.problem, undefined, keyBelow)}
          <Notice
            tone={NoticeTone.WARNING}
            text={problem.text}
            links={problem.links}
            after={problem.logged ? logs : undefined}
          />
        {/if}
        {#if steam.links.length > 0}
          <List>
            {#each steam.links as link (link.steam_id)}
              {@const used = chosen.some((one) => one.steam_id === link.steam_id)}
              <ListRow
                title={steamLinkName(link)}
                subtitle={link.source === SteamSource.KEY ? t.steam_source_key() : undefined}
                details={status(link)}
                muted={false}
                stackTrailing={true}
              >
                {#snippet lead()}
                  <Thumb
                    src={link.avatar_url}
                    kind={PictureKind.PERSON}
                    size={ThumbSize.MD}
                    fallback={{ name: steamLinkName(link) }}
                  />
                {/snippet}
                {#snippet badges()}
                  <Badge
                    text={used ? t.steam_link_used_here() : t.steam_link_not_used_here()}
                    meaning={used ? BadgeMeaning.ACTIVE : BadgeMeaning.OFF}
                  />
                {/snippet}
                {#snippet below()}
                  {#if link.problem}
                    {@const problem = steamProblemText(link.problem, link.source, keyBelow)}
                    <Notice
                      tone={NoticeTone.WARNING}
                      text={problem.text}
                      links={problem.links}
                      after={problem.logged ? logs : undefined}
                    />
                  {/if}
                {/snippet}
                {#snippet trailing()}
                  <div class="flex flex-wrap items-center gap-2" data-steam-link={link.steam_id}>
                    <ActionButton
                      label={t.common_refresh()}
                      busyLabel={t.steam_reading()}
                      icon={IconName.REFRESH}
                      variant={ButtonVariant.OUTLINE}
                      size={ButtonSize.SM}
                      type={ButtonType.BUTTON}
                      busy={refreshing === link.steam_id}
                      disabled={refreshing !== null && refreshing !== link.steam_id}
                      onclick={() => refresh(link)}
                    />
                    {#if link.source === SteamSource.SITE}
                      <TextButton
                        label={t.steam_link_unlink()}
                        icon={IconName.LOGOUT}
                        variant={ButtonVariant.DANGER_GHOST}
                        size={ButtonSize.SM}
                        type={ButtonType.BUTTON}
                        disabled={false}
                        onclick={() => (unlinkAsked = link)}
                      />
                    {/if}
                  </div>
                {/snippet}
              </ListRow>
            {/each}
          </List>
        {/if}
        {#if signedIn}
          <div class="flex flex-wrap items-center gap-2" data-steam-connect>
            <ExternalButton
              url={steam.connect_url}
              label={steam.links.some((link) => link.source === SteamSource.SITE)
                ? t.steam_link_another()
                : t.steam_connect()}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.MD}
              onfollow={() => (waiting = true)}
            />
            {#if waiting}
              <ActionButton
                label={t.steam_check_again()}
                busyLabel={t.steam_reading()}
                icon={IconName.REFRESH}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.MD}
                type={ButtonType.BUTTON}
                busy={checking}
                disabled={false}
                onclick={checkAgain}
              />
            {/if}
          </div>
          <p class="text-hint text-muted-foreground">
            <RichText text={t.steam_connect_hint({ domain })} />
          </p>
        {:else}
          <div class="flex flex-wrap items-center gap-3">
            <p class="min-w-0 flex-1 text-hint text-muted-foreground">
              <RichText text={t.steam_sign_in_first({ domain })} />
            </p>
            <TextButton
              label={t.account_sign_in()}
              icon={IconName.LOG_IN}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.MD}
              type={ButtonType.BUTTON}
              disabled={snapshot.site_account.connection.type === AccountConnectionKind.UNAVAILABLE}
              onclick={() => (app.accountDialog = true)}
            />
          </div>
        {/if}
      </div>
    </Panel>
    <Panel title={t.steam_games_title()} count={games.length || undefined}>
      {#if gamesError}
        <Notice
          tone={NoticeTone.WARNING}
          text={describeCode(gamesError)}
          after={isLogged(gamesError) ? logs : undefined}
        />
      {/if}
      {#if chosen.length === 0}
        <EmptyState
          text={`${noSteamAccount(snapshot)} ${t.steam_games_row_off({ row: linkMarker(0) })}`}
          links={[
            {
              label: t.farm_row_steam_games(),
              open: () => openFarmRow(account.id, FarmRowKind.STEAM_GAMES),
              control: true,
            },
          ]}
          icon={IconName.STEAM}
        />
      {:else if games.length === 0}
        <EmptyState text={t.steam_games_empty()} icon={IconName.STEAM} />
      {:else}
        <Filter search={true}>
          <SearchField
            placeholder={t.common_search()}
            aria-label={t.common_search()}
            bind:value={openSearch, showSearch}
            busy={false}
            oninput={() => (shown = STEAM_GAMES_PAGE)}
          />
        </Filter>
        <SearchNoResult shown={query.trim() !== "" && matching.length === 0} {query} />
        <div data-steam-games>
          <List>
            {#each matching.slice(0, shown) as game (game.app_id)}
              {@const entry = twitchEntry(game)}
              {@const off = entry !== null && excluded.some((other) => sameCategory(other, entry))}
              <ListRow
                title={game.name}
                subtitle={entry
                  ? t.steam_game_twitch({ game: categoryMarker(0) })
                  : t.steam_game_not_on_twitch()}
                categories={entry ? [textCategory(entry)] : []}
                muted={entry === null || off}
              >
                {#snippet lead()}
                  <Thumb
                    src={game.icon_url}
                    kind={PictureKind.GAME_ICON}
                    size={ThumbSize.MD}
                    fallback={{ name: game.name }}
                  />
                {/snippet}
                {#snippet badges()}
                  {#if off}
                    <Badge text={t.steam_excluded_badge()} meaning={BadgeMeaning.OFF} />
                  {/if}
                {/snippet}
              </ListRow>
            {/each}
          </List>
        </div>
        <LoadMoreSentinel
          label={t.steam_games_more()}
          busy={false}
          more={matching.length > shown}
          onmore={() => (shown += STEAM_GAMES_PAGE)}
        />
      {/if}
    </Panel>
    <Panel title={t.steam_advanced_title()} description={t.steam_advanced_hint({ domain })}>
      <form
        bind:this={keyCard}
        class="flex flex-col gap-3"
        data-steam-key
        onsubmit={(event) => {
          event.preventDefault();

          if (!savingKey) {
            void saveKey();
          }
        }}
      >
        <FormField
          id="steam-key"
          label={t.steam_api_key()}
          error={keyWrong ? t.steam_error_key() : undefined}
        >
          <SecretInput id="steam-key" class="font-mono" autocomplete="off" bind:value={apiKey} />
        </FormField>
        <div>
          <ExternalButton
            url={STEAM_KEY_URL}
            label={t.steam_key_link()}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            icon={IconName.GLOBE}
          />
        </div>
        <FormField
          id="steam-id"
          label={t.steam_id()}
          hint={t.steam_id_hint()}
          error={idWrong ? t.steam_error_id() : undefined}
        >
          <Input
            id="steam-id"
            class="font-mono"
            inputmode="numeric"
            autocomplete="off"
            placeholder="76561198…"
            bind:value={steamId}
          />
        </FormField>
        <div>
          <ActionButton
            label={t.common_save()}
            busyLabel={t.common_saving()}
            icon={IconName.CHECK}
            variant={ButtonVariant.PRIMARY}
            size={ButtonSize.SM}
            type={ButtonType.SUBMIT}
            busy={savingKey}
            disabled={keyWrong || idWrong || !keyChanged}
          />
        </div>
      </form>
    </Panel>
  </PanelColumns>
  <ConfirmDialog
    open={unlinkAsked !== null}
    title={t.steam_link_unlink_title()}
    text={t.steam_link_unlink_text({
      domain,
      steam: strong(unlinkAsked ? steamLinkName(unlinkAsked) : ""),
    })}
    confirmLabel={t.steam_link_unlink()}
    busyLabel={t.steam_unlinking()}
    confirmIcon={IconName.LOGOUT}
    confirmVariant={ButtonVariant.DANGER}
    busy={unlinking}
    onconfirm={unlink}
    oncancel={() => (unlinkAsked = null)}
  />
{/if}
