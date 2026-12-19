import type { SearchChannelType } from "../lib/bindings/SearchChannelType";

export const channelVerified = (channel: SearchChannelType): boolean => channel.verified;

// ! A channel read from a search alone: Twitch says nothing yet of its drops.
export const PLATFORM_CHANNEL_DEFAULTS = { drops_enabled: false };
