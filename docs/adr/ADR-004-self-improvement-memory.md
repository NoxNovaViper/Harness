# ADR-004: Recursive self-improvement with Self-Improvement Memory (SIM), revised v02

| Field | Value |
|---|---|
| **Status** | Proposed. Read the full paper PDF before accepting |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-24 to FR-34, BR-03, BR-04, BR-10, BR-11, BR-14, BR-15; sources in docs/interview/sources.md |

## Context
The owner wants the harness to improve itself using the SIM technique and to carry lessons across projects. In the paper's setup (as summarised), each round an Evaluator runs the current harness on Evolve-set tasks, a Proposer suggests candidate harness edits, and a Selector screens and evaluates them and retains one or leaves the harness unchanged. The optimizer sees Evolve-set feedback only, never Held-out results. SIM is memory for the optimizer: it groups edits by recurring harness problem and records each attempt's modification and rationale, predicted and observed outcomes, and provenance (domain, benchmark, policy model, round). The Proposer and Selector read the same full record, and a proposal either references an existing diagnosis or names a new one. The paper's reference runs used ten rounds, five candidates per round and five rollouts per task. It also reports that a harness evolved on one model can start below the plain seed on another.

## Decision
Implement the loop as described: immutable Harness Revisions with the Seed as Revision 0; Benchmarks with fixed Evolve and Held-out splits; a Skeptical Evaluator in its own sandbox session with no write tools; Proposer and Selector reading the same SIM record; a SIM record written before any apply and extended afterwards. Keep a Global SIM across Projects (ADR-010). On a Provider or model switch, re-evaluate inherited edits and compare against the Seed before adopting (BR-15). Use small default round, candidate and rollout counts because free-tier quota is scarce (OQ-24).

## Alternatives considered
Memory for the task agent only (does not preserve why harness edits were made). No memory (edits lose their reasoning on a model change). Fine-tuning weights (out of scope). Trusting an inherited harness on a new model (the paper's evidence argues against).

## Trade-offs
More records to store. Needs Benchmarks with scorers, and a judge model would consume quota. Measured gains are modest and not guaranteed.

## Open points
OQ-08 (benchmarks, scorers), OQ-09 (metric ranking), OQ-10 (rollback), OQ-11 (retention), OQ-15 (second-order), OQ-24 (counts).

## Verification
AC-24-01, AC-26-01, AC-28-01, AC-28-02, AC-32-01, AC-BR10-01.

## Amendment v03 (2026-11-27, owner)
The owner redesigned evaluation. After each prompt or task, the AI the owner is running reflects in a separate **read-only** session using the SIM record of what it did and how, and decides whether to update Project memory, Global memory, or leave both unchanged (PRD FR-24, FR-36). Automatic signals (tests, build, errors, owner corrections) outrank its opinion (BR-19). Changes to the harness's own configuration or code still use Sandbox, auto-apply and Rollback (ADR-005). The fixed practice suite and the Evolve/Held-out split are demoted to optional (RM-10). Known risk: an AI grading its own work is biased; BR-19 and the owner's after-the-fact review are the counterweights. Cost: reflection adds requests on free tiers (OQ-29).

## Amendment v04 (2026-11-27, owner reference)
The owner supplied the report and loop diagram of the SIM paper and said "this is what I want as SIM". The record schema and rules are now in `docs/sim-schema.md` and PRD FR-28, BR-11. Key points: SIM is organised by root cause; it holds accepted edits with predicted, fixed and missed tasks and pass counts; only the Proposer and Selector read it; the full record goes into their prompts. Reflection (v03) supplies evidence and candidate root causes; the Proposer, Selector and Sandbox still decide and verify edits. Not in the reference and needing the owner's OK: prompt-size handling (OQ-11), the Replay Set (OQ-32).
