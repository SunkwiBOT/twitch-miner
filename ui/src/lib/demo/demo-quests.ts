import { campaignIgnored } from "../accounts/exclusions.utils";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { BenefitKind } from "../bindings/BenefitKind";
import { CampaignKind } from "../bindings/CampaignKind";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { CampaignType } from "../bindings/CampaignType";
import type { LeftOutCampaignType } from "../bindings/LeftOutCampaignType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import type { QuestType } from "../bindings/QuestType";
import { demo, type DemoAccountType, now } from "./demo-state";

// ! The core's `Quest::to_campaign`, for a quest of one category the account has not begun.
const campaignOf = (quest: QuestType): CampaignType[] => {
  const category = quest.groups.at(0)?.categories.at(0);

  return category
    ? [
        {
          id: quest.id,
          name: quest.name,
          kind: CampaignKind.QUEST,
          category,
          categories: [category],
          sitewide: false,
          status: CampaignStatus.ACTIVE,
          image_url: quest.image_url,
          web_url: quest.web_url,
          starts_at: quest.starts_at,
          ends_at: quest.ends_at,
          allowed_channels: [],
          live_channels: [],
          drops: quest.groups.map((group) => ({
            id: group.id,
            name: group.rewards.at(0)?.name ?? "",
            starts_at: quest.starts_at,
            ends_at: quest.ends_at,
            required_minutes: group.required_minutes,
            required_subs: group.required_subs,
            current_subs: 0,
            current_minutes: 0,
            claimed: false,
            precondition_drop_ids: [],
            benefits: group.rewards.map((reward) => ({
              id: reward.id,
              name: reward.name,
              kind: BenefitKind.OTHER,
              image_url: reward.image_url,
              badges: [],
            })),
            badge_owned: false,
            after_all: false,
            periods_done: 0,
            event_triggered: false,
          })),
          needs_link: false,
          in_inventory: false,
        },
      ]
    : [];
};

export const demoQuestCampaigns = (account: DemoAccountType): CampaignType[] =>
  account.mining && account.settings.farm.masters.badges
    ? demo.questsList
        .filter((quest) => !quest.sitewide && Date.parse(quest.ends_at) > now())
        .flatMap(campaignOf)
    : [];

const farmed = (account: DemoAccountType): CampaignType[] =>
  demoQuestCampaigns(account).filter(
    (campaign) => !campaignIgnored(account.settings.exclusions, campaign.id),
  );

const watchable = (campaign: CampaignType): boolean =>
  campaign.drops.some((drop) => drop.required_minutes > 0);

export const demoQuestQueue = (account: DemoAccountType): QueueItemType[] =>
  farmed(account)
    .filter(watchable)
    .map((campaign) => ({
      campaign_id: campaign.id,
      name: campaign.name,
      category: campaign.category,
      reason: QueueReason.BADGES,
      live_channels: 0,
      remaining_minutes: campaign.drops[0].required_minutes,
      ends_at: campaign.ends_at,
      linked: null,
      blocked: QueueBlock.NOT_OFFERED,
    }));

// ! What is earned with a subscription: shown with what it asks, never farmed.
export const demoQuestsLeftOut = (
  account: DemoAccountType,
  queue: AccountSnapshotType["queue"],
): LeftOutCampaignType[] =>
  farmed(account)
    .filter((campaign) => !watchable(campaign))
    .map((campaign) => ({
      campaign_id: campaign.id,
      reason: LeftOutReason.SUB_REQUIRED,
      position: queue.length,
    }));
