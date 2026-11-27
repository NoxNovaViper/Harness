# AGENTS.md

Operational rules for AI agents building the Harness. This says **what to do and not do**. For rationale read `architecture.md` and the ADRs. If sources disagree, follow section 9. (v03 for SmartAi; earlier versions in `docs/history/`.)

## 1. Read first
| Document | Use it for |
|---|---|
| `PRD.md` | What: FR, NFR, BR, AC, OQ. |
| `architecture.md` | Structure: modules, ASRs, constraints, open items. |
| `docs/adr/` | Why: decisions and status. |
| `docs/shortlist.md` | Which ideas were chosen, deferred and rejected, and why. |
| `plan.md`, `plans/` | Current slice and every earlier plan version. |
| `docs/interview/interview-log.md` | What the owner actually said. |
Use PRD glossary terms exactly.

## 2. ADR status
All ADRs are **Proposed** unless the file says otherwise. ADR-005 records an **owner-chosen direction awaiting ratification**. Follow ADR-001 to 011 as the working baseline, state when you rely on one, never mark one Accepted, never edit one without approval.

## 3. Product intent
A Windows 11 desktop harness. Free-tier keys or a local micro model per project. One AI at a time. Preserves everything as append-only files. Improves itself with SIM, carrying lessons across projects. Asks the owner before every risky action.

## 3.1 v03 additions
- Product name is **SmartAi**, private, owner only.
- **Reflection** runs after each prompt or task in a read-only session of the running AI and decides Project memory, Global memory, or unchanged (FR-36). Automatic signals outrank its opinion (BR-19).
- Tools and risky-action categories follow ADR-011. Verify any claim about Claude Code or Codex CLI against their current open-source code before relying on it.

## 4. Terminology traps
- **SIM = Self-Improvement Memory**, not SIMA 2.
- **Risk Gate** (task actions) is not **auto-apply** (sandboxed self-edits).
- **Policy Model** does tasks; **Optimizer** improves the harness.
- **Quota** replaces **cost**. There is no money.
- **Auto-applied** is not a **Human Decision**. Pending stays Pending.

## 5. Hard rules
1. **Never record a Human Decision.** Leave `Pending`. (BR-01)
2. **Protected Core is off-limits** to self-edits and to you without approval: Sandbox, Rollback, secret store, Risk Gate, Quota Guard, policy engine, Human Decision recording, SIM writing, Held-out Set, Evaluator no-write restriction. (BR-03)
3. **No edit without a SIM record first.** (BR-04)
4. **Append-only.** Never delete or overwrite history. (BR-05)
5. **Secrets only in the Windows secret store, never in model context, logs, SIM, exports, tests or commits.** (BR-06)
6. **Proposer sees Evolve feedback only; Evaluator has no write tools.** (BR-10, BR-14)
7. **Risk Gate asks every time, states reversibility, has no "always allow".** Deletes go to Safe Trash. (BR-13, BR-18)
8. **No code path spends money or prompts the owner to.** (BR-16, NFR-09)
9. **Fallback never sends content to an unapproved Provider.** (BR-17)
10. **Global SIM holds harness-level lessons only.** (BR-12)
11. **Never assume an edit evolved on one model helps another.** Compare with the Seed. (BR-15)
12. **Do not guess open items.** Mark `TODO(OQ-xx)`. (BR-07)
13. **Modules talk through the Core service.** Clients contain no business rules.
14. **Atomic writes; resume from Checkpoints.** (NFR-04)

## 6. Do not decide without owner approval
Stop and raise a short decision request (what, why, alternatives, ADR impact) before:
- Choosing the desktop shell, local runtime, sandbox technology, licence, providers, or any new dependency (OQ-03 to OQ-07).
- Adding a network call other than to a Provider approved for the Project, or any telemetry.
- Defining the risky-action list, rollback thresholds, default round counts, or metric ranking (OQ-27, OQ-10, OQ-24, OQ-09).
- Letting the Optimizer edit itself, or touching the Protected Core.
- Weakening rollback, sandbox, Risk Gate, review, or any architectural test.
- Running more than one AI at a time (v1 is one).
- Destructive migrations or data deletion.
- Integrating SIMA 2 or Genie.
- Hard-coding any provider's free-tier limits or data-use terms as fact (OQ-26).
- Editing `PRD.md`, `architecture.md` or an ADR. You may *draft* amendments as text.

## 7. Conventions
Smallest change that satisfies the task. One justification line per dependency. Files are the truth; the index is rebuildable. Each slice updates `plan.md` (old version kept in `plans/`) and adds an evidence row. Prefer few, well-described tools.

## 8. Verification
Tests required for: secret leakage (including model context), crash mid-run (failure injection), Rollback, Protected Core refusal, no-SIM-record refusal, Held-out isolation, Evaluator no-write, Provider isolation, fallback privacy, Risk Gate asks again every time, Safe Trash restore, quota backoff, Global SIM contains no project content, append-only history, Pending never changes.
- [ ] No Protected Core change; no secret on disk or in context.
- [ ] Every self-edit path writes a SIM record first.
- [ ] No Human Decision written by AI.
- [ ] No spend path; no unapproved dependency, network call, role or workflow.
- [ ] Open items marked `TODO(OQ-xx)`.
- [ ] Reliance on any Proposed ADR stated.
- [ ] Plan version and evidence row updated.

## 9. Conflicts and ambiguity
Priority: ADRs, `architecture.md`, `PRD.md`, this file, existing code. If sources disagree, do not choose silently: cite IDs and ask. When asking: what you were asked, what is unclear, options, your pick and why. Continue only with the unambiguous parts.

## 10. Known gaps
- Evaluator and Benchmarks are only partly defined (OQ-08).
- Tool set and sandbox technology undecided (OQ-07).
- Risky-action list undefined (OQ-27).
- SIM design is from a detailed summary of the paper; read the full PDF before accepting ADR-004.
- Free-tier facts change; never hard-code them.

## 11. How to interview the owner (process rule)
Ask **goals, constraints and trade-offs**, one decision per question, with short options. Derive features yourself and mark them `[PROPOSED]`. When the owner asks to be grilled on features, tier ideas first (Tier 1, 2, 3, Out) with reasons, then ask only what the tiers leave undecided. Preserve every answer verbatim in `docs/interview/interview-log.md`.
