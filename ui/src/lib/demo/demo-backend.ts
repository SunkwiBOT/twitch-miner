// ! The demo's fake server: holds an in-memory snapshot, answers every call the UI makes through
// `api/client.ts`, and ticks minutes/points on its own so the interface feels alive. Dynamically
// imported only when `DEMO_MODE` is true (`demo.constants.ts`): never bundled in the real app.
import { LocalApiPermission } from "../bindings/LocalApiPermission";
import { PasswordOrigin } from "../bindings/PasswordOrigin";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { ExportAccountsRequestType } from "../bindings/ExportAccountsRequestType";
import type { ImportAccountsRequestType } from "../bindings/ImportAccountsRequestType";
import type { ImportTokenOutcomeType } from "../bindings/ImportTokenOutcomeType";
import type { OpenAccountsFileRequestType } from "../bindings/OpenAccountsFileRequestType";
import { demoExportAccounts, demoOpenAccounts, demoSignIns } from "./demo-accounts-file";
import type { AuthStatusType } from "../bindings/AuthStatusType";
import type { BadgesResponseType } from "../bindings/BadgesResponseType";
import type { CatalogResponseType } from "../bindings/CatalogResponseType";
import type { ChannelQueryType } from "../bindings/ChannelQueryType";
import type { ChannelsLookupResponseType } from "../bindings/ChannelsLookupResponseType";
import type { ChannelType } from "../bindings/ChannelType";
import { BetResult } from "../bindings/BetResult";
import { ClientPersonaType } from "../bindings/ClientPersonaType";
import { CommandName } from "../bindings/CommandName";
import type { CommandType } from "../bindings/CommandType";
import type { DropsByCategoryType } from "../bindings/DropsByCategoryType";
import { AccountSignInStatus } from "../bindings/AccountSignInStatus";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { HistoryResponseType } from "../bindings/HistoryResponseType";
import type { HistoryCurveQueryType } from "../bindings/HistoryCurveQueryType";
import type { BetsExportQueryType } from "../bindings/BetsExportQueryType";
import type { StrategyHistoryQueryType } from "../bindings/StrategyHistoryQueryType";
import type { HistoryPredictionsQueryType } from "../bindings/HistoryPredictionsQueryType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { HistoryCurveResponseType } from "../bindings/HistoryCurveResponseType";
import { ImportTokensFlowStatus } from "../bindings/ImportTokensFlowStatus";
import type { ImportTokensRequestType } from "../bindings/ImportTokensRequestType";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import { LogLevel } from "../bindings/LogLevel";
import { LoginFlowStatus } from "../bindings/LoginFlowStatus";
import type { NotificationPreviewRequestType } from "../bindings/NotificationPreviewRequestType";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import type { SummaryPreviewRequestType } from "../bindings/SummaryPreviewRequestType";
import type { SummaryTestRequestType } from "../bindings/SummaryTestRequestType";
import { NotificationTarget } from "../bindings/NotificationTarget";
import type { PointsByDayType } from "../bindings/PointsByDayType";
import { ExportFormat } from "../bindings/ExportFormat";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { PredictionExportResponseType } from "../bindings/PredictionExportResponseType";
import type { RequestEntryType } from "../bindings/RequestEntryType";
import { RequestKind } from "../bindings/RequestKind";
import { RequestOutcome } from "../bindings/RequestOutcome";
import { RequestSource } from "../bindings/RequestSource";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import type { SpamBalanceType } from "../bindings/SpamBalanceType";
import type { SpamChannelViewType } from "../bindings/SpamChannelViewType";
import type { StreamerPointsType } from "../bindings/StreamerPointsType";
import type { CreateLocalApiTokenRequestType } from "../bindings/CreateLocalApiTokenRequestType";
import type { CreateWebhookRequestType } from "../bindings/CreateWebhookRequestType";
import type { LocalApiTokenIdRequestType } from "../bindings/LocalApiTokenIdRequestType";
import type { LocalApiTokenViewType } from "../bindings/LocalApiTokenViewType";
import type { UpdateWebhookRequestType } from "../bindings/UpdateWebhookRequestType";
import type { ViewStateType } from "../bindings/ViewStateType";
import { WebhookDeliveryOutcome } from "../bindings/WebhookDeliveryOutcome";
import type { WebhookDeliveryType } from "../bindings/WebhookDeliveryType";
import type { WebhookIdRequestType } from "../bindings/WebhookIdRequestType";
import type { WebhookViewType } from "../bindings/WebhookViewType";
import type { StreamerViewType } from "../bindings/StreamerViewType";
import { SupportRedeemOutcome } from "../bindings/SupportRedeemOutcome";
import type { SupportRedeemRequestType } from "../bindings/SupportRedeemRequestType";
import type { SupportRedeemResponseType } from "../bindings/SupportRedeemResponseType";
import type { SupportRewardResponseType } from "../bindings/SupportRewardResponseType";
import type { SupportRewardViewType } from "../bindings/SupportRewardViewType";
import { TauriCommand } from "../api/api.constants";
import { demoAppInfo } from "./demo-app-info";
import { demoChannelBadges } from "./demo-creators";
import { demoLogsPage, demoRequestsPage } from "./demo-technical";
import type { ListenersType, RoutedCommandType } from "../api/client";
import { DEMO_LIVE_REFRESH_MS, DEMO_TICK_MS } from "./demo.constants";
import {
  DEMO_SUPPORT_CHANNEL,
  DEMO_SUPPORT_COST,
  defaultAccountSettings,
  demoChannel,
  demoSpamReward,
  realChannelType,
} from "./demo-fixtures";
import { newAccount, nextAccountChannel, realChannel, usedLogins } from "./demo-accounts";
import { addMiningAccount, handleCommand, randomCode, settleLogin } from "./demo-commands";
import { channelBook } from "./demo-history";
import { inRange } from "./demo-time";
import { seedJournal } from "./demo-journal";
import { demoBetsExport, demoStrategyHistory } from "./demo-betting";
import { demoHistoryPredictions, demoPredictions, demoPredictionsCsv } from "./demo-predictions";
import { demoPreviews, demoSummary } from "./demo-previews";
import {
  buildSnapshot,
  emit,
  farmedCampaign,
  firstUnclaimedDrop,
  progressFor,
  push,
} from "./demo-snapshot";
import { demo, iso, now } from "./demo-state";
import { DEMO_STEAM_READ_MS, demoSteamLibrary } from "./demo-steam";
import { loadLiveData, tick } from "./demo-ticks";
import {
  scenarioCatalogue,
  scenarioConnected,
  scenarioPassword,
  scenarioStartupProblem,
  startScenario,
} from "./demo-scenarios";
import { farmsCampaigns } from "../accounts/farm-switches";

const supportStreamer = (accountId: string): StreamerViewType | undefined =>
  buildSnapshot()
    .accounts.find((account) => account.id === accountId)
    ?.streamers.find((streamer) => streamer.login === DEMO_SUPPORT_CHANNEL);

const supportRewardOf = (accountId: string): SupportRewardViewType => ({
  cost: DEMO_SUPPORT_COST,
  balance: supportStreamer(accountId)?.points.balance ?? 0,
});

export const demoSubscribe = (l: ListenersType): (() => void) => {
  demo.listeners = l;
  l.onConnection(scenarioConnected());
  push();

  if (!demo.tickHandle) {
    demo.tickHandle = setInterval(tick, DEMO_TICK_MS);
  }

  if (!demo.liveHandle) {
    void loadLiveData();
    demo.liveHandle = setInterval(() => void loadLiveData(), DEMO_LIVE_REFRESH_MS);
  }

  return () => {
    demo.listeners = null;
  };
};

// ! The banner's « Simulate… » menu calls these directly (never through `demoTransport`'s
// `CommandType`: no such command exists in the real core, these are demo-only shortcuts):
// each puts the real app into the exact state a live account would reach on its own.
const SIMULATED_STREAM_START_LOGIN = "redkhey";

export const simulateDropFinish = (): void => {
  const account = demo.accounts.find(
    (a) => a.mining && farmsCampaigns(a.settings) && a.settings.enabled,
  );
  const active = account ? firstUnclaimedDrop(account) : null;
  const drop = active?.campaign.drops.find((d) => d.id === active.dropId);

  if (!account || !active || !drop) {
    return;
  }

  const state = progressFor(account, active.dropId);

  state.minutes = drop.required_minutes;
  state.instanceId = `demo-instance-${account.id}-${drop.id}`;
  state.claimed = true;
  state.claimedAt = now();
  account.stats.drops_claimed += 1;
  emit(account.id, account.login, EventKind.DROP_CLAIMED, EventCategory.DROPS, drop.name, {
    campaign_id: active.campaign.id,
    campaign_name: active.campaign.name,
    drop_id: drop.id,
    drop_name: drop.name,
    category: active.campaign.category.name,
  });
  push();
};

export const simulateStreamStart = (): void => {
  const account = demo.accounts.find((a) => a.mining) ?? demo.accounts[0];
  const channel = realChannelType(realChannel(SIMULATED_STREAM_START_LOGIN), { live: true });

  emit(
    account.id,
    account.login,
    EventKind.STREAM_ONLINE,
    EventCategory.OTHER,
    channel.display_name,
    {
      channel: channel.login,
      channel_name: channel.display_name,
      avatar: channel.avatar_url,
    },
  );
  push();
};

// ! The app's own offline indicator, then its recovery, a few seconds later.
export const simulatePlatformOutage = (): void => {
  clearTimeout(demo.outageTimer);
  demo.listeners?.onConnection(false);
  demo.outageTimer = setTimeout(() => demo.listeners?.onConnection(true), 4_000);
};

// ! Commands the core answers once Steam or the site is read.
const STEAM_READS = new Set<CommandType["command"]>([
  CommandName.READ_STEAM_LINKS,
  CommandName.REFRESH_STEAM_LINK,
]);

const demoDeliveries = new Map<string, WebhookDeliveryType[]>();
const demoSecret = (prefix: string): string => `${prefix}demo${randomCode()}${randomCode()}`;

export const demoTransport = async (
  command: RoutedCommandType,
  request: { params?: object; data?: unknown },
): Promise<unknown> => {
  switch (command) {
    case TauriCommand.APP_INFO:
      return { app: demoAppInfo(buildSnapshot().version) };

    case TauriCommand.SNAPSHOT:
      return { snapshot: buildSnapshot() };

    case TauriCommand.COMMAND: {
      // ! `sendCommand` sends the command itself as the body (`{ data: command }`), the same body
      // the web server's `POST /api/command` reads.
      const sent = request.data as CommandType;

      if (STEAM_READS.has(sent.command)) {
        const { promise, resolve } = Promise.withResolvers<void>();

        setTimeout(resolve, DEMO_STEAM_READ_MS);
        await promise;
      }

      handleCommand(sent);

      return {};
    }

    case TauriCommand.REFRESH_BADGES:
      return { refresh: { count: demo.badgesList.length } };

    case TauriCommand.START_ACCOUNT_SIGN_IN: {
      return {
        sign_in: {
          status: AccountSignInStatus.WAITING,
          user_code: "DEMO-CODE",
          verification_uri: "https://ttv-alerts.com/activate",
          expires_at: iso(now() + 10 * 60_000),
        },
      };
    }

    case TauriCommand.START_LOGIN: {
      clearTimeout(demo.loginTimer);

      const flowId = randomCode();

      demo.login = {
        flow_id: flowId,
        // ! Demo-only, never a real Twitch address: `LoginCode.svelte` reads `DEMO_MODE` and
        // never turns this into a clickable link, with a note saying so instead.
        user_code: randomCode(),
        verification_uri: "https://www.twitch.tv/activate",
        issued_at: iso(now()),
        expires_at: iso(now() + 5 * 60_000),
        status: LoginFlowStatus.PENDING,
        refreshed: false,
      };
      push();
      demo.loginTimer = setTimeout(() => settleLogin(addMiningAccount()), 4_000);

      return { login: demo.login };
    }

    case TauriCommand.CHECK_PASTED_TOKEN: {
      const channel = nextAccountChannel();

      usedLogins.delete(channel.login);

      return {
        check: {
          login: channel.login,
          display_name: channel.displayName,
          avatar_url: channel.avatarUrl,
          already_added: false,
          persona: ClientPersonaType.WEB,
          scopes_ok: true,
        },
      };
    }

    case TauriCommand.EXPORT_ACCOUNTS:
      return demoExportAccounts(
        request.data as ExportAccountsRequestType,
        buildSnapshot().accounts,
      );

    case TauriCommand.OPEN_ACCOUNTS_FILE:
      return demoOpenAccounts(
        request.data as OpenAccountsFileRequestType,
        defaultAccountSettings({}),
      );

    case TauriCommand.IMPORT_ACCOUNTS: {
      const body = request.data as ImportAccountsRequestType<AccountSettingsType>;
      const signIns = demoSignIns(body.content);
      const lines = body.accounts.map(({ id, settings }): ImportTokenOutcomeType => {
        const found = signIns.find((signIn) => signIn.id === id);

        if (found && !demo.accounts.some((account) => account.id === id)) {
          const added = newAccount(AccountStatus.PAUSED);

          demo.accounts.push({
            ...added,
            id,
            login: found.login,
            display_name: found.display_name,
            avatar_url: found.avatar_url,
            nickname: found.nickname,
            settings: { ...added.settings, ...settings, enabled: false },
            mining: false,
          });

          return { status: "IMPORTED", account_id: id, refreshed: false };
        }

        return { status: "IMPORTED", account_id: id, refreshed: true };
      });

      demo.pendingImport = {
        flow_id: randomCode(),
        lines,
        status: ImportTokensFlowStatus.COMPLETED,
      };
      push();

      return { import: demo.pendingImport };
    }

    case TauriCommand.IMPORT_TOKENS: {
      const body = request.data as ImportTokensRequestType;
      const lines = body.tokens
        .map((token) => token.trim())
        .filter(Boolean)
        .map(() => {
          const account = newAccount(AccountStatus.MINING);

          demo.accounts = [...demo.accounts, account];

          return { status: "IMPORTED" as const, account_id: account.id, refreshed: false };
        });

      demo.pendingImport = {
        flow_id: randomCode(),
        lines,
        status: ImportTokensFlowStatus.COMPLETED,
      };
      push();

      return { import: demo.pendingImport };
    }

    case TauriCommand.LOOKUP_CHANNEL: {
      const query = request.params as ChannelQueryType;
      const known = channelBook().get(query.login);
      const match =
        known ??
        demo.catalogCampaigns
          .flatMap((c) => c.allowed_channels)
          .find((c) => c.login === query.login);
      const ref = match ?? demoChannel(`demo-lookup-${query.login}`, query.login);

      return {
        channel:
          known ??
          ({
            id: ref.id,
            login: ref.login,
            display_name: ref.display_name,
            live: false,
            drops_enabled: false,
          } satisfies ChannelType),
      };
    }

    case TauriCommand.CHANNEL_BADGES:
      return demoChannelBadges();

    case TauriCommand.CHANNEL_BANNERS:
      return { banners: {} };

    case TauriCommand.SEARCH:
      return { categories: [], channels: [] } satisfies SearchResponseType;

    case TauriCommand.LOOKUP_CHANNELS: {
      const body = request.data as { logins: string[] };
      const book = channelBook();
      const channels = body.logins.flatMap((login_) => {
        const found = book.get(login_);

        return found ? [found] : [];
      });
      const missing = body.logins.filter((login_) => !book.has(login_));

      return { channels, missing, unchecked: [] } satisfies ChannelsLookupResponseType;
    }

    case TauriCommand.FOLLOWS:
      return { channels: [] };

    case TauriCommand.SPAM_CHANNEL: {
      const query = request.params as { login: string };
      const account = demo.accounts.find((a) =>
        a.spam_channels.some((c) => c.login === query.login),
      );
      const entry = account?.spam_channels.find((c) => c.login === query.login);
      const rewards = account?.spamRewardsByLogin.get(query.login) ?? [
        demoSpamReward(`${query.login}-hydrate`, "Hydrate!", 50),
        demoSpamReward(`${query.login}-shoutout`, "Shoutout", 200),
      ];

      return {
        channel: {
          login: query.login,
          balance: {
            balance: entry?.balance ?? 1_000,
            changed_at: iso(now()),
          } satisfies SpamBalanceType,
          rewards,
        } satisfies SpamChannelViewType,
      };
    }

    case TauriCommand.SUPPORT_REWARD: {
      const { account_id } = request.params as { account_id: string };

      return { reward: supportRewardOf(account_id) } satisfies SupportRewardResponseType;
    }

    case TauriCommand.REDEEM_SUPPORT: {
      const { account_id, cost } = request.data as SupportRedeemRequestType;
      const account = demo.accounts.find((a) => a.id === account_id);

      if (account) {
        account.supportSpent = (account.supportSpent ?? 0) + cost;
      }

      push();

      return {
        outcome: SupportRedeemOutcome.REDEEMED,
        reward: supportRewardOf(account_id),
      } satisfies SupportRedeemResponseType;
    }

    case TauriCommand.SPAM_BALANCE: {
      const query = request.params as { login: string };
      const account = demo.accounts.find((a) =>
        a.spam_channels.some((c) => c.login === query.login),
      );
      const entry = account?.spam_channels.find((c) => c.login === query.login);

      return {
        balance: {
          balance: entry?.balance ?? 1_000,
          changed_at: iso(now()),
        } satisfies SpamBalanceType,
      };
    }

    case TauriCommand.REDEEM:
      return { burst_id: randomCode() };

    case TauriCommand.TEST_NOTIFICATION: {
      const testRequest = request.data as NotificationTestRequestType;
      const target = NotificationTarget[testRequest.target];

      return { target, problem: undefined } satisfies NotificationTestType;
    }

    case TauriCommand.PREVIEW_NOTIFICATIONS:
      return { previews: await demoPreviews(request.data as NotificationPreviewRequestType) };

    case TauriCommand.PREVIEW_SUMMARY:
      return await demoSummary(request.data as SummaryPreviewRequestType);

    case TauriCommand.TEST_SUMMARY:
      return {
        target: NotificationTarget[(request.data as SummaryTestRequestType).target.target],
        problem: undefined,
      } satisfies NotificationTestType;

    case TauriCommand.TEST_PROXY:
      return { latency_ms: 80 };

    case TauriCommand.HISTORY: {
      const query = request.params as HistoryQueryType;
      const filtered = demo.journal.filter(
        (event) =>
          (!query.account_ids || query.account_ids.includes(event.account_id)) &&
          (!query.category || event.category === query.category) &&
          (!query.kinds || query.kinds.includes(event.kind)),
      );

      return { events: filtered.slice(0, query.limit ?? 50) } satisfies HistoryResponseType;
    }

    case TauriCommand.PREDICTIONS_EXPORT: {
      const query = request.params as PredictionExportQueryType;
      const records = demoPredictions(query);

      return {
        content:
          query.format === ExportFormat.JSON
            ? JSON.stringify(records, null, 2)
            : demoPredictionsCsv(records),
        predictions: records.length,
        truncated: false,
      } satisfies PredictionExportResponseType;
    }

    case TauriCommand.STRATEGY_HISTORY:
      return demoStrategyHistory(request.params as StrategyHistoryQueryType);

    case TauriCommand.BETS_EXPORT:
      return demoBetsExport(request.params as BetsExportQueryType);

    case TauriCommand.HISTORY_PREDICTIONS:
      return demoHistoryPredictions(request.params as HistoryPredictionsQueryType);

    case TauriCommand.HISTORY_STATS: {
      const query = request.params as HistoryStatsQueryType;
      const sinceMs = Date.parse(query.since);
      const untilMs = Date.parse(query.until);
      const scoped = demo.journal.filter(
        (event) =>
          inRange(event, sinceMs, untilMs) &&
          (!query.account_ids || query.account_ids.includes(event.account_id)),
      );

      const pointsEvents = scoped.filter((event) => event.kind === EventKind.POINTS_EARNED);
      const dropsEvents = scoped.filter((event) => event.kind === EventKind.DROP_CLAIMED);
      const predictionsWon = scoped.filter(
        (event) =>
          event.kind === EventKind.PREDICTION_RESULT && event.context.bet_result === BetResult.WIN,
      );

      // ! Bucketed on the caller's own day boundaries, like the core: one row per day and reason.
      const boundaries = [...query.day_boundaries].sort((a, b) => Date.parse(a) - Date.parse(b));
      const byDay = new Map<string, PointsByDayType>();
      const dayChannels = new Map<string, Map<string, number>>();

      for (const event of pointsEvents) {
        const dayStart = boundaries.findLast(
          (boundary) => Date.parse(boundary) <= Date.parse(event.at),
        );

        if (!dayStart) {
          continue;
        }

        const reason = event.context.reason ?? "";
        const key = `${dayStart} ${reason}`;
        const row = byDay.get(key) ?? {
          day_start: dayStart,
          reason,
          points: 0,
          channels: [],
          channel_count: 0,
        };
        const channels = dayChannels.get(key) ?? new Map<string, number>();
        const earned = event.context.earned ?? 0;

        row.points += earned;

        if (event.context.channel) {
          channels.set(event.context.channel, (channels.get(event.context.channel) ?? 0) + earned);
        }

        byDay.set(key, row);
        dayChannels.set(key, channels);
      }

      const pointsByDay: PointsByDayType[] = [...byDay.entries()].map(([key, row]) => {
        const channels = [...(dayChannels.get(key) ?? new Map<string, number>()).entries()]
          .sort(([, a], [, b]) => b - a)
          .map(([channelLogin, points]) => ({ login: channelLogin, points }));

        return { ...row, channels, channel_count: channels.length };
      });

      const byCategory = new Map<string, number>();

      for (const event of dropsEvents) {
        const category = event.context.category ?? "Other";

        byCategory.set(category, (byCategory.get(category) ?? 0) + 1);
      }

      const dropsByCategory: DropsByCategoryType[] = [...byCategory.entries()].map(
        ([category, count]) => ({
          category,
          count,
        }),
      );

      const pointsByStreamer = new Map<string, number>();
      const minutesByStreamer = new Map<string, number>();
      const predictionsWonByStreamer = new Map<string, number>();

      for (const event of pointsEvents) {
        if (event.context.channel) {
          pointsByStreamer.set(
            event.context.channel,
            (pointsByStreamer.get(event.context.channel) ?? 0) + (event.context.earned ?? 0),
          );
        }
      }

      for (const event of scoped) {
        if (event.kind === EventKind.WATCH_STARTED && event.context.channel) {
          minutesByStreamer.set(
            event.context.channel,
            (minutesByStreamer.get(event.context.channel) ?? 0) + 30,
          );
        }
      }

      for (const event of predictionsWon) {
        if (event.context.channel) {
          predictionsWonByStreamer.set(
            event.context.channel,
            (predictionsWonByStreamer.get(event.context.channel) ?? 0) + 1,
          );
        }
      }

      const topStreamers: StreamerPointsType[] = [...pointsByStreamer.entries()]
        .sort(([, a], [, b]) => b - a)
        .map(([streamerLogin, points]) => ({ login: streamerLogin, points }));

      return {
        points_by_day: pointsByDay,
        drops_by_category: dropsByCategory,
        top_streamers_by_points: topStreamers,
        points_total: pointsEvents.reduce((sum, event) => sum + (event.context.earned ?? 0), 0),
        drops_claimed_total: dropsEvents.length,
        // ! As the core: the period's and accounts' own minutes, the sum its top streamer comes from.
        minutes_watched_total: [...minutesByStreamer.values()].reduce(
          (sum, minutes) => sum + minutes,
          0,
        ),
        predictions_won_total: predictionsWon.length,
        top_points_streamer: topStreamers.at(0),
        top_category: dropsByCategory.at(0),
        top_watched_streamer: [...minutesByStreamer.entries()]
          .sort(([, a], [, b]) => b - a)
          .map(([streamerLogin, minutes]) => ({ login: streamerLogin, minutes }))
          .at(0),
        top_predictions_streamer: [...predictionsWonByStreamer.entries()]
          .sort(([, a], [, b]) => b - a)
          .map(([streamerLogin, won]) => ({ login: streamerLogin, won }))
          .at(0),
      } satisfies HistoryStatsResponseType;
    }

    case TauriCommand.HISTORY_CURVE: {
      const query = request.params as HistoryCurveQueryType;
      const sinceMs = Date.parse(query.since);
      const untilMs = Date.parse(query.until);
      const events = demo.journal.filter(
        (event) =>
          event.account_id === query.account_id &&
          event.context.channel === query.channel &&
          inRange(event, sinceMs, untilMs),
      );

      return { events, since: query.since, until: query.until } satisfies HistoryCurveResponseType;
    }

    case TauriCommand.BADGES:
      return { badges: demo.badgesList } satisfies BadgesResponseType;

    case TauriCommand.STEAM_LIBRARY:
      return demoSteamLibrary(demo.steamLinks);

    case TauriCommand.CATALOG:
      return {
        campaigns: scenarioCatalogue() ? demo.catalogCampaigns : [],
      } satisfies CatalogResponseType;

    case TauriCommand.LOGS: {
      const lines = [
        {
          level: LogLevel.INFO,
          target: "drops_api",
          text: "Catalogue refreshed: 2 campaigns, 128 drops",
        },
        {
          level: LogLevel.INFO,
          target: "realtime",
          text: "Watching kaicenat (Just Chatting) for channel points",
        },
        {
          level: LogLevel.INFO,
          target: "watcher",
          text: "Drop progress: 18/30 min on the farming account's channel",
        },
        {
          level: LogLevel.WARN,
          target: "realtime",
          text: "stableronaldo's watch streak is at risk, recovering next live",
        },
        {
          level: LogLevel.INFO,
          target: "spam_points",
          text: "Reward redeemed on encoore's channel: Hydrate!",
        },
        {
          level: LogLevel.WARN,
          target: "drops_api",
          text: "Twitch is holding back 2 claims pending the publisher link",
        },
        {
          level: LogLevel.INFO,
          target: "updater",
          text: "No update available (running the latest release)",
        },
      ].map((line, index) => ({
        id: index + 1,
        at: iso(now() - index * 90_000),
        account: index % 2 === 0 ? demo.accounts[0]?.login : undefined,
        ...line,
      }));

      return demoLogsPage(
        lines,
        request.params as LogsQueryType,
        demo.accounts,
      ) satisfies LogsResponseType;
    }

    case TauriCommand.REQUESTS: {
      const entries: Omit<RequestEntryType<RequestKind>, "id">[] = [
        {
          source: RequestSource.LIVE,
          at: iso(now() - 2_000),
          account_id: demo.accounts[0]?.id,
          kind: RequestKind.GQL,
          method: "POST",
          target: "ChannelPointsContext",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 180,
        },
        {
          source: RequestSource.LIVE,
          at: iso(now() - 20_000),
          account_id: demo.accounts[0]?.id,
          kind: RequestKind.PLAYLIST,
          method: "GET",
          target: "usher.ttvnw.net",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 240,
        },
        {
          source: RequestSource.LIVE,
          at: iso(now() - 45_000),
          kind: RequestKind.CATALOG,
          method: "GET",
          target: "/api/twitch/drops",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 310,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 90_000),
          account_id: demo.accounts[0]?.id,
          kind: RequestKind.SEGMENT,
          method: "HEAD",
          target: "video-weaver.ttvnw.net",
          outcome: RequestOutcome.TIMEOUT,
          duration_ms: 8_000,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 120_000),
          kind: RequestKind.BADGES,
          target: "/api/twitch/badges",
          outcome: RequestOutcome.STATUS,
          status: 304,
          duration_ms: 95,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 120_000),
          kind: RequestKind.REWARDS,
          target: "/api/twitch/rewards",
          outcome: RequestOutcome.STATUS,
          status: 304,
          duration_ms: 90,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 180_000),
          account_id: demo.accounts[0]?.id,
          kind: RequestKind.AUTH,
          target: "id.twitch.tv",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 140,
        },
      ];

      return demoRequestsPage(
        entries.map((entry, index) => ({ id: index + 1, ...entry })),
        request.params as RequestsQueryType,
      ) satisfies RequestsResponseType;
    }

    case TauriCommand.VIEW_STATE:
      return { views: {} } satisfies ViewStateType;

    case TauriCommand.LOCAL_API_TOKENS:
      return { tokens: demo.demoTokens };

    case TauriCommand.CREATE_LOCAL_API_TOKEN: {
      const asked = request.data as CreateLocalApiTokenRequestType;
      const token: LocalApiTokenViewType = {
        id: randomCode(),
        name: asked.name,
        permissions: asked.permissions,
        preset: asked.preset,
        allowlist: asked.allowlist,
        created_at: iso(now()),
      };

      demo.demoTokens = [...demo.demoTokens, token];

      return { secret: demoSecret("mkt_"), token };
    }

    case TauriCommand.REVOKE_LOCAL_API_TOKEN: {
      const { id } = request.data as LocalApiTokenIdRequestType;

      demo.demoTokens = demo.demoTokens.filter((token) => token.id !== id);

      return null;
    }

    case TauriCommand.LOCAL_API_WEBHOOKS:
      return { webhooks: demo.demoWebhooks };

    case TauriCommand.CREATE_WEBHOOK: {
      const asked = request.data as CreateWebhookRequestType;
      const webhook: WebhookViewType = {
        id: randomCode(),
        url: asked.url,
        events: asked.events,
        enabled: true,
        allow_private: asked.allow_private,
        created_at: iso(now()),
      };

      demo.demoWebhooks = [...demo.demoWebhooks, webhook];

      return { secret: demoSecret("whsec_"), webhook };
    }

    case TauriCommand.UPDATE_WEBHOOK: {
      const asked = request.data as UpdateWebhookRequestType;

      demo.demoWebhooks = demo.demoWebhooks.map((webhook) =>
        webhook.id === asked.id
          ? {
              ...webhook,
              url: asked.url ?? webhook.url,
              events: asked.events ?? webhook.events,
              enabled: asked.enabled ?? webhook.enabled,
            }
          : webhook,
      );

      return null;
    }

    case TauriCommand.DELETE_WEBHOOK: {
      const { id } = request.data as WebhookIdRequestType;

      demo.demoWebhooks = demo.demoWebhooks.filter((webhook) => webhook.id !== id);
      demoDeliveries.delete(id);

      return null;
    }

    case TauriCommand.REGENERATE_WEBHOOK_SECRET:
      return { secret: demoSecret("whsec_") };

    case TauriCommand.TEST_WEBHOOK: {
      const { id } = request.data as WebhookIdRequestType;
      const delivery: WebhookDeliveryType = {
        at: iso(now()),
        event: "TEST",
        outcome: WebhookDeliveryOutcome.DELIVERED,
        attempts: 1,
      };

      demoDeliveries.set(id, [delivery, ...(demoDeliveries.get(id) ?? [])]);

      return delivery;
    }

    case TauriCommand.WEBHOOK_DELIVERIES: {
      const { id } = request.params as WebhookIdRequestType;

      return { deliveries: demoDeliveries.get(id) ?? [] };
    }

    default:
      return {};
  }
};

// ! The first visit is over: the demo goes on as usual.
export const demoChoosePassword = (): void => {
  demo.scenario = null;
};

export const demoAuthStatus = (): AuthStatusType => ({
  authorized: scenarioPassword() !== PasswordOrigin.TO_CHOOSE,
  public: true,
  via_header: false,
  header_user: null,
  header_name: null,
  ingress_trust: false,
  permissions: [LocalApiPermission.ADMIN],
  password: { origin: scenarioPassword(), min_chars: 12, file: "choose-password", resets: false },
});

demo.journal = seedJournal();
demo.eventSeq = demo.journal.length + 1;

export const demoStartupProblem = scenarioStartupProblem;

startScenario(farmedCampaign);
