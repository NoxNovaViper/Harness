# SmartAi (code + requirements)

## What is built (slice H-01)
| Part | Where | State |
|---|---|---|
| Core (projects, append-only memory, event log, checkpoints, window API, secrets, provider keys, Quota Guard) | `crates/core` (Rust) | 28 tests pass on Linux |
| Adapters (HTTPS client, Windows Credential Manager) | `crates/platform` (Rust) | HTTPS client: 3 tests against a local server. Credential Manager: test runs only on Windows CI |
| Window UI (projects, memory and versions, event log, open questions, **Provider keys screen**) | `src/` (React + Vite) | typechecked, 9 tests, bundles; used in a browser with sample data |
| Desktop shell | `src-tauri/` (Tauri 2) | written, **not compiled yet** |
| Windows installer | `.github/workflows/build.yml` | written, **not run yet** |

The window can create and view projects and manage provider keys. It cannot edit memory or run an AI yet (later slices).

## Provider keys (slice H-02)
Open **Provider keys** from the start screen or a project's top bar. "Test and save" makes one test call to the provider (Gemini or OpenRouter); only if it works is the key saved, in Windows Credential Manager. A rejected key shows the error and saves nothing. Limits are never assumed: you copy them from the provider's official pages into "Entered by you", and anything the provider's API reports is shown separately as "Reported by the provider". The meters, warnings, rate-limit back-off and the **Stop all AI calls** switch work from those numbers.
**Please try with a real free key.** No real key has been used in testing; the first real run may show a problem (the Gemini header form and both providers' real answers are unverified). Decisions waiting for you: `docs/drafts/h02-decision-requests.md`.

## Get the .exe (no local toolchain needed)
1. Put this folder in a GitHub repository (private is fine) and push.
2. Open the repo's **Actions** tab. The `build` workflow runs the core tests on Linux and Windows, the UI tests, then builds the installer.
3. When it is green, download `SmartAi-windows-installer` from the run's **Artifacts** and run the `.exe` (per-user install, no admin needed; Windows may show a "unknown publisher" warning because there is no code signing).
If the workflow fails, send me the log of the failing step; the Tauri layer has never been compiled, so a first-run fix is likely.

## Run locally
Core tests (needs Rust from rustup.rs; on Windows also the MSVC C++ build tools):
```
cargo test            # core + platform (on Windows this also tests Credential Manager)
cargo run -p smartai-core --bin smartai-cli -- init C:\\Users\\you\\my-project "My Project"
cargo run -p smartai-core --bin smartai-cli -- status C:\\Users\\you\\my-project
```
UI in a browser with sample data (needs Node 22): `npm install`, `npm run dev`, open http://localhost:1420. Tests: `npm test`.
The real window on Windows (needs Rust, MSVC build tools, Node, and WebView2, which Windows 11 includes): `npm install`, then `npm run tauri dev` or `npm run tauri build`.

Known limits: symlinks inside a project are not checked for escape; one writer per project (no file locking yet); a crash can leave a stray `*.tmp` file next to the target (never read, safe to delete); the redactor only catches key-shaped strings (the real secret store is slice H-02); event log and checkpoints are never trimmed (OQ-19); no code signing.

---

# SmartAi: PRD pack (v04, 2026-11-27)

Requirements for a Windows 11 desktop **harness** (`.exe`) with a pluggable AI (free-tier cloud keys or local micro model, per project), preserved project memory, and recursive self-improvement using **Self-Improvement Memory (SIM)**. Free and open source.

Status: **Proposed.** Nothing is built. Every Human Decision is `Pending`.

## Files
| File | Purpose |
|---|---|
| `PRD.md` | What the product must do: FR, NFR, BR, AC, flows, open questions (OQ-01 to OQ-28). |
| `architecture.md` | Proposed structure: modules, ASRs, constraints, open items. |
| `AGENTS.md` | Rules for AI agents building it (never record Human Decisions, Protected Core, no guessing). |
| `docs/adr/ADR-001..010` | Decisions and options, all Proposed. ADR-005 is the owner's chosen direction awaiting ratification. |
| `plan.md`, `plans/plan-v01.md` | Slice plan H-01 to H-12. Every future version is kept in `plans/`. |
| `docs/interview/interview-log.md` | Your answers, verbatim, plus the decisions taken from them. |
| `docs/interview/sources.md` | Papers and sources behind SIM, and why SIMA 2 and Genie are excluded. |
| `docs/evidence/workflow-evidence-log.md` | Evidence log, one row per slice. |
| `docs/shortlist.md` | Tiered feature shortlist (in v1, roadmap, later, out) with reasons. |
| `docs/history/` | PRD, architecture and AGENTS v01, kept. |
| `docs/sim-schema.md`, `docs/sim-loop-diagram.png` | The SIM record schema and loop, from your reference. |
| `STATUS.txt` | One-line status. |

## What was decided by you
Windows 11 only for v1; private (not for public release); free models, keys and tiers only (no spending); one AI at a time; ask before every risky action; lessons shared across projects (Global SIM); free key or local model, switchable per project, with fallback on quota exhaustion; SIM-style recursive self-improvement; sandbox, auto-apply, automatic rollback, review afterwards; three quality goals (late requirement gaps, rework loops, quota efficiency) ranked later; public release.

## What to answer next
0. **OQ-32**: model-switch checks need a small fixed set of your own past tasks with automatic checks (a Replay Set). OK?
0. **OQ-11**: the paper puts the whole SIM in every prompt; free tiers may not fit that. Summarise the oldest entries once it gets big?
1. **OQ-29**: reflection after every prompt about doubles free-tier requests. Every prompt, only at task end, or skip trivial ones?
2. **OQ-31**: about 100 MB of RAM is too small for a useful local model. Keep it as a very weak fallback, raise the cap, or use it for trivial steps only?
3. **OQ-30**: how you review reflection's memory changes (a list with undo).
4. Confirm the proposals: Tauri 2 (ADR-006), the tool set (ADR-011), llama.cpp, no signing or telemetry, "private means no open-source licence".

## Using it with an AI agent
Put this pack at the repo root. Tell the agent: "Read AGENTS.md first, then PRD.md, architecture.md and the ADRs. Work only on the current slice in plan.md. Do not decide anything listed in AGENTS.md section 6; ask."

## Caveats
- The SIM design comes from abstract-level reading of the paper. Read the full paper (arXiv 2611.18856) before accepting ADR-004; v02 used a detailed summary.
- Requirements marked `[PROPOSED]` were drafted by the AI interviewer, not chosen by you. Correct anything that is wrong.
