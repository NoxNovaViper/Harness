# ADR-009: Free-tier Quota Guard and Fallback Chain (replaces a money budget)

| Field | Value |
|---|---|
| **Status** | Proposed (owner-chosen: free models and keys only; fall back to a micro model or another free key, may ask) |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-03, FR-21, FR-22, FR-34, BR-16, BR-17, NFR-09, OQ-24, OQ-25, OQ-26 |

## Context
The owner uses only free models and free-tier keys. The scarce resource is quota, not money. Free-tier limits and data-use terms differ by provider and change over time, so the harness must not hard-code claims about them.

## Decision
A Quota Guard tracks requests and tokens per key per window, backs off on rate limits, warns before exhaustion and stops loops. On exhaustion the task Checkpoints and pauses, then follows the Project's Fallback Chain (another free key, then the local micro model), asking the owner when the choice is ambiguous or the next step would send content to a Provider not approved for the Project. No code path spends money.

## Alternatives considered
A money budget (not applicable). Automatic fallback to any provider (breaks privacy rule BR-09).

## Trade-offs
Quota data may be incomplete or provider-specific. The guard works from observed responses and owner-entered limits.

## Open points
Fallback approval flow (OQ-25); source of limits and terms (OQ-26); default optimization counts (OQ-24).

## Verification
AC-21-01, AC-22-01, AC-34-01, AC-NFR09-01.
