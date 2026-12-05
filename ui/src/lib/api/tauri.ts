// ! Command names are kept by hand in TauriCommand: a renamed `#[tauri::command]` fails only at run time.

import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";

import type { AvailableUpdateType } from "../bindings/AvailableUpdateType";
import type { CategoryCountType } from "../bindings/CategoryCountType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import type { DesktopEvent } from "../bindings/DesktopEvent";
import type { AppInfoResponseType } from "../bindings/AppInfoResponseType";
import type { AutostartResponseType } from "../bindings/AutostartResponseType";
import type { BurstProgressType } from "../bindings/BurstProgressType";
import type { RefreshResponseType } from "../bindings/RefreshResponseType";
import type { ChannelResponseType } from "../bindings/ChannelResponseType";
import type { ChannelBannersResponseType } from "../bindings/ChannelBannersResponseType";
import type { ChannelsLookupResponseType } from "../bindings/ChannelsLookupResponseType";
import type { CloseAction } from "../bindings/CloseAction";
import type { CommandType } from "../bindings/CommandType";
import type { FollowsResponseType } from "../bindings/FollowsResponseType";
import type { HistoryExportQueryType } from "../bindings/HistoryExportQueryType";
import type { HistoryExportResponseType } from "../bindings/HistoryExportResponseType";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { HistoryResponseType } from "../bindings/HistoryResponseType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { HistoryCurveQueryType } from "../bindings/HistoryCurveQueryType";
import type { HistoryCurveResponseType } from "../bindings/HistoryCurveResponseType";
import type { AccountSettingsPatchType } from "../bindings/AccountSettingsPatchType";
import type { CheckPastedTokenResponseType } from "../bindings/CheckPastedTokenResponseType";
import type { ImportTokensResponseType } from "../bindings/ImportTokensResponseType";
import type { LoginFlowResponseType } from "../bindings/LoginFlowResponseType";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { LogsReportResponseType } from "../bindings/LogsReportResponseType";
import type { BadgesResponseType } from "../bindings/BadgesResponseType";
import type { CatalogResponseType } from "../bindings/CatalogResponseType";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { PredictionExportResponseType } from "../bindings/PredictionExportResponseType";
import type { ProxyTestResponseType } from "../bindings/ProxyTestResponseType";
import type { ProxyTestTarget } from "../bindings/ProxyTestTarget";
import type { RedeemRequestType } from "../bindings/RedeemRequestType";
import type { RedeemResponseType } from "../bindings/RedeemResponseType";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import type { SnapshotResponseType } from "../bindings/SnapshotResponseType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { SpamBalanceResponseType } from "../bindings/SpamBalanceResponseType";
import type { SpamChannelResponseType } from "../bindings/SpamChannelResponseType";
import type { StartupProblemResponseType } from "../bindings/StartupProblemResponseType";
import { toApiError } from "../errors/errors.utils";
import type { TauriCommand, UpdateEvent } from "./api.constants";

export type UnsubscribeType = () => void;

// ! Hand mirrors of `FailedUpdateDto`, `UpdateProgressDto` (src-tauri/src/updates.rs): no bindings there.
export type FailedUpdateType = { version: string };

export type UpdateProgressType = {
  downloaded: number;
  total: number | null;
};

// ! Hand mirror of `commands::ExportCsvResult` (src-tauri/src/commands.rs): no binding there.
export type ExportCsvResultType = {
  path: string;
  counts: CategoryCountType[];
  truncated: boolean;
};

// ! Hand mirror of `commands::ExportPredictionsResult` (src-tauri/src/commands.rs): no binding there.
export type ExportPredictionsResultType = {
  path: string;
  predictions: number;
  truncated: boolean;
};

export type TauriCommandsType = {
  [TauriCommand.SNAPSHOT]: { args: undefined; result: SnapshotResponseType };
  [TauriCommand.COMMAND]: { args: { command: CommandType }; result: null };
  [TauriCommand.REFRESH_BADGES]: { args: undefined; result: RefreshResponseType };
  [TauriCommand.START_LOGIN]: { args: undefined; result: LoginFlowResponseType };
  [TauriCommand.CHECK_PASTED_TOKEN]: {
    args: { token: string };
    result: CheckPastedTokenResponseType;
  };
  [TauriCommand.IMPORT_TOKENS]: {
    args: { tokens: string[]; settings: AccountSettingsPatchType; applyExistingSettings: boolean };
    result: ImportTokensResponseType;
  };
  [TauriCommand.LOOKUP_CHANNEL]: { args: { login: string }; result: ChannelResponseType };
  [TauriCommand.LOOKUP_CHANNELS]: {
    args: { logins: string[] };
    result: ChannelsLookupResponseType;
  };
  [TauriCommand.SEARCH]: { args: { query: string }; result: SearchResponseType };
  [TauriCommand.CHANNEL_BANNERS]: {
    args: { logins: string[] };
    result: ChannelBannersResponseType;
  };
  [TauriCommand.FOLLOWS]: { args: { accountId: string }; result: FollowsResponseType };
  [TauriCommand.SPAM_CHANNEL]: {
    args: { accountId: string; login: string };
    result: SpamChannelResponseType;
  };
  [TauriCommand.SPAM_BALANCE]: {
    args: { accountId: string; login: string };
    result: SpamBalanceResponseType;
  };
  [TauriCommand.REDEEM]: { args: { request: RedeemRequestType }; result: RedeemResponseType };
  [TauriCommand.TEST_NOTIFICATION]: {
    args: { request: NotificationTestRequestType };
    result: NotificationTestType;
  };
  [TauriCommand.TEST_PROXY]: {
    args: { url: string; target: ProxyTestTarget };
    result: ProxyTestResponseType;
  };
  [TauriCommand.HISTORY]: { args: { query: HistoryQueryType }; result: HistoryResponseType };
  [TauriCommand.HISTORY_EXPORT]: {
    args: { query: HistoryExportQueryType };
    result: HistoryExportResponseType;
  };
  [TauriCommand.HISTORY_STATS]: {
    args: { query: HistoryStatsQueryType };
    result: HistoryStatsResponseType;
  };
  [TauriCommand.HISTORY_CURVE]: {
    args: { query: HistoryCurveQueryType };
    result: HistoryCurveResponseType;
  };
  [TauriCommand.PREDICTIONS_EXPORT]: {
    args: { query: PredictionExportQueryType };
    result: PredictionExportResponseType;
  };
  [TauriCommand.BADGES]: { args: undefined; result: BadgesResponseType };
  [TauriCommand.CATALOG]: { args: undefined; result: CatalogResponseType };
  [TauriCommand.LOGS]: { args: { query: LogsQueryType }; result: LogsResponseType };
  [TauriCommand.LOGS_REPORT]: { args: { query: LogsQueryType }; result: LogsReportResponseType };
  [TauriCommand.REQUESTS]: { args: { query: RequestsQueryType }; result: RequestsResponseType };
  [TauriCommand.REQUESTS_REPORT]: {
    args: { query: RequestsQueryType };
    result: LogsReportResponseType;
  };
  [TauriCommand.CLOSE_WINDOW]: { args: { action: CloseAction }; result: null };
  [TauriCommand.APP_INFO]: { args: undefined; result: AppInfoResponseType };
  [TauriCommand.STARTUP_PROBLEM]: { args: undefined; result: StartupProblemResponseType };
  [TauriCommand.QUIT]: { args: undefined; result: null };
  [TauriCommand.OPEN_LOGS_DIRECTORY]: { args: undefined; result: null };
  [TauriCommand.AUTOSTART_STATUS]: { args: undefined; result: AutostartResponseType };
  [TauriCommand.SET_AUTOSTART]: { args: { enabled: boolean }; result: null };
  [TauriCommand.OPEN_DATA_DIRECTORY]: { args: undefined; result: null };
  [TauriCommand.EXPORT_CSV_FILE]: {
    args: { query: HistoryExportQueryType };
    result: ExportCsvResultType | null;
  };
  [TauriCommand.EXPORT_PREDICTIONS_FILE]: {
    args: { query: PredictionExportQueryType };
    result: ExportPredictionsResultType | null;
  };
  [TauriCommand.CHECK_FOR_UPDATE]: { args: undefined; result: AvailableUpdateType | null };
  [TauriCommand.FOUND_UPDATE]: { args: undefined; result: AvailableUpdateType | null };
  [TauriCommand.TAKE_FAILED_UPDATE]: { args: undefined; result: FailedUpdateType | null };
  [TauriCommand.DOWNLOAD_UPDATE]: { args: undefined; result: AvailableUpdateType };
  [TauriCommand.APPLY_UPDATE]: { args: { version: string }; result: null };
  [TauriCommand.OPEN_URL]: { args: { url: string }; result: null };
  [TauriCommand.OPEN_CAMPAIGN_LINK]: {
    args: { accountId: string; campaignId: string };
    result: string;
  };
  [TauriCommand.OPEN_BADGE_LINK]: { args: { badgeKey: string }; result: null };
};

export type ArgumentsType<K extends TauriCommand> = TauriCommandsType[K]["args"] extends undefined
  ? []
  : [TauriCommandsType[K]["args"]];

type DesktopEventsType = {
  [DesktopEvent.SNAPSHOT]: SnapshotType;
  [DesktopEvent.MINER_EVENT]: MinerEventType;
  [DesktopEvent.CLOSE_REQUESTED]: null;
  [DesktopEvent.BURST_PROGRESS]: BurstProgressType;
};

type UpdateEventsType = {
  [UpdateEvent.PROGRESS]: UpdateProgressType;
  [UpdateEvent.AVAILABLE]: AvailableUpdateType;
};

export const isTauri = (): boolean => "__TAURI_INTERNALS__" in window;

// ! Through the bundled API module, never `window`: a script injected into the page cannot reach `invoke`.
export const invoke = async <K extends TauriCommand>(
  command: K,
  ...args: ArgumentsType<K>
): Promise<TauriCommandsType[K]["result"]> => {
  try {
    return await tauriInvoke<TauriCommandsType[K]["result"]>(command, args[0]);
  } catch (e: any) {
    throw toApiError(e);
  }
};

export const listen = <K extends DesktopEvent>(
  event: K,
  handler: (payload: DesktopEventsType[K]) => void,
): Promise<UnsubscribeType> =>
  tauriListen<DesktopEventsType[K]>(event, (message) => handler(message.payload));

export const listenUpdate = <K extends UpdateEvent>(
  event: K,
  handler: (payload: UpdateEventsType[K]) => void,
): Promise<UnsubscribeType> =>
  tauriListen<UpdateEventsType[K]>(event, (message) => handler(message.payload));
