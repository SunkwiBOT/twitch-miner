import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { CampaignProgressType } from "../lib/bindings/CampaignProgressType";
import { CampaignKind } from "../lib/bindings/CampaignKind";
import type { CampaignType } from "../lib/bindings/CampaignType";
import type { CategoryEntryType } from "../lib/bindings/CategoryEntryType";
import type { DropStateType } from "../lib/bindings/DropStateType";
import type { TimedDropType } from "../lib/bindings/TimedDropType";
import { offeredQuest, outsideGames } from "../lib/catalogue/campaign.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { strong } from "../lib/text.utils";

const IMAGE_PLACEHOLDER = "/CAMPAIGN/default.png";

// ! The campaign's own picture (`DropCampaign.imageURL`); Twitch's placeholder counts as none.
export const campaignOwnImage = (campaign: CampaignType): string | undefined =>
  campaign.image_url?.endsWith(IMAGE_PLACEHOLDER) ? undefined : campaign.image_url;

// ! The page where Twitch links the game account a campaign asks for.
export const campaignLinkUrl = (campaign: CampaignType): string | undefined => campaign.link_url;

export const campaignProgress = (
  base: CampaignType,
  progress: CampaignProgressType,
): Partial<CampaignType> => ({ link_url: progress.link_url ?? base.link_url });

export const dropProgress = (state: DropStateType): Partial<TimedDropType> => ({
  badge_owned: state.badge_owned,
  current_subs: state.current_subs,
  periods_done: state.periods_done,
  next_period_at: state.next_period_at,
});

export const campaignOwnChannelsText = (campaign: CampaignType): string | undefined =>
  offeredQuest(campaign) ? t.campaign_channels_offered() : undefined;

// ! A sitewide quest spans every category and a channel's event none: no one game to exclude. A game
// without an id still matches by name.
export const campaignGame = (campaign: CampaignType): CategoryEntryType | null =>
  outsideGames(campaign)
    ? null
    : {
        id: campaign.category.id || undefined,
        name: campaign.category.name,
        box_art_url: campaign.category.box_art_url,
      };

// ! While Twitch refuses the Drops inventory, a claim alone says whether a publisher account is linked:
// what to tell of a Drop held as not linked, which can then be claimed by hand.
export const claimAskingLink = (account: AccountSnapshotType): string | null =>
  account.claims_ask_link ? t.inventory_claim_asks_link({ claim: strong(t.reward_claim()) }) : null;

export const campaignNeedsLink = (campaign: CampaignType): boolean => campaign.needs_link;

// ! Only a Drops campaign has a link standing (`Campaign::link_standing`), whatever a quest's drops ask.
export const campaignLinkRanked = (campaign: CampaignType): boolean =>
  campaign.kind === CampaignKind.DROPS && campaign.needs_link;

// ! A pinned campaign is farmed whatever its row: what its missing link costs.
export const pinnedUnlinkedText = (): string => t.pin_unlinked();
