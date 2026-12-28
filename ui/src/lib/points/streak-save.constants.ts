import { StreakSave } from "../bindings/StreakSave";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";

// ! Each a sentence of its own: the « Streak at risk » badge's hint and the journal's reason.
export const STREAK_SAVE_TEXTS: Record<StreakSave, () => string> = {
  [StreakSave.CLIP]: () => t.streak_save_clip(),
  [StreakSave.REPLAY]: () => t.streak_save_replay(),
  [StreakSave.OFF]: () => t.streak_save_off({ option: strong(t.streamer_save_streak()) }),
  [StreakSave.TOO_SHORT]: () => t.streak_save_too_short(),
  [StreakSave.EXCLUDED]: () => t.streak_save_excluded(),
  [StreakSave.WAITING_PLACE]: () => t.streak_save_waiting(),
  [StreakSave.NO_PLACE]: () => t.streak_save_no_place(),
  [StreakSave.NO_RECORDING]: () => t.streak_save_no_recording(),
  [StreakSave.REPLAY_TOO_SHORT]: () => t.streak_save_replay_too_short(),
  [StreakSave.SUBSCRIBERS_ONLY]: () => t.streak_save_subscribers_only(),
  [StreakSave.NO_TIME]: () => t.streak_save_no_time(),
  [StreakSave.STILL_MISSED]: () => t.streak_save_still_missed(),
  [StreakSave.UNREACHABLE]: () => t.streak_save_unreachable(),
};
