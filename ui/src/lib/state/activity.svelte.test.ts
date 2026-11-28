import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import {
  ACTIVITY_SLOWDOWN_FACTOR,
  activity,
  onActivityChange,
  scaledInterval,
} from "./activity.svelte";

const setDocumentState = (focused: boolean, visible: boolean): void => {
  document.hasFocus = () => focused;
  Object.defineProperty(document, "visibilityState", {
    value: visible ? "visible" : "hidden",
    configurable: true,
  });
};

describe("activity", () => {
  beforeEach(() => {
    setDocumentState(true, true);
    window.dispatchEvent(new Event("focus"));
  });

  afterEach(() => {
    document.documentElement.removeAttribute("data-activity-idle");
  });

  it("starts active", () => {
    expect(activity.isActive).toBe(true);
  });

  it("goes inactive when the document is hidden, and marks the root", () => {
    setDocumentState(true, false);
    document.dispatchEvent(new Event("visibilitychange"));

    expect(activity.isActive).toBe(false);
    expect(document.documentElement.hasAttribute("data-activity-idle")).toBe(true);
  });

  it("goes inactive when the window blurs", () => {
    setDocumentState(false, true);
    window.dispatchEvent(new Event("blur"));

    expect(activity.isActive).toBe(false);
  });

  it("becomes active again and clears the root attribute", () => {
    setDocumentState(true, false);
    document.dispatchEvent(new Event("visibilitychange"));
    expect(activity.isActive).toBe(false);

    setDocumentState(true, true);
    window.dispatchEvent(new Event("focus"));

    expect(activity.isActive).toBe(true);
    expect(document.documentElement.hasAttribute("data-activity-idle")).toBe(false);
  });

  it("notifies subscribers only on an actual change", () => {
    const listener = vi.fn();
    const unsubscribe = onActivityChange(listener);

    setDocumentState(true, false);
    document.dispatchEvent(new Event("visibilitychange"));
    document.dispatchEvent(new Event("visibilitychange"));

    expect(listener).toHaveBeenCalledTimes(1);
    expect(listener).toHaveBeenCalledWith(false);

    unsubscribe();
    setDocumentState(true, true);
    window.dispatchEvent(new Event("focus"));

    expect(listener).toHaveBeenCalledTimes(1);
  });

  it("scales an interval only while inactive", () => {
    expect(scaledInterval(1_000)).toBe(1_000);

    setDocumentState(true, false);
    document.dispatchEvent(new Event("visibilitychange"));

    expect(scaledInterval(1_000)).toBe(1_000 * ACTIVITY_SLOWDOWN_FACTOR);
  });
});
