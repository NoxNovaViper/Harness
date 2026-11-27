// The only file that talks to Rust. Inside the Tauri window it calls the commands in
// src-tauri/src/main.rs. In a plain browser (npm run dev) it uses a small in-memory sample project,
// so the screens can be tried without building the app.
import type { Connected, EventsView, FileView, KeyRow, Limit, ProjectSummary, ProviderId, ProviderInfo, Question } from "./types";

const inTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface Backend {
  pickFolder(title: string): Promise<string | null>;
  createProject(root: string, name: string): Promise<ProjectSummary>;
  openProject(root: string): Promise<ProjectSummary>;
  listFiles(root: string): Promise<string[]>;
  readFile(root: string, rel: string, version?: number): Promise<FileView>;
  listEvents(root: string, limit: number): Promise<EventsView>;
  listQuestions(root: string): Promise<Question[]>;
  providerCatalog(): Promise<ProviderInfo[]>;
  listKeys(): Promise<KeyRow[]>;
  connectKey(provider: ProviderId, label: string, key: string): Promise<Connected>;
  removeKey(id: string): Promise<void>;
  setLimits(id: string, limits: Limit[], termsNote: string): Promise<KeyRow>;
  getKillSwitch(): Promise<boolean>;
  setKillSwitch(on: boolean): Promise<boolean>;
}

const tauriBackend: Backend = {
  async pickFolder(title) {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ directory: true, multiple: false, title });
    return typeof r === "string" ? r : null;
  },
  async createProject(root, name) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("create_project", { root, name });
  },
  async openProject(root) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("open_project", { root });
  },
  async listFiles(root) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("list_files", { root });
  },
  async readFile(root, rel, version) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("read_file", { root, rel, version: version ?? null });
  },
  async listEvents(root, limit) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("list_events", { root, limit });
  },
  async listQuestions(root) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("list_questions", { root });
  },
  async providerCatalog() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("providers_catalog");
  },
  async listKeys() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("keys_list");
  },
  async connectKey(provider, label, key) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("key_connect", { provider, label, key });
  },
  async removeKey(id) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("key_remove", { id });
  },
  async setLimits(id, limits, termsNote) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("key_set_limits", { id, limits, termsNote });
  },
  async getKillSwitch() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("kill_switch_get");
  },
  async setKillSwitch(on) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("kill_switch_set", { on });
  },
};

// ---- browser preview only ----
const SAMPLE_FILES: Record<string, string[]> = {
  "PRD.md": ["# PRD: Sample\n\nStatus: Proposed.\n\n(none yet)\n", "# PRD: Sample\n\nStatus: Proposed.\n\n## Requirements\n\nFR-01 Open a project.\n"],
  "plan.md": ["# plan.md: Sample\n\nPlan version: v1\n"],
  "STATUS.txt": ["STATUS: Sample created. Human decision: Pending.\n"],
  "docs/open-questions.md": ["# Open questions\n\n| ID | Question | Status |\n|---|---|---|\n| OQ-01 | Which shell? | Open |\n"],
};
const mockEvents = (): EventsView["events"] =>
  ["project.created", "oq.added", "session.start", "step", "step"].map((type, i) => ({
    seq: 5 - i, ts: `2026-11-27T05:4${i}:00.000Z`, type, session: i < 2 ? "project" : "s1",
    data: { sample: true }, prev: "0".repeat(64), hash: (i + 1).toString(16).repeat(64).slice(0, 64),
  }));
const stub = async (): Promise<never> => { throw new Error("preview stub"); };
const browserBackend: Backend = {
  providerCatalog: stub, listKeys: stub, connectKey: stub, removeKey: stub, setLimits: stub, getKillSwitch: stub, setKillSwitch: stub,
  pickFolder: async () => "C:\\sample\\project",
  createProject: async () => browserBackend.openProject(""),
  openProject: async (root) => ({ root: root || "C:\\sample\\project", name: "Sample (browser preview)", eventCount: 5, chainOk: true, brokenAt: null, corruptLines: 0, openQuestions: 1 }),
  listFiles: async () => Object.keys(SAMPLE_FILES).sort(),
  async readFile(_r, rel, version) {
    const all = SAMPLE_FILES[rel];
    if (!all) throw new Error(`no such file: ${rel}`);
    const cur = all.length, v = version ?? cur;
    if (v < 1 || v > cur) throw new Error(`no version ${v} of ${rel}`);
    return {
      path: rel, content: all[v - 1]!, version: v, currentVersion: cur,
      versions: all.map((_, i) => ({ version: i + 1, path: i + 1 === cur ? rel : `docs/history/${rel}-v${i + 1}`, current: i + 1 === cur })),
    };
  },
  listEvents: async (_r, limit) => ({ total: 5, chainOk: true, brokenAt: null, corruptLines: 0, events: mockEvents().slice(0, limit) }),
  listQuestions: async () => [{ id: "OQ-01", text: "Which shell?", status: "Open" }],
};

// Browser preview of the key screens: an in-memory fake. The key "bad" is rejected so the error path can be seen.
const CATALOG: ProviderInfo[] = [
  { kind: "gemini", name: "Google Gemini", reportsLimits: false, links: [
    { label: "Rate limits", url: "https://ai.google.dev/gemini-api/docs/rate-limits" }, { label: "Terms of service", url: "https://ai.google.dev/gemini-api/terms" }] },
  { kind: "openrouter", name: "OpenRouter", reportsLimits: true, links: [
    { label: "Limits", url: "https://openrouter.ai/docs/use-cases/limits" }, { label: "Data and privacy", url: "https://openrouter.ai/docs/guides/privacy" },
    { label: "Terms of service", url: "https://openrouter.ai/terms" }, { label: "Privacy policy", url: "https://openrouter.ai/privacy" }] },
];
const nowS = () => Math.floor(Date.now() / 1000);
let kill = false;
const rows: KeyRow[] = [];
const statusFor = (limits: Limit[], used: number): KeyRow["status"] => ({
  consecutiveRateLimits: 0, backoffUntil: null,
  windows: limits.map((l) => {
    const f = l.requests ? used / l.requests : 0;
    return { label: l.label, windowSecs: l.windowSecs, requestsUsed: used, requestsLimit: l.requests, tokensUsed: 0, tokensLimit: l.tokens, fraction: f, state: f >= 1 ? "full" : f >= 0.8 ? "warn" : "ok", freesAt: nowS() + 30 };
  }),
});
const refresh = (r: KeyRow): KeyRow => {
  const limits = r.entered?.limits ?? [];
  r.status = statusFor(limits, 8);
  const w = r.status.windows[0];
  r.next = kill ? { decision: "stop", reason: { kind: "killSwitch" } }
    : w && w.state === "warn" ? { decision: "warn", warnings: [{ limit: w.label, metric: "requests", used: w.requestsUsed + 1, max: w.requestsLimit ?? 0 }] } : { decision: "allow" };
  return r;
};
Object.assign(browserBackend, {
  providerCatalog: async () => CATALOG,
  listKeys: async () => rows.map(refresh),
  async connectKey(provider: ProviderId, label: string, key: string): Promise<Connected> {
    if (key.trim() === "bad") throw "Key rejected: Google Gemini said HTTP 400 (API key not valid). Nothing was saved.";
    const info = CATALOG.find((c) => c.kind === provider)!;
    const row: KeyRow = { id: `k${rows.length + 1}`, provider, providerName: info.name, label: label || `${info.name} key`, added: new Date().toISOString().slice(0, 19) + "Z",
      retrieved: provider === "openrouter" ? { asOf: new Date().toISOString().slice(0, 19) + "Z", source: "OpenRouter GET /api/v1/key", facts: [{ name: "is_free_tier", value: "true" }, { name: "free_model_daily_requests.limit", value: "50" }] } : null,
      entered: null, hasSecret: true, links: info.links, status: { windows: [], backoffUntil: null, consecutiveRateLimits: 0 }, next: { decision: "allow" } };
    rows.push(row);
    return { key: refresh(row), notes: [] };
  },
  async removeKey(id: string) { const i = rows.findIndex((r) => r.id === id); if (i >= 0) rows.splice(i, 1); },
  async setLimits(id: string, limits: Limit[], termsNote: string) {
    const r = rows.find((x) => x.id === id)!;
    r.entered = { enteredAt: new Date().toISOString().slice(0, 19) + "Z", limits, termsNote };
    return refresh(r);
  },
  getKillSwitch: async () => kill,
  setKillSwitch: async (on: boolean) => { kill = on; return kill; },
});

export const backend: Backend = inTauri() ? tauriBackend : browserBackend;
export const isPreview = !inTauri();
