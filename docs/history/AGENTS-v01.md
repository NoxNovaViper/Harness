# AGENTS.md

Operational rules for AI agents building the Harness. This says **what to do and not do**. For rationale read `architecture.md` and the ADRs. If sources disagree, follow section 9.

## 1. Read first
| Document | Use it for |
|---|---|
| `PRD.md` | What: FR, NFR, BR, AC, OQ. Source of truth for requirements. |
| `architecture.md` | How it is structured: modules, ASRs, constraints, open items. |
| `docs/adr/` | Why: decisions and their status. |
| `plan.md` and `plans/` | Current slice and every earlier plan version. |
| `docs/interview/interview-log.md` | What the owner actually said. |

Use PRD glossary terms exactly (PRD section 2).

## 2. ADR status
All ADRs are **Proposed** unless the file says otherwise. ADR-005 (sandbox, auto-apply, rollback) records an **owner-chosen direction awaiting formal ratification**. Treat ADR-001 to 006 as the working baseline: follow them, state when you rely on one, never mark one Accepted, never edit one without approval.

## 3. Product intent (short)
A Windows 11 desktop harness. Owner plugs in a cloud API key or a local micro model per project. It runs agents, keeps all project memory as append-only readable files, and improves its own harness using Self-Improvement Memory (SIM): sandbox trial, auto-apply, automatic rollback, owner review afterwards.

## 4. Terminology traps
- **SIM = Self-Improvement Memory.** Not SIMA 2, not a simulator.
- **Harness** = wrapper around a model, not a test harness.
- **Policy Model** does tasks. **Optimizer** improves the harness. SIM serves the Optimizer.
- **Auto-applied** is not **Human Decision**. Pending stays Pending.
- **Retained** is not **Reviewed**.

## 5. Hard rules
1. **Never record a Human Decision.** Do not write Accept, Revise or Reject for the owner. Leave `Pending`. (BR-01)
2. **Protected Core is off-limits to self-edits** and to you without approval: Sandbox, Rollback, secret store, Human Decision recording, SIM writing, Held-out Set, the Protected Core list. (BR-03)
3. **No edit without a SIM record first.** (BR-04)
4. **Append-only.** Never delete or overwrite history. Supersede with a new version. (BR-05)
5. **Secrets only in the Windows secret store.** Never in files, logs, SIM, exports, tests or commits. (BR-06)
6. **The Proposer must not read the Held-out Set.** (BR-10)
7. **Do not guess open items.** Mark `TODO(OQ-xx)` and implement the narrowest confirmed behaviour. (BR-07)
8. **Clients contain no business rules.** The Shell displays and forwards; the Core service decides.
9. **Modules talk through the Core service.** No module imports another's internals (C04).
10. **Crash safety.** Writes are atomic. Never leave a partial record. (NFR-04)

## 6. Do not decide without owner approval
Stop and raise a short decision request (what, why, alternatives, impact on ADRs) before:
- Choosing the desktop shell, local runtime, sandbox technology, licence, cloud providers or any new dependency (OQ-03 to OQ-07). Propose the smallest reversible option and label it a proposal.
- Adding a network call other than to the Provider chosen for that Project, or any telemetry.
- Letting the Optimizer edit itself (OQ-15).
- Weakening rollback, sandbox, review, or any architectural test.
- Changing the three quality metrics, their ranking (OQ-09) or inventing thresholds.
- Anything touching the Protected Core.
- Destructive migrations or data deletion.
- Integrating SIMA 2 or Genie (PRD 3.3).
- Editing `PRD.md`, `architecture.md` or an ADR. You may *draft* amendments as text for review.

## 7. Conventions
- Smallest change that satisfies the task. Match existing style.
- One justification line per new dependency.
- Files are the source of truth; the index must be rebuildable.
- Each slice updates `plan.md` (new version, old kept in `plans/`) and adds an evidence row.

## 8. Verification (before you finish)
Tests are required for: secret leakage (search every file/log/export), crash mid-apply (failure injection), Rollback, Protected Core refusal, "no SIM record means refuse", Held-out isolation, Provider isolation per Project, append-only history, Pending-never-changes.
- [ ] No Protected Core change, no secret on disk.
- [ ] Every self-edit path writes a SIM record first.
- [ ] No Human Decision written by AI.
- [ ] No unapproved dependency, network call, role or workflow.
- [ ] Open items marked `TODO(OQ-xx)`, not guessed.
- [ ] Reliance on any Proposed ADR stated in your response.
- [ ] Plan version and evidence row updated.

## 9. Conflicts and ambiguity
Priority (highest first): ADRs, `architecture.md`, `PRD.md`, this file, existing code. If sources disagree, do not choose silently: cite exact IDs and ask. Existing code that violates an ADR is a defect to report.
When asking: say what you were asked, what is unclear, the options, and which you would pick and why. Then continue only with the unambiguous parts.

## 10. Known gaps in this pack
- The SIM design was drafted from abstract-level reading of the paper. Read the full paper before ADR-004 is accepted (OQ-22).
- Evolve and Held-out Sets are undefined (OQ-08), so the Evaluator cannot be built to completion yet.
- Tools and sandbox technology are undecided (OQ-07).

## 11. How to interview the owner (process rule)
The owner wants **goals and constraints** asked, not feature menus. Derive features yourself, mark them `[PROPOSED]`, and let the owner correct them. Do not ask the owner to choose features. Keep questions short, one decision each.
