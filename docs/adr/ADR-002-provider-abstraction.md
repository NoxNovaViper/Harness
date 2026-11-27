# ADR-002: One provider interface, cloud key or local micro model, per project

| Field | Value |
|---|---|
| **Status** | Proposed (owner-chosen direction: both, switchable per project) |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-03, FR-04, FR-05, BR-08, BR-09 |

## Context
The owner wants to plug in either a cloud API key or a local micro model and switch per project.

## Decision
Define one Provider interface with two adapter families (Cloud with free-tier keys, Local); several keys per provider are allowed and each has its own quota counters (ADR-009). The choice is stored per Project. The harness runtime talks only to the interface. Switching never alters Project Memory.

## Alternatives considered
Hard-code one vendor (lock-in). A global provider setting (breaks per-project choice).

## Trade-offs
A lowest-common-denominator interface may hide provider-specific features.

## Open points
Which providers (OQ-05); which local runtime (OQ-06); what counts as micro (OQ-17).

## Verification
AC-03-01, AC-04-01, AC-05-01, AC-05-02.
