import { activity } from "./activity.svelte";

const ACTIVE_TICK_MS = 1_000;
const HIDDEN_TICK_MS = 30_000;

export const ticker = $state({ now: Date.now() });

let timer: ReturnType<typeof setTimeout>;

const schedule = (delay: number): void => {
  clearTimeout(timer);
  timer = setTimeout(() => {
    ticker.now = Date.now();
    schedule(activity.isActive ? ACTIVE_TICK_MS : HIDDEN_TICK_MS);
  }, delay);
};

// ! A non-component global store: `$effect.root` is the one way to keep this reactive (the clock
// refreshes and switches rate the moment focus/visibility changes) without a component owning it.
$effect.root(() => {
  $effect(() => {
    const delay = activity.isActive ? ACTIVE_TICK_MS : HIDDEN_TICK_MS;

    ticker.now = Date.now();
    schedule(delay);

    return () => clearTimeout(timer);
  });
});
