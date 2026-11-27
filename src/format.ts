// Small pure helpers, unit-tested in format.test.ts.
export interface FileGroup { dir: string; files: { name: string; path: string }[] }

/** Group relative file paths by folder: top-level files first, then folders A-Z. */
export function groupFiles(paths: string[]): FileGroup[] {
  const byDir = new Map<string, FileGroup["files"]>();
  for (const p of paths) {
    const i = p.lastIndexOf("/");
    const dir = i < 0 ? "" : p.slice(0, i);
    const list = byDir.get(dir) ?? [];
    list.push({ name: i < 0 ? p : p.slice(i + 1), path: p });
    byDir.set(dir, list);
  }
  return [...byDir.entries()]
    .sort(([a], [b]) => (a === "" ? -1 : b === "" ? 1 : a.localeCompare(b)))
    .map(([dir, files]) => ({ dir, files: files.sort((x, y) => x.name.localeCompare(y.name)) }));
}

export const shortHash = (h: string): string => h.slice(0, 8);

/** "2026-11-27T05:40:12.123Z" -> "2026-11-27 05:40:12" (UTC, as stored). */
export function clock(ts: string): string {
  const m = /^(\d{4}-\d{2}-\d{2})T(\d{2}:\d{2}:\d{2})/.exec(ts);
  return m ? `${m[1]} ${m[2]}` : ts;
}

export function compactJson(v: unknown, max = 90): string {
  const s = JSON.stringify(v) ?? "";
  return s.length > max ? s.slice(0, max - 1) + "…" : s;
}

/** Join a parent folder and a new project name for display. */
export const baseName = (p: string): string => p.replace(/[\\/]+$/, "").split(/[\\/]/).pop() ?? p;

// ---- quota display helpers ----
import type { Decision } from "./types";

export const UNITS: [string, number][] = [["seconds", 1], ["minutes", 60], ["hours", 3600], ["days", 86400]];

export function toSeconds(value: number, unit: string): number {
  const mult = UNITS.find(([u]) => u === unit)?.[1];
  if (mult === undefined || !Number.isFinite(value)) throw new Error(`bad unit: ${unit}`);
  return Math.round(value * mult);
}

/** Largest unit that divides the window evenly: 3600 -> 1 hour(s). */
export function splitSeconds(secs: number): { value: number; unit: string } {
  for (const [u, m] of [...UNITS].reverse()) if (secs % m === 0) return { value: secs / m, unit: u };
  return { value: secs, unit: "seconds" };
}

export function windowText(secs: number): string {
  const { value, unit } = splitSeconds(secs);
  return value === 1 ? `1 ${unit.replace(/s$/, "")}` : `${value} ${unit}`;
}

/** Unix seconds -> "HH:MM:SS UTC". */
export function clockUnix(t: number): string {
  return new Date(t * 1000).toISOString().slice(11, 19) + " UTC";
}

export type Tone = "ok" | "warn" | "wait" | "stop";
/** What would happen on the next call, in plain words. */
export function describeDecision(d: Decision, now: number): { tone: Tone; text: string } {
  switch (d.decision) {
    case "allow": return { tone: "ok", text: "Ready" };
    case "warn": {
      const w = d.warnings[0]!;
      return { tone: "warn", text: `Near a limit: ${w.used} of ${w.max} ${w.metric} (${w.limit})` };
    }
    case "wait": {
      const secs = Math.max(0, d.until - now);
      const why = d.why.kind === "backoff" ? "the provider asked us to slow down" : `${d.why.limit} is full (${d.why.used} of ${d.why.max} ${d.why.metric})`;
      return { tone: "wait", text: `Waiting ${secs}s, until ${clockUnix(d.until)}: ${why}` };
    }
    case "stop":
      return { tone: "stop", text: d.reason.kind === "killSwitch" ? "Stopped by the kill switch"
        : d.reason.kind === "runCap" ? `Stopped: this run reached its cap of ${d.reason.cap} requests`
        : `Stopped: one request is larger than the ${d.reason.limit} limit of ${d.reason.max} ${d.reason.metric}` };
  }
}
