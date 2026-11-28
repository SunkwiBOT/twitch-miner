import { beforeAll, describe, expect, it } from "vitest";

import { Language } from "../i18n/i18n.constants";
import { locale, prepareLanguage } from "../i18n/i18n.svelte";
import { relativeTime } from "./time.utils";

const NOW = Date.parse("2026-01-01T12:00:00.000Z");

const isoAfter = (ms: number): string => new Date(NOW + ms).toISOString();

describe("relativeTime", () => {
  beforeAll(async () => {
    // ! Minutes/hours/days still go through `t.*`: load the chunks those strings live in.
    locale.current = Language.EN;
    await prepareLanguage();
    locale.current = Language.FR;
    await prepareLanguage();
  });

  it("returns an empty string without a timestamp", () => {
    expect(relativeTime(undefined, NOW)).toBe("");
  });

  it("counts seconds under a minute, in English", () => {
    locale.current = Language.EN;

    expect(relativeTime(isoAfter(-1_000), NOW)).toBe("1s ago");
    expect(relativeTime(isoAfter(-12_000), NOW)).toBe("12s ago");
    expect(relativeTime(isoAfter(-400), NOW)).toBe("0s ago");
  });

  it("formats a future timestamp in seconds", () => {
    locale.current = Language.EN;

    expect(relativeTime(isoAfter(5_000), NOW)).toBe("in 5s");
  });

  it("switches to the existing minute/hour/day strings past a minute, unchanged", () => {
    locale.current = Language.EN;

    expect(relativeTime(isoAfter(-60_000), NOW)).toBe("1 min ago");
    expect(relativeTime(isoAfter(-125_000), NOW)).toBe("2 min ago");
    expect(relativeTime(isoAfter(-2 * 3_600_000), NOW)).toBe("2 h ago");
    expect(relativeTime(isoAfter(-3 * 86_400_000), NOW)).toBe("3 d ago");
    expect(relativeTime(isoAfter(125_000), NOW)).toBe("in 2 min");
  });

  it("counts seconds for every resolved locale (French shown), translated and signed naturally", () => {
    locale.current = Language.FR;

    expect(relativeTime(isoAfter(-3_000), NOW)).toBe("il y a 3 s");
    expect(relativeTime(isoAfter(5_000), NOW)).toBe("dans 5 s");
    expect(relativeTime(isoAfter(-125_000), NOW)).toBe("il y a 2 min");
  });
});
