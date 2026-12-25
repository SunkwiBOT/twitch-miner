import { accountName } from "../accounts/account-name";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { EventKind } from "../bindings/EventKind";
import type { MinerKind } from "../bindings/MinerKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { reasonsLabel } from "../spam/spam.utils";
import { eventGame } from "../catalogue/campaign-picture.utils";
import {
  escapeEmphasis,
  plainSentence,
  strong,
  type SentenceType,
  type TextCategoryType,
} from "../text.utils";
import { eventText } from "./event-text.utils";

const burstDetail = (event: MinerEventType): string[] => {
  const { count = 0, sent = 0, cancelled = 0, refusals = [], failures = [] } = event.context;
  const refused = count - sent - cancelled;

  return [
    refused > 0
      ? t.ev_rewards_refused({
          refused,
          formattedRefused: strong(number(refused)),
          reason: reasonsLabel(refusals, failures),
        })
      : "",
    cancelled > 0
      ? t.spam_cancelled({ count: cancelled, formattedCount: strong(number(cancelled)) })
      : "",
  ].filter(Boolean);
};

// ! The parts of an event's detail line, split by « · » where shown (`Parts`).
export const eventDetail = (event: MinerEventType): SentenceType[] =>
  (event.kind === EventKind.REWARD_REDEEMED
    ? burstDetail(event)
    : event.detail
      ? [escapeEmphasis(event.detail)]
      : []
  ).map(plainSentence);

export type HistoryViewType = {
  owner: AccountSnapshotType | undefined;
  accountName: string;
  login: string | undefined;
  miner: MinerKind | undefined;
  sentence: SentenceType;
  detail: SentenceType[];
  game: TextCategoryType | null;
};

export const historyView = (
  event: MinerEventType,
  accounts: AccountSnapshotType[],
): HistoryViewType => {
  const owner = accounts.find((a) => a.id === event.account_id);

  return {
    owner,
    accountName: owner ? accountName(owner) : event.account_login,
    login: event.context.channel,
    miner: event.context.miner,
    sentence: eventText(event, { channelShown: true, linked: true, gameShown: true }),
    detail: eventDetail(event),
    game: eventGame(event),
  };
};
