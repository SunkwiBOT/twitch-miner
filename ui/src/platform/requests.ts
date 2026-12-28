import { RequestKind } from "../lib/bindings/RequestKind";
import { t } from "../lib/i18n/i18n.svelte";
import { siteHost } from "../lib/site-account/site.utils";

export const PLATFORM_REQUEST_KINDS: RequestKind[] = [
  RequestKind.GQL,
  RequestKind.AUTH,
  RequestKind.PLAYLIST,
  RequestKind.SEGMENT,
  RequestKind.CHANNEL_PAGE,
  RequestKind.BEACON,
  RequestKind.HERMES,
  RequestKind.PUBSUB,
  RequestKind.CHAT,
];

export const PLATFORM_OTHER_REQUEST_KINDS: RequestKind[] = [
  RequestKind.CATALOG,
  RequestKind.BADGES,
  RequestKind.REWARDS,
  RequestKind.STEAM,
];

export const PLATFORM_REQUESTS_LABEL = (): string => t.requests_types_twitch();

export const PLATFORM_REQUEST_KIND_LABELS = {
  [RequestKind.GQL]: () => t.request_kind_gql(),
  [RequestKind.PLAYLIST]: () => t.request_kind_playlist(),
  [RequestKind.SEGMENT]: () => t.request_kind_segment(),
  [RequestKind.CHANNEL_PAGE]: () => t.request_kind_channel_page(),
  [RequestKind.BEACON]: () => t.request_kind_beacon(),
  [RequestKind.HERMES]: () => t.request_kind_hermes(),
  [RequestKind.PUBSUB]: () => t.request_kind_pubsub(),
  [RequestKind.CHAT]: () => t.request_kind_chat(),
  [RequestKind.BADGES]: () => t.request_kind_badges(),
  [RequestKind.REWARDS]: () => t.request_kind_rewards(),
  [RequestKind.STEAM]: () => t.request_kind_steam(),
};

export const PLATFORM_REQUEST_KIND_HINTS = {
  [RequestKind.GQL]: () => t.request_kind_gql_hint(),
  [RequestKind.PLAYLIST]: () => t.request_kind_playlist_hint(),
  [RequestKind.SEGMENT]: () => t.request_kind_segment_hint(),
  [RequestKind.CHANNEL_PAGE]: () => t.request_kind_channel_page_hint(),
  [RequestKind.BEACON]: () => t.request_kind_beacon_hint(),
  [RequestKind.HERMES]: () => t.request_kind_hermes_hint(),
  [RequestKind.PUBSUB]: () => t.request_kind_pubsub_hint(),
  [RequestKind.CHAT]: () => t.request_kind_chat_hint(),
  [RequestKind.BADGES]: () => t.request_kind_badges_hint({ site: siteHost() }),
  [RequestKind.REWARDS]: () => t.request_kind_rewards_hint({ site: siteHost() }),
  [RequestKind.STEAM]: () => t.request_kind_steam_hint(),
};
