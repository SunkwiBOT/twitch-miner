import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { TimedDropType } from "../lib/bindings/TimedDropType";
import { evolutionBlocked, periodsText } from "../lib/catalogue/campaign.utils";

// ! A repeated drop is done once every period is.
export const dropDone = (drop: TimedDropType): boolean =>
  drop.repeat ? drop.periods_done >= drop.repeat.times : drop.claimed;

// ! A repeated drop goes on after a claim made here.
export const dropRepeats = (drop: TimedDropType): boolean => drop.repeat !== undefined;

export const dropPeriods = (drop: TimedDropType): string | null =>
  drop.repeat ? periodsText(drop.periods_done, drop.repeat) : null;

// ! A badge reward the account already owns leaves nothing to mine.
export const dropOwned = (drop: TimedDropType): boolean => drop.badge_owned;

// ! Twitch earns a drop on either its watch time or its subscription count (the core's
// `TimedDrop::subs_met`): only a drop without watch time waits for Twitch's own count.
export const dropNeedsSub = (drop: TimedDropType): boolean =>
  drop.required_minutes === 0 && drop.current_subs < drop.required_subs;

// ! The subscriptions, bought or gifted, a drop asks for in all.
export const dropSubsRequired = (drop: TimedDropType): number => drop.required_subs;

export const dropSubsCounted = (drop: TimedDropType): number => drop.current_subs;

// ! Twitch's `EVENT_TRIGGERED` drop: earned when something happens in a stream, never by watching.
export const dropEvent = (drop: TimedDropType): boolean => drop.event_triggered;

// ! Watched enough to be claimed (the core's `TimedDrop::complete`): an event drop has no watch time to
// reach, its zero minutes never count.
export const dropWatched = (drop: TimedDropType): boolean =>
  !drop.event_triggered && drop.current_minutes >= drop.required_minutes;

// ! Twitch gives an instance to a drop watched to the end: until it is claimed, it waits.
export const dropClaimable = (drop: TimedDropType): boolean =>
  drop.instance_id !== undefined && !drop.claimed;

// ! A campaign's drop tells no watch time while a subscription is still to come: only the account's
// quest says that watching counts too.
const givenBySubs = (drop: TimedDropType, account: AccountSnapshotType): boolean =>
  drop.required_subs > 0 &&
  drop.required_minutes === 0 &&
  !account.quests.some((quest) =>
    quest.groups.some((group) => group.id === drop.id && group.required_minutes > 0),
  );

// ! An evolution off or locked, or a chest the account does not hold, keeps the watch from starting.
export const dropMinable = (drop: TimedDropType, account: AccountSnapshotType): boolean =>
  !drop.event_triggered &&
  !givenBySubs(drop, account) &&
  !evolutionBlocked(drop.evolution, account.settings.badges.evolutions) &&
  drop.chest_held !== false;

// ! The claim date Twitch gave: a reward tile's last detail and the inventory's sort by date.
export const dropClaimedAt = (account: AccountSnapshotType, dropId: string): string | null =>
  account.drop_dates[dropId] ?? null;
