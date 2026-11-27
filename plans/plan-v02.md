# plan.md: Harness build plan

| Field | Value |
|---|---|
| **Plan version** | v02 (nothing built). v01 preserved in `plans/plan-v01.md` |
| **Date** | 2026-11-27 |
| **Context to load** | `PRD.md`, `architecture.md`, `AGENTS.md`, `docs/adr/ADR-001..010`, `docs/shortlist.md`, `docs/interview/interview-log.md` |

## 1. Objective
Deliver a Windows 11 `.exe` harness: free-tier keys or a local micro model per project; one AI at a time; preserved project memory with event log and checkpoints; Risk Gate and Safe Trash; free-tier Quota Guard with fallback; and a SIM self-improvement loop with a skeptical Evaluator and a Global SIM.

## 2. Blocking decisions
| Needed by | Decision | PRD |
|---|---|---|
| H-01 | Desktop shell | OQ-04, ADR-006 |
| H-02 | Free-tier providers for v1; source of limits and terms | OQ-05, OQ-26 |
| H-03 | Local runtime and "micro" size; fallback approval flow | OQ-06, OQ-17, OQ-25 |
| H-04 | Tool sets per work type; sandbox technology; risky-action list | OQ-07, OQ-27 |
| H-06 | Benchmarks and scorers per work type | OQ-08 |
| H-07 | Global SIM mechanism | OQ-23 |
| H-08 | Rollback triggers; default round counts | OQ-10, OQ-24 |

## 3. Slices
| Slice | Scope | Requirements | Acceptance | Depends on |
|---|---|---|---|---|
| H-01 | Skeleton, installer, Projects, append-only Project Memory, Event Log, Checkpoints | FR-01, 02, 09, 10, 11, 13 | AC-09-01, AC-10-01, AC-13-01 | OQ-04 |
| H-02 | Secret store, free-tier cloud Provider connect, Quota Guard basics, limits/terms display | FR-03, 06, 07, 21 | AC-03-01, AC-03-02, AC-21-01 | H-01, OQ-05 |
| H-03 | Local micro model; per-Project Provider; Fallback Chain | FR-04, 05, 22 | AC-04-01, AC-05-01, AC-22-01 | H-02, OQ-06 |
| H-04 | Harness runtime v0 (one AI at a time), Revisions, sandbox and policy engine, Risk Gate, Safe Trash | FR-08, 12, 17, 18, 19, 20 | AC-08-01, AC-19-01, AC-20-01 | H-03, OQ-07, OQ-27 |
| H-05 | Artifacts and Handoffs; trace viewer, Revision diff, quota dashboard | FR-14, 23 | AC-14-01 | H-04 |
| H-06 | Benchmarks, Skeptical Evaluator, metrics | FR-24, 25, 33 | AC-24-01, AC-33-01 | H-05, OQ-08 |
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
