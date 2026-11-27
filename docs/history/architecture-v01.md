# architecture.md (Proposed)

| Field | Value |
|---|---|
| **Version** | v01, 2026-11-27 |
| **Status** | **Proposed.** Written by the AI interviewer for owner review. Nothing here is a Human Decision unless marked `[OWNER]`. |
| **Companion** | `PRD.md` (what), `docs/adr/` (why), `AGENTS.md` (rules for AI agents) |

## 1. Style
A **local, single-process desktop application** with clear internal modules and one shared project store. No servers, no accounts. The only network traffic is to the Cloud Provider chosen for a Project (BR-09).

## 2. Modules

```
 Shell (UI window)
        |
 Core service  -- policy, transactions, append-only store, secret access, event log
   |      |       |            |             |              |
 Provider  Project   Harness     Optimizer      SIM          Review
 adapters  store     runtime     (Proposer,     store        queue
 (cloud,   (files +  (loop,      Evaluator,
  local)   index)    tools)      Selector)
                         |            |
                      Sandbox <-------+
                         |
                      Rollback manager
```

| Module | Owns | Must not |
|---|---|---|
| **Shell** | Screens, input, display. | Contain business rules or touch files directly. |
| **Core service** | Transactions, append-only writes, access policy, secret-store access, the event log, Human Decision recording (BR-01). | Contain module-specific rules. |
| **Provider adapters** | One adapter per Provider type, behind one interface. | Store keys (they ask the secret store). |
| **Project store** | Project Memory files (source of truth) and a rebuildable index. | Delete or overwrite history (BR-05). |
| **Harness runtime** | The agent loop, the tool set, per-step logging. Runs the *active Revision*. | Edit the active Revision itself. |
| **Optimizer** | Proposer, Evaluator, Selector. | Read the Held-out Set from the Proposer (BR-10); touch the Protected Core (BR-03). |
| **SIM store** | Self-Improvement Memory records. | Hold secrets (BR-06). |
| **Sandbox** | Isolated trial of a Candidate Edit. | Reach the live harness or Project files outside its scope. |
| **Rollback manager** | Returns to the last retained Revision. | Be modifiable by any self-edit (Protected Core). |
| **Review queue** | Lists auto-applied edits for owner review. | Record decisions on the owner's behalf. |

## 3. Data layout (Proposed, ADR-001)
```
<project>/
  PRD.md  architecture.md  AGENTS.md  STATUS.txt  plan.md
  plans/plan-vNN.md                  every plan version
  docs/adr/  docs/evidence/  docs/interview/
  .harness/
    revisions/rev-0001/ ...          immutable harness snapshots
    sim/                             one file per SIM record (append-only)
    runs/                            session and evaluation traces
    index.sqlite                     rebuildable index, never the only copy
```
Files are the source of truth. The index can be deleted and rebuilt.

## 4. Architecturally significant requirements (ASRs)

| ID | ASR | From |
|---|---|---|
| ASR-01 | Self-modification is safe: Sandbox first, automatic Rollback, Protected Core off-limits. | BR-02, BR-03 |
| ASR-02 | Every retained edit is explained: no edit without a SIM record. | BR-04, FR-15 |
| ASR-03 | Durability: crash-safe writes, no partial Revisions. | NFR-04 |
| ASR-04 | Secrets never leave the secret store. | BR-06, NFR-03 |
| ASR-05 | Provider isolation per Project. | BR-09 |
| ASR-06 | History is append-only and survives model switches. | BR-05, BR-08 |
| ASR-07 | Evaluator integrity: the Proposer cannot see the Held-out Set. | BR-10 |

## 5. Constraints
- C01 Windows 11 only for v1 `[OWNER]`.
- C02 Free and open source `[OWNER]`. Dependencies must have compatible licences (OQ-03).
- C03 No telemetry by default.
- C04 The harness runtime, Optimizer and Sandbox never import each other's internals; they talk through the Core service.
- C05 A Harness Revision is immutable once retained.

## 6. Assumptions (to confirm)
- A-01 One owner per installation in v1.
- A-02 Self-improvement edits the harness only, never model weights.
- A-03 The Optimizer does not edit itself in v1 (OQ-15).
- A-04 SIM design follows the *idea* of the cited paper (rationale, predicted vs observed outcome, evaluation context, grouping by recurring problem). This pack was written from abstract-level reading, so the owner or an agent should read the full paper before ADR-004 is accepted.

## 7. Open items

| ID | Item | PRD link |
|---|---|---|
| U01 | Desktop shell technology. | OQ-04 |
| U02 | Windows sandbox mechanism for tools and trials. | OQ-07 |
| U03 | Local model runtime and how it is detected. | OQ-06, OQ-17 |
| U04 | Evaluator task format and the Evolve/Held-out Sets. | OQ-08 |
| U05 | Rollback trigger rules. | OQ-10 |
| U06 | SIM record schema fields and retention. | OQ-11 |
| U07 | Update and signing flow. | OQ-12 |
