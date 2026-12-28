// ! Maps the demo's catalogue (`demo-catalogue.ts`: a host page's cached copy, else the committed
// fixture of real campaigns) into the campaigns, badges and reward campaigns it shows. Used only
// in demo mode. A host's answer of an unexpected shape throws: the caller keeps what it had.
import { BadgeSource } from "../bindings/BadgeSource";
import type { BenefitType } from "../bindings/BenefitType";
import { BenefitKind } from "../bindings/BenefitKind";
import type { CampaignType } from "../bindings/CampaignType";
import { CampaignKind } from "../bindings/CampaignKind";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { ChannelRefType } from "../bindings/ChannelRefType";
import type { ChannelType } from "../bindings/ChannelType";
import type { CategoryType } from "../bindings/CategoryType";
import type { GlobalBadgeType } from "../bindings/GlobalBadgeType";
import type { QuestGroupType } from "../bindings/QuestGroupType";
import { QuestStatus } from "../bindings/QuestStatus";
import type { QuestType } from "../bindings/QuestType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { SITE } from "../partners.constants";
import type { DemoCatalogueType } from "./demo-catalogue";

type RawBenefitType = {
  id: string;
  name: string;
  imageAssetURL: string;
  distributionType?: string;
};

type RawBenefitEdgeType = { benefit: RawBenefitType };

type RawTimeBasedDropType = {
  id: string;
  name: string;
  startAt: string;
  endAt: string;
  requiredMinutesWatched: number;
  requiredSubs: number;
  benefitEdges: RawBenefitEdgeType[];
  repeat?: { everyHours: number | null; times: number } | null;
  eventTriggered?: boolean;
};

type RawChannelRefType = { id: string; name: string; displayName?: string | null };

// ! The game's channels currently live and drops-enabled right now (distinct from `allow.channels`,
// the drop's own eligibility whitelist, usually empty for a sitewide campaign): mapped both into
// `CampaignType.live_channels` for display and, separately, to pick a plausible real streamer for
// the demo's own mining account.
type RawLiveChannelType = {
  id: string;
  login: string;
  displayName: string;
  profileImageUrl?: string | null;
};

type RawDropRewardType = {
  id: string;
  name: string;
  imageURL: string;
  webUrl?: string;
  startAt: string;
  endAt: string;
  game: { id: string; name: string };
  allow: { isEnabled: boolean; channels?: RawChannelRefType[] };
  timeBasedDrops: RawTimeBasedDropType[];
  liveChannels?: RawLiveChannelType[];
  liveChannelsReadAt?: string | null;
};

type RawGameCampaignType = {
  gameId: string;
  gameDisplayName: string;
  gameBoxArtURL: string;
  rewards: RawDropRewardType[];
};

type RawTwitchDropsResponseType = { games: RawGameCampaignType[] };

type RawTwitchBadgeCategoryType = { id: string; name: string };

type RawTwitchBadgeRequirementType = {
  source: string;
  watchTimeOnly: boolean;
  requiredMinutes: number;
  requiredSubs: number;
  gameId: string | null;
  gameName: string;
  channels: string[];
  channelCount: number;
  startAt: string | null;
  endAt: string | null;
  campaignId: string | null;
  campaignName: string | null;
  repeat?: { everyHours: number | null; times: number } | null;
  categories?: RawTwitchBadgeCategoryType[];
  collection?: { chestSize: number | null; completeAll: boolean } | null;
  evolvesFrom?: { setId: string; versionId: string } | null;
  liveChannels?: RawLiveChannelType[];
  liveChannelsReadAt?: string | null;
};

type RawTwitchBadgeType = {
  setId: string;
  versionId: string;
  title: string;
  description: string;
  imageUrl1x: string;
  imageUrl2x: string;
  clickUrl: string | null;
  firstSeenAt: string | null;
  requirement: RawTwitchBadgeRequirementType | null;
  webUrl?: string;
};

type RawTwitchBadgesResponseType = { badges: RawTwitchBadgeType[] };

// ! An entry's page by its path on the app's own site: the committed fixture keeps the path alone
// (`demo-fixture.mjs`), and a host page's copy names the same page whatever host it was read from.
const sitePage = (webUrl: string | undefined): string | undefined => {
  if (!webUrl) {
    return undefined;
  }

  const { pathname, search, hash } = new URL(webUrl, SITE.url);

  return new URL(`${pathname}${search}${hash}`, SITE.url).href;
};

const statusOf = (startsAt: string, endsAt: string, now: number): CampaignStatus => {
  if (now < Date.parse(startsAt)) {
    return CampaignStatus.UPCOMING;
  }

  return now > Date.parse(endsAt) ? CampaignStatus.EXPIRED : CampaignStatus.ACTIVE;
};

// ! Same rule as the real app (`BenefitKind::from_twitch`, miner-core): Twitch's own
// `distributionType` says whether a reward is a badge, an emote or an in-game item.
const BENEFIT_KINDS: Record<string, BenefitKind> = {
  BADGE: BenefitKind.BADGE,
  EMOTE: BenefitKind.EMOTE,
  DIRECT_ENTITLEMENT: BenefitKind.IN_GAME_ITEM,
};

const mapBenefit = (benefit: RawBenefitType): BenefitType => ({
  id: benefit.id,
  name: benefit.name,
  kind: BENEFIT_KINDS[benefit.distributionType ?? ""] ?? BenefitKind.OTHER,
  image_url: benefit.imageAssetURL,
  badges: [],
});

const mapDrop = (drop: RawTimeBasedDropType): TimedDropType => ({
  id: drop.id,
  name: drop.name,
  starts_at: drop.startAt,
  ends_at: drop.endAt,
  required_minutes: drop.requiredMinutesWatched,
  required_subs: drop.requiredSubs,
  current_subs: 0,
  current_minutes: 0,
  claimed: false,
  preconditions_met: true,
  precondition_drop_ids: [],
  benefits: drop.benefitEdges.map((edge) => mapBenefit(edge.benefit)),
  badge_owned: false,
  repeat: drop.repeat
    ? { times: drop.repeat.times, every_hours: drop.repeat.everyHours ?? undefined }
    : undefined,
  after_all: false,
  periods_done: 0,
  event_triggered: drop.eventTriggered ?? false,
});

const mapChannel = (channel: RawChannelRefType): ChannelRefType => ({
  id: channel.id,
  login: channel.name,
  display_name: channel.displayName ?? channel.name,
});

const mapLiveChannel = (channel: RawLiveChannelType): ChannelRefType => ({
  id: channel.id,
  login: channel.login,
  display_name: channel.displayName,
});

const mapLiveChannelFull = (channel: RawLiveChannelType): ChannelType => ({
  id: channel.id,
  login: channel.login,
  display_name: channel.displayName,
  avatar_url: channel.profileImageUrl ?? undefined,
  live: true,
  drops_enabled: true,
});

const mapReward = (
  reward: RawDropRewardType,
  game: { id: string; name: string; boxArtUrl: string },
  now: number,
): { campaign: CampaignType; liveChannels: ChannelRefType[] } => {
  const channels = reward.allow.channels ?? [];
  const gameType = { id: game.id, name: game.name, box_art_url: game.boxArtUrl };

  return {
    campaign: {
      id: reward.id,
      name: reward.name,
      kind: CampaignKind.DROPS,
      category: gameType,
      categories: [gameType],
      sitewide: channels.length === 0,
      status: statusOf(reward.startAt, reward.endAt, now),
      image_url: reward.imageURL,
      web_url: sitePage(reward.webUrl),
      starts_at: reward.startAt,
      ends_at: reward.endAt,
      allowed_channels: channels.map(mapChannel),
      live_channels: (reward.liveChannels ?? []).map(mapLiveChannelFull),
      live_channels_read_at: reward.liveChannelsReadAt ?? undefined,
      drops: reward.timeBasedDrops.map(mapDrop),
      needs_link: (() => {
        const benefits = reward.timeBasedDrops.flatMap((drop) => drop.benefitEdges);
        return (
          benefits.length === 0 ||
          benefits.some(
            (edge) =>
              edge.benefit.distributionType !== "BADGE" &&
              edge.benefit.distributionType !== "EMOTE",
          )
        );
      })(),
      in_inventory: false,
    },
    liveChannels: (reward.liveChannels ?? []).map(mapLiveChannel),
  };
};

export type LiveCampaignsType = {
  campaigns: CampaignType[];
  liveChannelsByCampaignId: Map<string, ChannelRefType[]>;
};

export const liveCampaigns = (catalogue: DemoCatalogueType, now: number): LiveCampaignsType => {
  const data = catalogue.drops as RawTwitchDropsResponseType | undefined;

  if (!data) {
    throw new Error("no live catalogue");
  }

  const mapped = data.games.flatMap((game) =>
    game.rewards.map((reward) =>
      mapReward(
        reward,
        { id: game.gameId, name: game.gameDisplayName, boxArtUrl: game.gameBoxArtURL },
        now,
      ),
    ),
  );

  if (mapped.length === 0) {
    throw new Error("no live campaign");
  }

  return {
    campaigns: mapped.map(({ campaign }) => campaign),
    liveChannelsByCampaignId: new Map(
      mapped.map(({ campaign, liveChannels }) => [campaign.id, liveChannels]),
    ),
  };
};

const mapBadge = (badge: RawTwitchBadgeType): GlobalBadgeType => ({
  set_id: badge.setId,
  version_id: badge.versionId,
  title: badge.title,
  description: badge.description,
  image_url: badge.imageUrl2x || badge.imageUrl1x,
  click_url: badge.clickUrl ?? undefined,
  web_url: sitePage(badge.webUrl),
  first_seen_at: badge.firstSeenAt ?? undefined,
  requirement: badge.requirement
    ? {
        source:
          badge.requirement.source === BadgeSource.TWITCH_DESCRIPTION
            ? BadgeSource.TWITCH_DESCRIPTION
            : BadgeSource.DROPS,
        watch_time_only: badge.requirement.watchTimeOnly,
        required_minutes: badge.requirement.requiredMinutes,
        required_subs: badge.requirement.requiredSubs,
        category_id: badge.requirement.gameId ?? undefined,
        category_name: badge.requirement.gameName,
        channels: badge.requirement.channels,
        channel_count: badge.requirement.channelCount,
        live_channels: (badge.requirement.liveChannels ?? []).map(mapLiveChannelFull),
        live_channels_read_at: badge.requirement.liveChannelsReadAt ?? undefined,
        starts_at: badge.requirement.startAt ?? undefined,
        ends_at: badge.requirement.endAt ?? undefined,
        campaign_id: badge.requirement.campaignId ?? undefined,
        campaign_name: badge.requirement.campaignName ?? undefined,
        repeat: badge.requirement.repeat
          ? {
              times: badge.requirement.repeat.times,
              every_hours: badge.requirement.repeat.everyHours ?? undefined,
            }
          : undefined,
        categories: (badge.requirement.categories ?? []).map((category) => ({
          id: category.id,
          name: category.name,
        })),
        collection: badge.requirement.collection
          ? {
              chest_size: badge.requirement.collection.chestSize ?? undefined,
              complete_all: badge.requirement.collection.completeAll,
            }
          : undefined,
        evolves_from: badge.requirement.evolvesFrom
          ? `${badge.requirement.evolvesFrom.setId}/${badge.requirement.evolvesFrom.versionId}`
          : undefined,
      }
    : undefined,
});

export const liveBadges = (catalogue: DemoCatalogueType): GlobalBadgeType[] => {
  const data = catalogue.badges as RawTwitchBadgesResponseType | undefined;

  if (!data || data.badges.length === 0) {
    throw new Error("no live badge");
  }

  return data.badges.map(mapBadge);
};

type RawRewardCategoryType = { id: string; displayName: string; slug?: string };

type RawQuestRewardType = {
  id: string;
  name: string;
  thumbnailImage?: { image1xURL?: string } | null;
};

type RawQuestGroupType = {
  id: string;
  categories?: RawRewardCategoryType[];
  rewards?: RawQuestRewardType[];
  repeat?: { everyHours: number | null; times: number } | null;
  unlockRequirements: {
    minuteWatchedGoal: number;
    subsGoal: number;
    turboSubsGoal: number;
    eventTriggerGoal: number;
  };
};

type RawRewardCampaignType = {
  id: string;
  name: string;
  brand: string;
  startsAt: string;
  endsAt: string;
  image?: { image1xURL?: string } | null;
  summary?: string;
  aboutURL?: string;
  externalURL?: string;
  webUrl?: string;
  isSitewide: boolean;
  game?: RawRewardCategoryType | null;
  rewardGroups: RawQuestGroupType[];
};

type RawTwitchRewardsResponseType = { campaigns: RawRewardCampaignType[] };

const mapCategory = (category: RawRewardCategoryType): CategoryType => ({
  id: category.id,
  name: category.displayName,
  slug: category.slug,
  box_art_url: `https://static-cdn.jtvnw.net/ttv-boxart/${category.id}-285x380.jpg`,
});

// ! The core's `parse_quests`, for an account that has not started any of them yet.
const mapQuest = (campaign: RawRewardCampaignType): QuestType => ({
  id: campaign.id,
  name: campaign.name,
  brand: campaign.brand,
  starts_at: campaign.startsAt,
  ends_at: campaign.endsAt,
  image_url: campaign.image?.image1xURL,
  summary: campaign.summary ?? "",
  about_url: campaign.aboutURL || campaign.externalURL || undefined,
  web_url: sitePage(campaign.webUrl),
  sitewide: campaign.isSitewide,
  category: campaign.game ? mapCategory(campaign.game) : undefined,
  groups: campaign.rewardGroups.map((group): QuestGroupType => ({
    id: group.id,
    name: "",
    required_minutes: group.unlockRequirements.minuteWatchedGoal,
    required_subs:
      group.unlockRequirements.subsGoal +
      group.unlockRequirements.turboSubsGoal +
      group.unlockRequirements.eventTriggerGoal,
    current_subs: 0,
    categories: (group.categories ?? []).map(mapCategory),
    rewards: (group.rewards ?? []).map((reward) => ({
      id: reward.id,
      name: reward.name,
      image_url: reward.thumbnailImage?.image1xURL,
      badges: [],
    })),
    status: QuestStatus.NOT_STARTED,
    current_minutes: 0,
    grant_count: 0,
    repeat: group.repeat
      ? { times: group.repeat.times, every_hours: group.repeat.everyHours ?? undefined }
      : undefined,
    after_all: false,
  })),
  completed: false,
});

export const liveQuests = (catalogue: DemoCatalogueType): QuestType[] =>
  ((catalogue.rewards as RawTwitchRewardsResponseType | undefined)?.campaigns ?? []).map(mapQuest);
