import {
  HttpMethod,
  type HttpRouteType,
  type PlatformServerMessageType,
  TauriCommand,
} from "../lib/api/api.constants";
import { listen, type UnsubscribeType } from "../lib/api/tauri";
import type { BurstProgressType } from "../lib/bindings/BurstProgressType";
import { DesktopEvent } from "../lib/bindings/DesktopEvent";
import { ProxyTestTarget } from "../lib/bindings/ProxyTestTarget";
import { RoutesApi } from "../lib/bindings/RoutesApi";
import { ServerMessageKind } from "../lib/bindings/ServerMessageKind";

// ! This app's own commands' routes in a browser, beside the kit's (`lib/api/client.ts`).
export const PLATFORM_ROUTES = {
  [TauriCommand.REFRESH_BADGES]: { route: RoutesApi.BADGES_REFRESH, method: HttpMethod.POST },
  [TauriCommand.START_LOGIN]: { route: RoutesApi.LOGIN_FLOW, method: HttpMethod.POST },
  [TauriCommand.CHANNEL_BANNERS]: { route: RoutesApi.CHANNELS_BANNERS, method: HttpMethod.POST },
  [TauriCommand.CHANNEL_BADGES]: { route: RoutesApi.CHANNELS_BADGES, method: HttpMethod.GET },
  [TauriCommand.SPAM_CHANNEL]: { route: RoutesApi.SPAM_CHANNEL, method: HttpMethod.GET },
  [TauriCommand.SUPPORT_REWARD]: { route: RoutesApi.SUPPORT_REWARD, method: HttpMethod.GET },
  [TauriCommand.REDEEM_SUPPORT]: { route: RoutesApi.SUPPORT_REDEEM, method: HttpMethod.POST },
  [TauriCommand.SPAM_BALANCE]: { route: RoutesApi.SPAM_BALANCE, method: HttpMethod.GET },
  [TauriCommand.REDEEM]: { route: RoutesApi.SPAM_REDEEM, method: HttpMethod.POST },
  [TauriCommand.BADGES]: { route: RoutesApi.BADGES, method: HttpMethod.GET },
  [TauriCommand.STEAM_LIBRARY]: { route: RoutesApi.STEAM_LIBRARY, method: HttpMethod.GET },
} satisfies Partial<Record<TauriCommand, HttpRouteType>>;

export const PLATFORM_PROXY_TARGET = ProxyTestTarget.TWITCH;

// ! The push channel's own messages beside the shared ones: a spam burst's progress.
export type PlatformListenersType = { onBurst: (progress: BurstProgressType) => void };

export const PLATFORM_SERVER_MESSAGES: readonly PlatformServerMessageType[] = [
  {
    kind: ServerMessageKind.BURST,
    field: "progress",
    handle: (message, listeners) => {
      if (message.type === ServerMessageKind.BURST) {
        listeners.onBurst(message.progress);
      }
    },
  },
];

export const PLATFORM_DESKTOP_LISTENS: readonly ((
  listeners: PlatformListenersType,
) => Promise<UnsubscribeType>)[] = [
  (listeners) => listen(DesktopEvent.BURST_PROGRESS, listeners.onBurst),
];
