import { describe, expect, it } from "vitest";
import { baseName, clock, clockUnix, compactJson, describeDecision, groupFiles, shortHash, splitSeconds, toSeconds, windowText } from "./format";

describe("groupFiles", () => {
  it("puts top-level files first, then folders A-Z, files sorted inside", () => {
    const g = groupFiles(["plan.md", "docs/open-questions.md", "PRD.md", "docs/adr/README.md", "docs/evidence/log.md"]);
    expect(g.map((x) => x.dir)).toEqual(["", "docs", "docs/adr", "docs/evidence"]);
    expect(g[0]!.files.map((f) => f.name)).toEqual(["plan.md", "PRD.md"]);
    expect(g[1]!.files[0]).toEqual({ name: "open-questions.md", path: "docs/open-questions.md" });
  });
  it("handles no files", () => expect(groupFiles([])).toEqual([]));
});

describe("format helpers", () => {
  it("shortHash takes 8 chars", () => expect(shortHash("abcdef0123456789")).toBe("abcdef01"));
  it("clock trims ISO timestamps and leaves odd input alone", () => {
    expect(clock("2026-11-27T05:40:12.123Z")).toBe("2026-11-27 05:40:12");
    expect(clock("x")).toBe("x");
  });
  it("compactJson truncates long values", () => {
    expect(compactJson({ a: 1 })).toBe('{"a":1}');
    expect(compactJson("x".repeat(200), 10)).toHaveLength(10);
    expect(compactJson(undefined)).toBe("");
  });
  it("baseName handles both separators and trailing slashes", () => {
    expect(baseName("C:\\Users\\me\\proj\\")).toBe("proj");
    expect(baseName("/home/me/proj")).toBe("proj");
  });
});

describe("quota display helpers", () => {
  it("converts units both ways", () => {
    expect(toSeconds(2, "minutes")).toBe(120);
    expect(toSeconds(1.5, "hours")).toBe(5400);
    expect(() => toSeconds(1, "weeks")).toThrow();
    expect(() => toSeconds(NaN, "seconds")).toThrow();
    expect(splitSeconds(86400)).toEqual({ value: 1, unit: "days" });
    expect(splitSeconds(5400)).toEqual({ value: 90, unit: "minutes" });
    expect(splitSeconds(45)).toEqual({ value: 45, unit: "seconds" });
    expect(windowText(60)).toBe("1 minute");
    expect(windowText(7200)).toBe("2 hours");
  });
  it("formats unix time as UTC clock", () => expect(clockUnix(3661)).toBe("01:01:01 UTC"));
  it("describes every decision in plain words", () => {
    expect(describeDecision({ decision: "allow" }, 0)).toEqual({ tone: "ok", text: "Ready" });
    expect(describeDecision({ decision: "warn", warnings: [{ limit: "per minute", metric: "requests", used: 8, max: 10 }] }, 0).text).toContain("8 of 10 requests");
    const w = describeDecision({ decision: "wait", until: 160, why: { kind: "exhausted", limit: "per minute", metric: "requests", used: 10, max: 10 } }, 100);
    expect(w.tone).toBe("wait");
    expect(w.text).toContain("60s");
    expect(describeDecision({ decision: "wait", until: 90, why: { kind: "backoff" } }, 100).text).toContain("Waiting 0s");
    expect(describeDecision({ decision: "stop", reason: { kind: "killSwitch" } }, 0).tone).toBe("stop");
    expect(describeDecision({ decision: "stop", reason: { kind: "runCap", cap: 3 } }, 0).text).toContain("cap of 3");
    expect(describeDecision({ decision: "stop", reason: { kind: "exceedsLimit", limit: "x", metric: "tokens", max: 5 } }, 0).text).toContain("larger than");
  });
});
