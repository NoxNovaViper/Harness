# ADR-007: Append-only Event Log, checkpoints and filesystem as memory

| Field | Value |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-13, FR-14, NFR-04, BR-05; docs/shortlist.md |

## Context
Long-running agents lose state when a context fills or a process dies. Current practice treats the filesystem as working memory, stores large outputs outside the model context, and prefers a fresh context seeded from files over compaction. This also extends the owner's rule to preserve everything.

## Decision
Record every step as a typed event in an append-only Event Log, checkpoint after each step, store large outputs as Artifacts referenced by handle, and write Handoff files so a fresh context can continue. Use compaction only as a fallback.

## Alternatives considered
In-memory session state (lost on crash). Compaction-first (loses detail, harder to audit).

## Trade-offs
More disk use and more files. Mitigated by retention limits (OQ-19).

## Open points
Event schema; checkpoint granularity; retention (OQ-19).

## Verification
AC-13-01, AC-14-01.
