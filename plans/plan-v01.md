# plan.md: Harness build plan

| Field | Value |
|---|---|
| **Plan version** | v01 (nothing built yet) |
| **Date** | 2026-11-27 |
| **History** | Every version is preserved in `plans/plan-vNN.md`. `plan.md` is always the latest. |
| **Context to load** | `PRD.md`, `architecture.md`, `AGENTS.md`, `docs/adr/ADR-001..006`, `docs/interview/interview-log.md` |

## 1. Objective
Deliver a Windows 11 `.exe` harness that plugs in a cloud key or local micro model, preserves project memory, and improves its own harness with SIM under sandbox, auto-apply, rollback and post-hoc review.

## 2. Blocking decisions before the slice that needs them
| Needed by | Decision | PRD item |
|---|---|---|
| H-01 | Desktop shell technology | OQ-04, ADR-006 |
| H-02 | Cloud providers for v1 | OQ-05 |
| H-03 | Local runtime and "micro" size | OQ-06, OQ-17 |
| H-04 | Tool set and sandbox technology | OQ-07 |
| H-05 | Evolve Set and Held-out Set | OQ-08 |
| H-07 | Rollback triggers and thresholds | OQ-10 |

## 3. Slices (vertical, each with its own AC and evidence row)
| Slice | Scope | Requirements | Acceptance | Depends on |
|---|---|---|---|---|
| H-01 | App skeleton, installer, create/open Project, append-only Project Memory in the file layout | FR-01, 02, 08, 09, 10; NFR-04 | AC-08-01, AC-09-01, AC-NFR04-01 | OQ-04 |
| H-02 | Windows secret store and Cloud Provider connect | FR-03, 06; BR-06 | AC-03-01, AC-03-02 | H-01, OQ-05 |
| H-03 | Local Micro Model connect; per-Project Provider switch | FR-04, 05; BR-09 | AC-04-01, AC-05-01 | H-02, OQ-06 |
| H-04 | Harness runtime v0: loop, tools, per-step logging; Harness Revisions as files | FR-07, 11; BR-03 | AC-11-01 | H-03, OQ-07 |
| H-05 | Evaluator, metrics and cost tracking | FR-12, 19, 20 | AC-20-01 | H-04, OQ-08 |
| H-06 | SIM store and Proposer | FR-13, 15; BR-04 | AC-15-01, AC-15-02 | H-05 |
| H-07 | Selector, Sandbox, automatic Rollback | FR-14, 16; BR-02, 10, 11 | AC-14-01, AC-16-01, AC-16-02, AC-BR10-01 | H-06, OQ-07, OQ-10 |
| H-08 | Review Queue and Human Decision recording | FR-17; BR-01 | AC-17-01, 02, 03 | H-07 |
| H-09 | Continual mode: re-validate SIM after a Provider switch | FR-18; BR-08 | AC-05-02 | H-08 |
| H-10 | Export/import, hardening, Protected Core tests | FR-21; NFR-03, 04, 05 | AC-BR03-01 | H-09 |
| H-11 | Requirements-interview feature | FR-22 | to be written | **OQ-01 answered** |

## 3.1 Suggested order of risk
Highest risk first: H-07 (self-modification safety) and H-05 (Evaluator has no tasks yet). Build H-01 to H-04 as the safe base, but write the Protected Core tests in H-04 so later slices cannot weaken them.

## 4. Per-slice workflow (from the reference project)
1. Re-read the slice's FR, BR, AC and open items.
2. Design EP/BVA checks for the AC.
3. Implement the smallest change; mark gaps `TODO(OQ-xx)`.
4. Run all tests (regression gate); never weaken a test to pass.
5. Update `plan.md` (new version, old kept), the evidence row, and state any reliance on a Proposed ADR.
6. Leave **Human decision = Pending**.

## 5. Risks
| ID | Risk | Mitigation |
|---|---|---|
| R-01 | Self-edit weakens a safety mechanism | Protected Core (BR-03) plus tests |
| R-02 | Proposer overfits the Evolve Set | Held-out Set (BR-10) |
| R-03 | API key leaks | ADR-003, leak test |
| R-04 | SIM design misreads the paper (abstract-level source) | OQ-22: read the full paper before ADR-004 |
| R-05 | No Evaluator tasks defined | OQ-08 answered before H-05 |
| R-06 | Local models too weak for useful RSI | OQ-14, OQ-17; allow cloud for the Optimizer if the owner approves |
