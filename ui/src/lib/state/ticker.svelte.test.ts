import { flushSync } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { activity } from "./activity.svelte";

describe("ticker", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    activity.isActive = true;
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  // ! Dynamic, not static: fake timers must already be installed (`beforeEach`) before this
  // module's own top-level `setTimeout` schedule ever starts, so the import itself is the
  // boundary under test.
  it("ticks every second while active, then slows to 30s once hidden", async () => {
    const { ticker } = await import("./ticker.svelte");

    flushSync();

    vi.advanceTimersByTime(1_000);

    const activeTick = ticker.now;

    vi.advanceTimersByTime(1_000);
    expect(ticker.now).toBeGreaterThan(activeTick);

    const beforeHidden = ticker.now;

    activity.isActive = false;
    flushSync();

    // ! Still the 1s-rate's own leftover wait, not yet a full 30s: no new tick.
    vi.advanceTimersByTime(1_000);
    expect(ticker.now).toBe(beforeHidden);

    vi.advanceTimersByTime(29_000);
    expect(ticker.now).toBeGreaterThan(beforeHidden);
  });

  it("refreshes immediately and resumes the fast rate when focus returns", async () => {
    const { ticker } = await import("./ticker.svelte");

    flushSync();
    activity.isActive = false;
    flushSync();

    activity.isActive = true;
    flushSync();

    const resumedAt = ticker.now;

    vi.advanceTimersByTime(1_000);
    expect(ticker.now).toBeGreaterThan(resumedAt);
  });
});
