// Shapes returned by the Rust core (crates/core/src/api.rs). Keep in sync with the serde output.
export interface ProjectSummary {
  root: string;
  name: string;
  eventCount: number;
  chainOk: boolean;
  brokenAt: number | null;
  corruptLines: number;
  openQuestions: number;
}
export interface VersionInfo { version: number; path: string; current: boolean }
export interface FileView {
  path: string;
  content: string;
  version: number;
  currentVersion: number;
  versions: VersionInfo[];
}
export interface EventRecord {
  seq: number; ts: string; type: string; session: string; data: unknown; prev: string; hash: string;
}
export interface EventsView {
  total: number; chainOk: boolean; brokenAt: number | null; corruptLines: number; events: EventRecord[];
}
export interface Question { id: string; text: string; status: string }

// ---- providers and quota (crates/core/src/{providers,quota}.rs) ----
export type ProviderId = "gemini" | "openrouter";
export interface Link { label: string; url: string }
export interface ProviderInfo { kind: ProviderId; name: string; links: Link[]; reportsLimits: boolean }
export interface Limit { label: string; windowSecs: number; requests: number | null; tokens: number | null }
export interface Fact { name: string; value: string }
export interface Retrieved { asOf: string; source: string; facts: Fact[] }
export interface Entered { enteredAt: string; limits: Limit[]; termsNote: string }
export interface WindowStatus {
  label: string; windowSecs: number; requestsUsed: number; requestsLimit: number | null;
  tokensUsed: number; tokensLimit: number | null; fraction: number; state: "ok" | "warn" | "full"; freesAt: number | null;
}
export interface KeyStatus { windows: WindowStatus[]; backoffUntil: number | null; consecutiveRateLimits: number }
export type Decision =
  | { decision: "allow" }
  | { decision: "warn"; warnings: { limit: string; metric: string; used: number; max: number }[] }
  | { decision: "wait"; until: number; why: { kind: "backoff" } | { kind: "exhausted"; limit: string; metric: string; used: number; max: number } }
  | { decision: "stop"; reason: { kind: "killSwitch" } | { kind: "runCap"; cap: number } | { kind: "exceedsLimit"; limit: string; metric: string; max: number } };
export interface KeyRow {
  id: string; provider: ProviderId; providerName: string; label: string; added: string;
  retrieved: Retrieved | null; entered: Entered | null; hasSecret: boolean; links: Link[];
  status: KeyStatus; next: Decision;
}
export interface Connected { key: KeyRow; notes: string[] }
