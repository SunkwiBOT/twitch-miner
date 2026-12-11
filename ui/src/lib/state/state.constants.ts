import { AutoLock } from "../bindings/AutoLock";
import { IconName } from "../icons.constants";

export enum Page {
  HOME = "HOME",
  CATALOGUE = "CATALOGUE",
  BADGES = "BADGES",
  HISTORY = "HISTORY",
  STATS = "STATS",
  STATS_STREAMER = "STATS_STREAMER",
  LOGS = "LOGS",
  SETTINGS = "SETTINGS",
  ACCOUNT = "ACCOUNT",
  ACCOUNT_DROPS = "ACCOUNT_DROPS",
  ACCOUNT_POINTS = "ACCOUNT_POINTS",
  ACCOUNT_SPAM = "ACCOUNT_SPAM",
  ACCOUNT_INVENTORY = "ACCOUNT_INVENTORY",
  ACCOUNT_BADGES = "ACCOUNT_BADGES",
  ACCOUNT_HISTORY = "ACCOUNT_HISTORY",
  ACCOUNT_SETTINGS = "ACCOUNT_SETTINGS",
}

export const ACCOUNT_PAGES: ReadonlySet<Page> = new Set([
  Page.ACCOUNT,
  Page.ACCOUNT_DROPS,
  Page.ACCOUNT_POINTS,
  Page.ACCOUNT_SPAM,
  Page.ACCOUNT_INVENTORY,
  Page.ACCOUNT_BADGES,
  Page.ACCOUNT_HISTORY,
  Page.ACCOUNT_SETTINGS,
]);

export const BETA_PAGES: ReadonlySet<Page> = new Set([
  Page.BADGES,
  Page.ACCOUNT_BADGES,
  Page.STATS,
  Page.STATS_STREAMER,
]);

export const PAGE_ICONS: Record<Page, IconName> = {
  [Page.HOME]: IconName.HOME,
  [Page.CATALOGUE]: IconName.GIFT,
  [Page.BADGES]: IconName.AWARD,
  [Page.HISTORY]: IconName.HISTORY,
  [Page.STATS]: IconName.CHART,
  [Page.STATS_STREAMER]: IconName.CHART,
  [Page.LOGS]: IconName.FILE,
  [Page.SETTINGS]: IconName.SETTINGS,
  [Page.ACCOUNT]: IconName.DASHBOARD,
  [Page.ACCOUNT_DROPS]: IconName.GIFT,
  [Page.ACCOUNT_POINTS]: IconName.CHANNEL_POINTS,
  [Page.ACCOUNT_SPAM]: IconName.ZAP,
  [Page.ACCOUNT_INVENTORY]: IconName.PACKAGE,
  [Page.ACCOUNT_BADGES]: IconName.AWARD,
  [Page.ACCOUNT_HISTORY]: IconName.HISTORY,
  [Page.ACCOUNT_SETTINGS]: IconName.SETTINGS,
};

export const PAGE_PATHS: Record<Page, string> = {
  [Page.HOME]: "/",
  [Page.CATALOGUE]: "/catalogue",
  [Page.BADGES]: "/badges",
  [Page.HISTORY]: "/history",
  [Page.STATS]: "/stats",
  [Page.STATS_STREAMER]: "/stats/streamer",
  [Page.LOGS]: "/logs",
  [Page.SETTINGS]: "/settings",
  [Page.ACCOUNT]: "",
  [Page.ACCOUNT_DROPS]: "/drops",
  [Page.ACCOUNT_POINTS]: "/points",
  [Page.ACCOUNT_SPAM]: "/spam-points",
  [Page.ACCOUNT_INVENTORY]: "/inventory",
  [Page.ACCOUNT_BADGES]: "/badges",
  [Page.ACCOUNT_HISTORY]: "/history",
  [Page.ACCOUNT_SETTINGS]: "/settings",
};

export const ACCOUNT_PATH = "/account";

export const TAB_SEPARATOR = "+";

export enum HistoryMode {
  PUSH = "PUSH",
  REPLACE = "REPLACE",
}

export enum MouseButton {
  PRIMARY = 0,
  BACK = 3,
  FORWARD = 4,
}

export enum AccountField {
  MODE = "MODE",
  SLOTS = "SLOTS",
  PROXY = "PROXY",
  AUTO_CLAIM = "AUTO_CLAIM",
  SKIP_UNFINISHABLE = "SKIP_UNFINISHABLE",
  MINE_POINTS = "MINE_POINTS",
  POINTS_FOLLOWED_ONLY = "POINTS_FOLLOWED_ONLY",
  STREAMERS_FIRST = "STREAMERS_FIRST",
  SCOPE = "SCOPE",
  MINING_ORDER = "MINING_ORDER",
  REWARD_PRIORITY = "REWARD_PRIORITY",
  LINKED_FIRST = "LINKED_FIRST",
  ORDER = "ORDER",
  BADGE_SCOPE = "BADGE_SCOPE",
  BADGE_LINKED_FIRST = "BADGE_LINKED_FIRST",
  BADGE_ORDER = "BADGE_ORDER",
  SELECTION_ONLY = "SELECTION_ONLY",
  BADGE_SELECTION_ONLY = "BADGE_SELECTION_ONLY",
  BADGE_EVOLUTIONS = "BADGE_EVOLUTIONS",
  STREAK_PRIORITY = "STREAK_PRIORITY",
  SUBSCRIBER_PRIORITY = "SUBSCRIBER_PRIORITY",
  SKIP_DROPS_STREAMS = "SKIP_DROPS_STREAMS",
  PREDICTION_HISTORY = "PREDICTION_HISTORY",
  STREAMER_DEFAULTS = "STREAMER_DEFAULTS",
}

export enum ChangeKind {
  SETTINGS = "SETTINGS",
  STREAMER_ADDED = "STREAMER_ADDED",
  STREAMER_EDITED = "STREAMER_EDITED",
  STREAMER_REMOVED = "STREAMER_REMOVED",
  STREAMER_MOVED = "STREAMER_MOVED",
  STREAMER_ENABLED = "STREAMER_ENABLED",
  STREAMER_DISABLED = "STREAMER_DISABLED",
  STREAMERS_EDITED = "STREAMERS_EDITED",
  STREAMERS_IMPORTED = "STREAMERS_IMPORTED",
  STREAMER_DEFAULTS = "STREAMER_DEFAULTS",
  COPIED_DROPS = "COPIED_DROPS",
  COPIED_POINTS = "COPIED_POINTS",
  CAMPAIGN_MOVED = "CAMPAIGN_MOVED",
  ORDER_RESET = "ORDER_RESET",
  IGNORED = "IGNORED",
  UNIGNORED = "UNIGNORED",
  SELECTED = "SELECTED",
  UNSELECTED = "UNSELECTED",
  PRIORITIZED = "PRIORITIZED",
}

export enum ToastKind {
  INFO = "INFO",
  SUCCESS = "SUCCESS",
  ERROR = "ERROR",
}

export const TOAST_DURATION_MS: Record<ToastKind, number> = {
  [ToastKind.INFO]: 4_000,
  [ToastKind.SUCCESS]: 4_000,
  [ToastKind.ERROR]: 8_000,
};

export const TOAST_ACTION_DURATION_MS = 15_000;

export const RELOAD_WAIT_MS = 2_000;

export const LINK_TOAST_KEY = "link-opened";

export const LOCK_WARNING_TOAST_KEY = "lock-warning";

export const BULK_TOAST_KEY = "bulk-offer";

export const LIVE_EVENTS_MAX = 200;

export const SETTINGS_SAVE_DELAY_MS = 400;
export const SETTINGS_SETTLE_MS = 2_000;

export const AUTO_LOCK_MINUTES: Record<AutoLock, number | null> = {
  [AutoLock.NEVER]: null,
  [AutoLock.MINUTES1]: 1,
  [AutoLock.MINUTES5]: 5,
  [AutoLock.MINUTES10]: 10,
  [AutoLock.MINUTES15]: 15,
  [AutoLock.MINUTES30]: 30,
};

export const ACTIVITY_REPORT_GAP_MS = 30_000;

export const LOCK_CHECK_DELAY_MS = 2_000;

export const LOCK_CHECK_TIMEOUT_MS = 5_000;

// ! An upper bound only: `warningLeadMs` clamps it to half the active
// auto-lock duration, so a short one still gets a warning before it fires.
export const LOCK_WARNING_LEAD_MS = 60_000;

// ! Tailwind's `md`: the sidebar and the phone drawer switch where the `max-md:` rules do.
export const WIDE_LAYOUT_QUERY = "min-width: 48rem";

// ! The banner's marquee stops moving under this; a `MediaQuery` keeps it live if the OS setting
// changes mid-session, unlike reading `matchMedia(...).matches` once.
export const REDUCED_MOTION_QUERY = "prefers-reduced-motion: reduce";
