import { requestBadgesRefresh } from "../../platform/client";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { refresh, reportFailure } from "../state/session";
import { ToastKind } from "../state/state.constants";
import { toast } from "../state/toasts";
import { strong } from "../text.utils";

const refreshFeed = async (
  request: () => Promise<number>,
  title: () => string,
  description: (args: { count: number; formattedCount: string }) => string,
): Promise<void> => {
  try {
    const count = await request();

    toast(ToastKind.SUCCESS, title(), {
      description: description({ count, formattedCount: strong(number(count)) }),
    });
  } catch (e: unknown) {
    if (!reportFailure(e)) {
      return;
    }
  }

  await refresh();
};

export const refreshBadges = (): Promise<void> =>
  refreshFeed(
    async () => (await requestBadgesRefresh()).count,
    t.badges_refreshed_title,
    t.badges_refreshed,
  );
