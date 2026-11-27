# ADR-005: Sandbox, auto-apply, automatic rollback, review afterwards (revised v02)

| Field | Value |
|---|---|
| **Status** | **Owner-chosen direction (2026-11-27), awaiting formal ratification.** Not marked Accepted by the AI |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-30, FR-31, BR-01, BR-02, BR-03, BR-13, NFR-05, OQ-28 |

## Context
The owner chose that self-edits may auto-apply in a sandbox with automatic rollback and that the owner reviews afterwards. The owner separately chose that the AI asks before every risky action. These are different mechanisms.

## Decision
Candidate Edits are trialled in a Sandbox. A passing edit is retained without prior approval and listed in the Review Queue. A regression or guard breach triggers automatic Rollback. The **Risk Gate** (ADR-008) governs the agent's *task actions* and is not bypassed by this flow. The Protected Core (Sandbox, Rollback, secret store, Risk Gate, Quota Guard, policy engine, Human Decision recording, SIM writing, Held-out Set, Evaluator no-write rule) can never be changed by a self-edit.

## Alternatives considered
Approval before every apply (declined by owner). Fully autonomous with no review (declined by owner).

## Trade-offs
Faster improvement, but a bad edit may be live briefly. Mitigated by sandbox, guards, rollback and the Protected Core.

## Open points
Rollback triggers and thresholds (OQ-10); sandbox technology (OQ-07); confirm the two mechanisms are separate (OQ-28).

## Verification
AC-30-01, AC-30-02, AC-31-01, AC-31-02, AC-BR03-01.
