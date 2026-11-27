# ADR-001: Local-first storage, files as source of truth

| Field | Value |
|---|---|
| **Status** | Proposed (owner had no preference, so this is the AI's proposal) |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-08, FR-09, BR-05, NFR-02, NFR-04; architecture.md section 3 |

## Context
The owner needs project data kept and preserved, readable, and safe on their own PC. The reference project keeps everything as Markdown with every plan version preserved.

## Decision
Keep Project Memory as plain Markdown and files in the project folder (source of truth). Keep a SQLite index for search and queries that can be deleted and rebuilt. Writes are atomic and append-only.

## Alternatives considered
Database as source of truth (harder to read, diff and recover). Files only with no index (slow for traces and SIM queries). Cloud storage (conflicts with local-first and privacy).

## Trade-offs
Two representations to keep consistent. Mitigated by making the index rebuildable.

## Open points
Index schema; retention limits (OQ-19).

## Verification
AC-08-01, AC-09-01, AC-NFR04-01.
