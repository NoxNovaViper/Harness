# architecture.md (Proposed)

| Field | Value |
|---|---|
| **Version** | v03 for **SmartAi** (older in `docs/history/`), 2026-11-27. v03 changes: Reflection after each prompt or task (PRD FR-36), two-tier SIM, Tauri 2 proposed (ADR-006), tool set per ADR-011. |
| **Status** | **Proposed.** Drafted by the AI interviewer. Nothing is a Human Decision unless marked `[OWNER]`. |
| **Companions** | `PRD.md` (what), `docs/adr/` (why), `AGENTS.md` (rules for AI agents) |

## 1. Style
A **local, single-process desktop application** with clear internal modules, one append-only event log, and files as the source of truth. No servers, no accounts. Network traffic goes only to Providers approved for the Project (BR-09).

## 2. Modules
```
 Shell (UI)  --  Trace viewer, Review Queue, Risk Gate prompts, quota dashboard
      |
 Core service -- policy engine, Risk Gate, Quota Guard, transactions, Event Log,
      |          checkpoints, Human Decision recording, secret access
 -------------------------------------------------------------------------------
 Provider    Project store     Harness runtime      Optimizer              SIM stores
 adapters    (files + index,   (loop, tools,        Proposer / Selector    Project SIM view
 (cloud      Artifacts,        Handoffs)            + Skeptical Evaluator  + Global SIM
  free keys, Traceability)         |                (own sandbox session,
  local)                        Sandbox <---------- no write tools)
                                   |
                              Rollback manager
```

| Module | Owns | Must not |
|---|---|---|
| **Shell** | Screens, prompts, display. | Hold business rules or touch files directly. |
| **Core service** | Policy engine, Risk Gate, Quota Guard, Event Log, Checkpoints, Human Decision recording, secret access. | Contain module-specific rules. |
| **Provider adapters** | One interface, cloud and local adapters, per-key quota counters. | Store keys; send content to an unapproved Provider. |
| **Project store** | Project Memory files (truth), Artifacts, a rebuildable index, the Traceability Matrix generator, Safe Trash. | Delete or overwrite history. |
| **Harness runtime** | The agent loop, tools, Handoffs; runs the *active Revision*; one AI at a time. | Edit the active Revision. |
| **Optimizer** | Proposer, Selector, and the Skeptical Evaluator (separate session, no write tools). | Read Held-out results in the Proposer; touch the Protected Core. |
| **SIM stores** | Project SIM view and the **Global SIM** in the app data folder. | Hold project content or secrets (BR-12, BR-06). |
| **Sandbox** | Isolated trial of a Candidate Edit and isolated tool execution. | Reach outside its scope. |
| **Rollback manager** | Return to the last retained Revision. | Be modifiable by any self-edit. |
| **Review queue** | Auto-applied edits awaiting the owner. | Decide on the owner's behalf. |

## 3. Data layout (Proposed, ADR-001, ADR-007)
```
<project>/
  PRD.md architecture.md AGENTS.md STATUS.txt plan.md
  plans/plan-vNN.md  docs/adr/  docs/evidence/  docs/interview/  docs/history/
  .harness/
    events/        append-only Event Log
    checkpoints/   resumable state per step
    artifacts/     large outputs referenced by handle
    handoffs/      state for fresh contexts
    revisions/     immutable harness snapshots (rev-0000 = Seed)
    sim/           per-project SIM view
    trash/         Safe Trash
    index.sqlite   rebuildable index, never the only copy
<app data>/
  global-sim/      Global SIM (harness-level lessons only)
  benchmarks/      Benchmarks with fixed Evolve and Held-out splits
  quota/           per-key usage counters (no keys)
```
Keys live only in the Windows secret store.

## 4. Architecturally significant requirements
| ID | ASR | From |
|---|---|---|
| ASR-01 | Self-modification is safe: Sandbox, automatic Rollback, Protected Core off-limits. | BR-02, BR-03 |
| ASR-02 | Every retained edit is explained before it applies. | BR-04, FR-28 |
| ASR-03 | Durable and resumable: event log plus checkpoints, no partial records. | NFR-04, FR-13 |
| ASR-04 | Secrets never reach files, logs, SIM or model context. | BR-06, NFR-03 |
| ASR-05 | Provider isolation per Project; fallback never leaks content. | BR-09, BR-17 |
| ASR-06 | History is append-only and survives model switches. | BR-05, BR-08 |
| ASR-07 | Evaluator integrity: no write tools; Proposer sees Evolve feedback only. | BR-10, BR-14 |
| ASR-08 | Every risky action asks the owner, with reversibility stated. | BR-13, FR-19 |
| ASR-09 | Free-tier operation: quota tracked, guarded and paused around, never a spend path. | NFR-09, FR-21 |
| ASR-10 | Context is disposable: state lives in files and handoffs. | FR-14 |

## 5. Constraints
C01 Windows 11 only. C02 Private project; dependency licences must still permit private use. C03 No telemetry by default. C04 Modules interact only through the Core service. C05 A retained Revision is immutable. C06 One AI at a time per project in v1. C07 No code path may initiate payment.

## 6. Assumptions (to confirm)
A-01 One owner per installation. A-02 Self-improvement edits the harness only. A-03 The Optimizer does not edit itself in v1 (OQ-15). A-04 The SIM design follows the paper's described record fields and evaluation setup, read via a detailed summary; implementers read the full PDF. A-05 Free-tier limits change often, so the harness reads them from the owner or the provider and does not hard-code them (OQ-26).

## 7. Open items
U01 Desktop shell (OQ-04). U02 Windows sandbox mechanism (OQ-07). U03 Local runtime and "micro" size (OQ-06, OQ-17). U04 Benchmarks and scorers (OQ-08). U05 Rollback triggers (OQ-10). U06 SIM retention (OQ-11). U07 Update and signing (OQ-12). U08 Fallback approval flow (OQ-25). U09 Risky-action list (OQ-27). U10 Global SIM mechanism (OQ-23).
