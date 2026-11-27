# ADR-010: Global SIM across projects with a privacy rule

| Field | Value |
|---|---|
| **Status** | Proposed (owner said yes to cross-project lessons; mechanism unconfirmed, OQ-23) |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-29, BR-08, BR-12, OQ-23 |

## Context
The owner wants lessons to carry across projects so the harness gets smarter. SIM records carry provenance (domain, benchmark, policy, round) in the paper's design, which supports reuse across settings. Project content and secrets must not leak between projects.

## Decision
Keep a Global SIM in the app data folder. It stores harness-level lessons only (problem group, edit, rationale, predicted and observed outcome, provenance), never project content, secrets or private file contents. Default: shared automatically, with a per-Project switch to isolate. Lessons tied to a model are marked for re-validation on a model change.

## Alternatives considered
Per-project SIM only (loses cross-project learning). Approve every lesson before sharing (more friction, safer; open as OQ-23).

## Trade-offs
A bad lesson can spread to every project. Mitigated by re-evaluation against the Seed (BR-15), rollback, and the review queue.

## Open points
OQ-23 (automatic or approved), OQ-11 (retention).

## Verification
AC-29-01, AC-29-02.

## Amendment v03 (2026-11-27, owner)
Two tiers confirmed: Global SIM for general improvement, Project SIM for specialised lessons (FR-37). Reflection decides per task whether a lesson goes to Project, Global, or neither (FR-36), automatically, with owner review afterwards. BR-12 still keeps project content out of Global.
