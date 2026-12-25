<script lang="ts">
  import { accountEarning } from "../../../lib/accounts/account-state.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { DailyWatchGoalType } from "../../../lib/bindings/DailyWatchGoalType";
  import { EVOLUTION_OFF_VIEW } from "../../../lib/badge-views.constants";
  import { badgeProps } from "../../../lib/badge-views.utils";
  import { badgeList } from "../../../lib/badges/badges.svelte";
  import { badgeKey } from "../../../lib/badges/badges.utils";
  import {
    dailyRepeat,
    dailyWatchState,
    DailyWatchState,
  } from "../../../lib/badges/daily-watch.utils";
  import { tilePicture } from "../../../lib/catalogue/campaign-picture.utils";
  import { campaignEnd, watchText } from "../../../lib/catalogue/campaign.utils";
  import { minutes } from "../../../lib/format.utils";
  import { IconName } from "../../../lib/icons.constants";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { picturedName, strong, type TextCategoryType } from "../../../lib/text.utils";
  import { relativeTime } from "../../../lib/time/time.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { openBadgeSheet } from "../../../platform/sheets";
  import Badge from "../../ui/Badge.svelte";
  import List from "../../ui/List.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import Panel from "../../ui/Panel.svelte";
  import ProgressLine from "../../ui/ProgressLine.svelte";
  import { dropLook, ProgressFill, ProgressLayout } from "../../ui/ui.constants";
  import Thumb from "../../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";

  type DailyWatchPanelPropsType = { account: AccountSnapshotType };

  let { account }: DailyWatchPanelPropsType = $props();

  const evolutions = $derived(account.settings.badges.evolutions);

  // ! Any stream watched counts towards the day.
  const watching = $derived(accountEarning(account, ticker.now) && account.slots.length > 0);

  // ! The badge's sheet, when the catalogue knows the badge; otherwise its name is no link.
  const sheet = (goal: DailyWatchGoalType): (() => void) | undefined => {
    const key = badgeKey(goal.badge.set_id, goal.badge.version);
    const badge = badgeList.badges.find((item) => badgeKey(item.set_id, item.version_id) === key);

    return badge && (() => openBadgeSheet(badge, account.id));
  };
</script>

{#if account.daily_watches.length > 0}
  <Panel
    title={t.daily_watch_title()}
    count={account.daily_watches.length}
    description={t.daily_watch_hint()}
  >
    <!-- ! A daily goal has no start date: its end alone. -->
    <div class="contents" data-dates-none>
      <List>
        {#each account.daily_watches as goal (badgeKey(goal.badge.set_id, goal.badge.version))}
          {@const state = dailyWatchState(goal, evolutions)}
          {@const from = goal.evolution?.from}
          {@const named: TextCategoryType[] = []}
          <ListRow
            title={goal.badge.title}
            details={goal.ends_at ? [campaignEnd(goal.ends_at, ticker.now)] : []}
            muted={state !== DailyWatchState.WATCHING && state !== DailyWatchState.WAITING}
            onopen={sheet(goal)}
          >
            {#snippet lead()}
              <Thumb
                src={goal.badge.image_url}
                kind={PictureKind.TILE}
                size={ThumbSize.MD}
                fallback={{ name: goal.badge.title }}
              />
            {/snippet}
            {#snippet badges()}
              <Badge
                text={t.daily_watch_days({ done: strong(goal.days_done), days: strong(goal.days) })}
                meaning={BadgeMeaning.COUNT}
                icon={IconName.CALENDAR}
              />
              {#if state === DailyWatchState.UNKNOWN}
                <Badge
                  text={t.badge_evolution_unknown()}
                  meaning={BadgeMeaning.ATTENTION}
                  icon={IconName.LOCK}
                  hint={t.daily_watch_hint_unknown()}
                />
              {:else if state === DailyWatchState.LOCKED && from}
                {@const badge = picturedName(from.title, tilePicture(from.image_url), named)}
                <Badge
                  text={t.badge_evolution_locked({ badge })}
                  meaning={BadgeMeaning.ATTENTION}
                  icon={IconName.LOCK}
                  hint={t.daily_watch_hint_locked({ badge })}
                  categories={named}
                />
              {:else if state === DailyWatchState.OFF}
                <Badge {...badgeProps(EVOLUTION_OFF_VIEW)} />
              {:else if state === DailyWatchState.WAITING && goal.next_day_at}
                <Badge
                  text={t.daily_watch_next_day({
                    dayTime: strong(relativeTime(goal.next_day_at, ticker.now)),
                  })}
                  meaning={BadgeMeaning.PENDING}
                  icon={IconName.CLOCK}
                />
              {:else}
                <Badge
                  text={watchText(minutes(goal.required_minutes), dailyRepeat(goal))}
                  meaning={BadgeMeaning.LABEL}
                />
              {/if}
            {/snippet}
            {#snippet below()}
              {#if state === DailyWatchState.WATCHING && goal.current_minutes > 0}
                <span class="mt-1 block">
                  <ProgressLine
                    current={goal.current_minutes}
                    required={goal.required_minutes}
                    layout={ProgressLayout.BESIDE}
                    look={dropLook(watching)}
                    fill={ProgressFill.BADGES}
                  />
                </span>
              {/if}
            {/snippet}
          </ListRow>
        {/each}
      </List>
    </div>
  </Panel>
{/if}
