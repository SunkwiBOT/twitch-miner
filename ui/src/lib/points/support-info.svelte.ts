import { revealRow } from "../../components/ui/list-window.svelte";
import { navigateTab, showSearch } from "../state/router";
import { ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab } from "../state/routes.constants";
import { Page } from "../state/state.constants";

// ! What DropsAlerts unlocks, opened from the offer of a free place, for that account.
export const supportInfo = $state<{ accountId: string | null }>({ accountId: null });

export const openSupportInfo = (accountId: string): void => {
  supportInfo.accountId = accountId;
};

export const closeSupportInfo = (): void => {
  supportInfo.accountId = null;
};

// ! The row appears once the page has drawn its list, which only draws the rows near the view:
// the list is asked to bring it there first.
const ROW_WAIT_MS = 3_000;

// ! The account's channel list, at DropsAlerts' row when it holds one.
export const showSupportRow = (accountId: string, login: string): void => {
  closeSupportInfo();
  navigateTab(Page.ACCOUNT_POINTS, ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab.STREAMERS, accountId);
  showSearch("");

  const until = Date.now() + ROW_WAIT_MS;
  const find = (): void => {
    const row = document.querySelector<HTMLElement>(`[data-streamer-row="${CSS.escape(login)}"]`);

    if (row) {
      row.scrollIntoView({ block: "center", behavior: "smooth" });
    } else if (Date.now() < until) {
      revealRow(login);
      requestAnimationFrame(find);
    }
  };

  requestAnimationFrame(find);
};
