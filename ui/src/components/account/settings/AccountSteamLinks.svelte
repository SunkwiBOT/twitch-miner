<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { SteamLinkViewType } from "../../../lib/bindings/SteamLinkViewType";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { isSignedIn } from "../../../lib/site-account/site-account.utils";
  import { siteHost } from "../../../lib/site-account/site.utils";
  import { app } from "../../../lib/state/app.svelte";
  import { ToastKind } from "../../../lib/state/state.constants";
  import { toast } from "../../../lib/state/toasts";
  import { SteamKeyPlace, steamProblemText } from "../../../lib/steam.constants";
  import { readSteamLinks, refreshSteamLink } from "../../../lib/steam-actions";
  import { steamKeyLink, steamLinkName, steamLinksOf } from "../../../lib/steam.utils";
  import { strong } from "../../../lib/text.utils";
  import { formatDate } from "../../../lib/time/time.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import ExternalButton from "../../ui/ExternalButton.svelte";
  import List from "../../ui/List.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import ErrorLogsLink from "../../ui/ErrorLogsLink.svelte";
  import Notice from "../../ui/Notice.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";
  import { NoticeTone } from "../../ui/ui.constants";
  import SteamLinksPicker from "../farm/SteamLinksPicker.svelte";

  type AccountSteamLinksPropsType = { account: AccountSnapshotType };

  let { account }: AccountSteamLinksPropsType = $props();

  // ! « Account & connection »'s Steam part: which Steam accounts this account takes the games
  // of, each one read again on demand, and one more linked on the site.
  const domain = $derived(strong(siteHost()));
  const steam = $derived(app.snapshot?.steam);
  const chosen = $derived(
    app.snapshot ? steamLinksOf(app.snapshot, account.settings.steam_links) : [],
  );
  const signedIn = $derived(
    app.snapshot ? isSignedIn(app.snapshot.site_account.connection) : false,
  );
  // ! The own key's card sits on the account's Steam tab.
  const keyTab = $derived(steamKeyLink(account.id, SteamKeyPlace.TAB));

  let refreshing = $state<string | null>(null);
  // ! Sent to the site to link one more: « Check again » reads its list.
  let waiting = $state(false);
  let checking = $state(false);

  const status = (link: SteamLinkViewType): string[] =>
    link.read_at
      ? [
          t.steam_owned({ owned: strong(number(link.owned)) }),
          t.steam_matched({ matched: strong(number(link.twitch_games.length)) }),
          t.steam_read_at({ date: strong(formatDate(link.read_at, false)) }),
        ]
      : [];

  const refresh = async (link: SteamLinkViewType): Promise<void> => {
    refreshing = link.steam_id;
    await refreshSteamLink(link);
    refreshing = null;
  };

  const checkAgain = async (): Promise<void> => {
    if (!app.snapshot) {
      return;
    }

    checking = true;

    const joined = await readSteamLinks(app.snapshot);

    if (joined) {
      waiting = false;
    } else if (joined === false) {
      toast(ToastKind.INFO, t.steam_not_linked_yet(), {
        description: t.steam_not_linked_yet_hint({ domain }),
      });
    }

    checking = false;
  };
</script>

{#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}

{#if steam}
  <div class="flex flex-col gap-3 border-t pt-3" data-setting-row="steam_links" data-spotlight-item>
    <div class="flex flex-col gap-1">
      <span class="text-sm font-semibold">{t.steam_links_title()}</span>
      <span class="text-hint text-muted-foreground">
        <RichText
          text={t.steam_links_intro({
            domain,
            hours: strong(number(Math.round(steam.refresh_minutes / 60))),
          })}
        />
      </span>
    </div>
    {#if steam.links.length > 0}
      <SteamLinksPicker {account} />
    {/if}
    {#if chosen.length > 0}
      <List>
        {#each chosen as link (link.steam_id)}
          <ListRow
            title={steamLinkName(link)}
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
            {#snippet below()}
              {#if link.problem}
                {@const problem = steamProblemText(link.problem, link.source, keyTab)}
                <Notice
                  tone={NoticeTone.WARNING}
                  text={problem.text}
                  links={problem.links}
                  after={problem.logged ? logs : undefined}
                />
              {/if}
            {/snippet}
            {#snippet trailing()}
              <span data-steam-link={link.steam_id}>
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
              </span>
            {/snippet}
          </ListRow>
        {/each}
      </List>
    {/if}
    {#if signedIn}
      <div class="flex flex-wrap items-center gap-2" data-steam-connect>
        <ExternalButton
          url={steam.connect_url}
          label={steam.links.length > 0 ? t.steam_link_another() : t.steam_connect()}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          onfollow={() => (waiting = true)}
        />
        {#if waiting}
          <ActionButton
            label={t.steam_check_again()}
            busyLabel={t.steam_reading()}
            icon={IconName.REFRESH}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            busy={checking}
            disabled={false}
            onclick={checkAgain}
          />
        {/if}
      </div>
    {:else}
      <p class="text-hint text-muted-foreground">
        <RichText text={t.steam_sign_in_first({ domain })} />
      </p>
    {/if}
  </div>
{/if}
