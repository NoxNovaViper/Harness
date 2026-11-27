# plan.md: Harness build plan

| Field | Value |
|---|---|
| **Plan version** | v07. Earlier versions in `plans/` |
| **Date** | 2026-11-27 |
| **Context to load** | `PRD.md`, `architecture.md`, `AGENTS.md`, `docs/adr/ADR-001..010`, `docs/shortlist.md`, `docs/interview/interview-log.md` |

## 1. Objective
Deliver a Windows 11 `.exe` harness: free-tier keys or a local micro model per project; one AI at a time; preserved project memory with event log and checkpoints; Risk Gate and Safe Trash; free-tier Quota Guard with fallback; and a SIM self-improvement loop with a skeptical Evaluator and a Global SIM.

## 1.1 Build status (v07)
| Slice | Status |
|---|---|
| H-01 | **Core done and tested in Rust; window code written, not yet built.** Core: `crates/core` (FR-02, 09, 10, 11, 13; AC-09-01, AC-10-01, AC-13-01). Window (FR-01): React UI in `src/` (typechecked, tested, bundled; viewed in a browser with sample data) and a thin Tauri 2 layer in `src-tauri/` that has **not been compiled yet**: the Linux build container cannot build Tauri. The GitHub Actions workflow `.github/workflows/build.yml` builds and tests it on Windows. FR-01 stays open until that workflow passes and the installer is run on the owner's PC. Human decision: Pending. |
| H-02 | **Built in Rust and React; core and UI tested on Linux; real adapters partly verified; not tried with a real key.** Secret store interface plus Windows Credential Manager adapter (compiled and tested only on Windows CI), Gemini and OpenRouter key connect with a live test call, limits shown as "reported by provider" or "entered by you" (nothing hard-coded, OQ-26), Quota Guard basics (rolling windows, warn, wait, back-off, run cap, kill switch). Covers FR-03, 06, 07 and the basic part of FR-21 (AC-03-01, AC-03-02, AC-21-01 as tests). **Not done:** loop and runaway-step detection (needs the runtime, H-04); the real Gemini and OpenRouter calls have never been run. Needs owner decisions: `docs/drafts/h02-decision-requests.md`. Human decision: Pending. |
| H-03 to H-12 | Not started |

## 2. Blocking decisions (v03)
Resolved by the owner or by reference in v03: OQ-02, 04 to 07, 20, 23, 25, 27, 28. Still blocking:
| Needed by | Decision | PRD |
|---|---|---|
| H-02 | Confirm Tauri 2 (ADR-006); Windows sandbox mechanism verified against Codex CLI | OQ-04, ADR-011 |
| H-03 | Micro-model size cap feasibility | OQ-31 |
| H-06 | Reflection frequency and quota cost | OQ-29 |
| H-07 | Reflection review UI | OQ-30 |
| H-08 | Rollback signals and thresholds | OQ-10 |

## 3. Slices
| Slice | Scope | Requirements | Acceptance | Depends on |
|---|---|---|---|---|
| H-01 | Skeleton, installer, Projects, append-only Project Memory, Event Log, Checkpoints | FR-01, 02, 09, 10, 11, 13 | AC-09-01, AC-10-01, AC-13-01 | OQ-04 |
| H-02 | Secret store, free-tier cloud Provider connect, Quota Guard basics, limits/terms display | FR-03, 06, 07, 21 | AC-03-01, AC-03-02, AC-21-01 | H-01, OQ-05 |
| H-03 | Local micro model; per-Project Provider; Fallback Chain | FR-04, 05, 22 | AC-04-01, AC-05-01, AC-22-01 | H-02, OQ-06 |
| H-04 | Harness runtime v0 (one AI at a time), Revisions, sandbox and policy engine, Risk Gate, Safe Trash | FR-08, 12, 17, 18, 19, 20 | AC-08-01, AC-19-01, AC-20-01 | H-03, OQ-07, OQ-27 |
| H-05 | Artifacts and Handoffs; trace viewer, Revision diff, quota dashboard | FR-14, 23 | AC-14-01 | H-04 |
| H-06 | Reflection session (read-only), automatic signals, metrics; optional practice suite deferred | FR-24, 25, 33 | AC-24-01, AC-33-01 | H-05, OQ-08 |
| H-07 | SIM store, Global SIM, Proposer | FR-26, 28, 29 | AC-26-01, AC-28-01, AC-28-02, AC-29-01, AC-29-02 | H-06, OQ-23 |
| H-08 | Selector, Sandbox trial, auto-apply, Rollback, quota-aware scheduling | FR-27, 30, 34 | AC-30-01, AC-30-02, AC-34-01, AC-BR10-01 | H-07, OQ-10, OQ-24 |
| H-09 | Review Queue and Human Decision recording | FR-31 | AC-31-01, AC-31-02 | H-08 |
| H-10 | Continual mode: compare against the Seed on a model switch | FR-32 | AC-32-01 | H-09 |
| H-11 | Traceability Matrix; requirements interview | FR-15, 16 | AC-15-01 | H-05, OQ-01 |
| H-12 | Export/import, hardening, Protected Core and no-spend audit | FR-35; NFR-03, 04, 09 | AC-BR03-01, AC-NFR09-01 | H-10 |

## 3.1 Risk order
Highest first: H-08 (self-modification safety), H-06 (Evaluator and benchmarks), H-04 (Risk Gate and sandbox). Write the Protected Core and Risk Gate tests in H-04 so later slices cannot weaken them.

## 4. Per-slice workflow
1. Re-read the slice's FR, BR, AC and open items.
2. Design EP/BVA checks.
3. Smallest change; mark gaps `TODO(OQ-xx)`.
4. Run all tests (regression gate); never weaken a test to pass.
5. Update `plan.md` (new version, old kept), the evidence row, and state reliance on any Proposed ADR.
6. Leave **Human decision = Pending**.

## 5. Risks
| ID | Risk | Mitigation |
|---|---|---|
| R-01 | Self-edit weakens a safety mechanism | Protected Core (BR-03) plus tests |
| R-02 | Proposer overfits the Evolve Set | Evolve-only feedback; Held-out Set (BR-10) |
| R-03 | Key leakage, including into model context | ADR-003; leak test |
| R-04 | Free-tier quota too small for useful optimization rounds | FR-34 small defaults; local micro model; OQ-24 |
| R-05 | An inherited harness is worse on a new model | BR-15: compare against the Seed |
| R-06 | A bad lesson spreads across projects via the Global SIM | BR-12; Rollback; Review Queue; OQ-23 |
| R-07 | Free-tier data-use terms expose private project content | FR-07 shows terms; BR-09, BR-17; owner decides per Project |
| R-08 | A judge model for scoring eats quota | OQ-08: prefer test-based scorers where possible |
| R-09 | Local micro models too weak for the Optimizer | OQ-14, OQ-17 |
