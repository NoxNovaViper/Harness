# Feature shortlist (v02)

Ideas gathered from current harness-engineering practice (field reports, long-running-agent runtimes, context-engineering guidance, and the recursive self-improvement papers) and tiered by the AI interviewer. **The owner approved the tiers on 2026-11-27**, with one change: the money budget was reworked into free-tier quota handling.

## Tier 1: in v1
| Idea | Why | PRD |
|---|---|---|
| Append-only Event Log plus Checkpoints | Crash recovery, replay, resume; extends "preserve everything" | FR-13, ADR-007 |
| Filesystem as memory; Handoffs over compaction | Fixes drift and context bloat | FR-14, ADR-007 |
| Sandbox, policy engine, audit log; secrets never in model context | Real trust boundary for a public release | FR-06, FR-18 |
| Skeptical Evaluator with no write tools | The harness must not grade its own homework | FR-24, BR-14 |
| **Free-tier Quota Guard, loop and step guards, kill switch** (reworked from a money budget) | Protects free quota and the PC | FR-21, ADR-009 |
| Trace viewer, Revision diff, quota dashboard | The owner cannot review auto-applied edits without them | FR-23 |
| Traceability Matrix | The reference project's discipline, automated | FR-15 |
| Risk Gate with reversibility label; Safe Trash | Owner: ask every time; irreversible deletes are the clearest harm | FR-19, FR-20, ADR-008 |
| Fallback Chain on quota exhaustion | Owner: micro model or another free key, may ask | FR-22 |
| Global SIM across projects | Owner: SIM is core, harness gets smarter | FR-29, ADR-010 |

## Tier 2: roadmap (not v1)
| Idea | Note | PRD |
|---|---|---|
| Lead AI plus helper AIs in parallel | Owner: "for now 1" | RM-01 |
| Model routing (micro model for easy steps) | Stretches free quota | RM-02 |
| Skills as shareable files; MCP tools | Extensibility without bloating the core | RM-03 |
| Reuse earlier decisions to skip model calls | Cuts tokens | RM-04 |

## Tier 3: later
Cross-model cross-checking (RM-05), mid-task hot reload (RM-06), sharing harness Revisions (RM-07), second-order self-improvement (RM-08).

## Out
SIMA 2 or Genie (not available through a key), fine-tuning weights (off-goal), accounts or cloud sync (against local-first), paid tiers or any spending (owner constraint).

## Evidence notes
- Current practice favours files as working memory, large outputs outside model context, and fresh contexts over compaction.
- Evaluators are most trustworthy in a separate session with no write tools; secrets stay outside model context.
- One analysis argues the best agents may be the ones with the fewest tools, so the tool set (OQ-07) should stay small.
- These come from secondary writeups (blogs, gists, curated lists), not controlled studies. Treat them as practice, not proof.
