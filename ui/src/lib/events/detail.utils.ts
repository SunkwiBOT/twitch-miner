import { accountName } from "../accounts/account-name";
import { type RedeemedRewardType, eventRewardPicture, redeemedReward } from "../../platform/events";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { EventKind } from "../bindings/EventKind";
import type { MinerKind } from "../bindings/MinerKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { reasonsLabel } from "../spam/spam.utils";
import {
  type EventPictureType,
  eventCampaignArt,
  eventGame,
} from "../catalogue/campaign-picture.utils";
import { PictureKind } from "../../components/ui/picture.constants";
import { escapeEmphasis, strong, type TextCategoryType } from "../text.utils";
import { type EventTextType, eventText } from "./event-text.utils";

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
export const eventDetail = (event: MinerEventType): string[] =>
  event.kind === EventKind.REWARD_REDEEMED
    ? burstDetail(event)
    : event.detail
      ? [escapeEmphasis(event.detail)]
      : [];

export type HistoryViewType = {
  owner: AccountSnapshotType | undefined;
  accountName: string;
  login: string | undefined;
  miner: MinerKind | undefined;
  sentence: EventTextType;
  reward: RedeemedRewardType | null;
  detail: string[];
  picture: EventPictureType | null;
  game: TextCategoryType | null;
};

export const historyView = (
  event: MinerEventType,
  accounts: AccountSnapshotType[],
): HistoryViewType => {
  const owner = accounts.find((a) => a.id === event.account_id);
  const rewardImage = eventRewardPicture(event);

  return {
    owner,
    accountName: owner ? accountName(owner) : event.account_login,
    login: event.context.channel,
    miner: event.context.miner,
    sentence: eventText(event, { channelShown: true, linked: true, gameShown: true }),
    reward: redeemedReward(event),
    detail: eventDetail(event),
    picture: rewardImage ? { src: rewardImage, kind: PictureKind.TILE } : eventCampaignArt(event),
    game: eventGame(event),
  };
};
