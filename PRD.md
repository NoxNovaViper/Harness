# PRODUCT REQUIREMENTS DOCUMENT (PRD)

## SmartAi: a Windows desktop agent harness with pluggable free AI, preserved project memory, and recursive self-improvement (SIM)

| Field | Value |
|---|---|
| **PRD version** | v04 (v01 to v03 preserved in `docs/history/`) |
| **Date** | 2026-11-27 |
| **Status** | **Proposed.** Owner decisions are marked `[OWNER]`. Everything else was drafted by the AI interviewer and is `[PROPOSED]` until the owner records a decision. |
| **Product name** | **SmartAi** `[OWNER]` |
| **Source of truth for** | *What* the product must do. Structure: `architecture.md`. Agent rules: `AGENTS.md`. Why: `docs/adr/`. |

---

## 1. Purpose and Scope

### 1.1 Purpose
A Windows 11 desktop application (`.exe`) that is a **harness**: the prompts, control flow, tools, memory and context management around a language model. The owner plugs in **free-tier cloud API keys or a local micro model**, chosen per project. The harness runs coding, requirements/documentation, and general personal tasks; **preserves all knowledge and its own change history** as readable, append-only files; and **improves itself** with **Self-Improvement Memory (SIM)**, carrying lessons across projects.

### 1.2 Owner goals `[OWNER]`
- Built in collaboration with AIs; requirements elicited and preserved in the form of the reference project (PRD, ADRs, versioned plans, evidence log, agent rules).
- Free to run: only free models, keys and free tiers. The product never spends money.
- Self-improvement via SIM, so the harness gets smarter across projects.
- Safe: the AI asks before every risky action.
- Private personal tool, not for public release (owner: "its private"). Windows 11 only for v1.

### 1.3 In scope for v1
Windows 11; local-first; free-tier keys and local micro model; one AI working at a time per project; project memory; event log and checkpoints; sandbox, policy engine and Risk Gate; free-tier Quota Guard with fallback; the SIM self-improvement loop with a skeptical Evaluator; trace viewer and review queue; traceability matrix.

### 1.4 Out of scope for v1
macOS/Linux; mobile; accounts or cloud sync; multi-user collaboration; paid-tier features or any spending; fine-tuning model weights; Google SIMA 2 / Genie. **Roadmap (not v1):** section 4.6.

---

## 2. Product Context and Glossary

| Term | Meaning |
|---|---|
| **Harness** | Prompts, control flow, tools, memory and context policy around a frozen model. The thing being improved. |
| **Provider** | A source of completions: a **Cloud Provider** (API key, free tier) or a **Local Micro Model**. |
| **Free-tier Quota** | A provider's free allowance (requests, tokens, rate limits per window). The scarce resource that replaces money. |
| **Quota Guard** | Tracks quota use per key, backs off on rate limits, warns before exhaustion, stops runaway loops. |
| **Fallback Chain** | The owner-approved order of what to use when a quota runs out (another free key, the local micro model). |
| **Project** | A folder the owner opens. Holds **Project Memory** and a chosen Provider. |
| **Project Memory** | Preserved, append-only, human-readable record: PRD, ADRs, every plan version, evidence log, agent rules, interview logs. |
| **Event Log** | Append-only typed record of everything the harness did. Basis for replay and recovery. |
| **Checkpoint** | A saved resumable state written during a run. |
| **Handoff** | A file that carries state to a fresh model context instead of compacting the old one. |
| **Artifact** | A large output, note or plan stored as a file and referenced by handle, not kept in model context. |
| **Policy Model** | The model that does tasks. |
| **Optimizer** | Proposer + Evaluator + Selector. Improves the harness. |
| **Harness Revision** | One immutable, versioned snapshot of the harness. The **Seed** is Revision 0. |
| **Candidate Edit** | A proposed change from Revision *n* to *n+1*, not yet retained. |
| **Benchmark** | A set of scored tasks with a fixed **Evolve Set** (the Optimizer sees its feedback) and **Held-out Set** (it never does). |
| **Skeptical Evaluator** | The Evaluator, run in its own sandbox session with **no write tools**. |
| **SIM (Self-Improvement Memory)** | A structured log kept for the **Optimizer** (Proposer and Selector), never given to the task-solving model. Organised by **root-cause hypotheses**; under each, the accepted edits with their predicted fixes, actual fixes, missed predictions, pass counts and provenance (model, benchmark, round). Schema: `docs/sim-schema.md`. |
| **Root cause** | A named hypothesis about a recurring harness failure (for example, "declares success before verifying"). The Proposer decides whether a new failure matches an existing one or creates a new one. |
| **Global SIM** | The SIM shared across all of the owner's Projects. |
| **Project SIM** | The specialised tier of SIM, kept per Project. |
| **Reflection** | After each prompt or task, a read-only session of the AI the owner is running reviews what it did and how, using the SIM, and decides whether to update Project memory, Global memory, or leave both unchanged. |
| **CRSI** | Continual Recursive Self-Improvement: continuing optimization after the benchmark or Policy Model changes. |
| **Sandbox / Rollback** | Isolated trial of a Candidate Edit / automatic return to the last retained Revision. |
| **Protected Core** | Parts no self-edit may change (BR-03). |
| **Risk Gate** | The prompt that asks the owner before every risky action and states whether it can be undone. |
| **Safe Trash** | A restorable holding area for deleted files. |
| **Review Queue** | The owner's list of auto-applied self-edits to inspect afterwards. |
| **Human Decision** | Accept, Revise or Reject, recorded by a person only (BR-01). |
| **Traceability Matrix** | A generated table linking each requirement to its acceptance criteria, tests, slice and evidence. |
| **Slice** | A vertical increment of work with its own AC and evidence row. |

### 2.1 Terminology traps
- **SIM = Self-Improvement Memory**, not SIMA 2, not a simulator.
- **Harness** is the wrapper around a model, not a test harness.
- **Policy Model** does tasks; **Optimizer** improves the harness. SIM serves the Optimizer.
- **Risk Gate** (asks before the agent's *task actions*) is different from **auto-apply** (self-edits trialled in the Sandbox). See ADR-005 and OQ-28.
- **Retained** is not **Reviewed**. **Auto-applied** is never a **Human Decision**.
- **Quota** replaces **cost**: there is no money in this product.

---

## 3. Product Intent and Scope Boundaries

### 3.1 Users `[OWNER]`
The owner only. SmartAi is private (OQ-20, OQ-03).

### 3.2 Principles `[PROPOSED]`
1. Local-first; data leaves the PC only to the Provider chosen for that Project.
2. Free-first: nothing requires or encourages spending.
3. Nothing the harness learns about itself is unexplained or lost (SIM).
4. The filesystem is memory: files are the source of truth; model context is disposable.
5. Autonomy only inside a Sandbox with automatic Rollback; every risky task action goes through the Risk Gate.
6. Open questions stay open (BR-07).
7. Few, well-designed tools beat many.

### 3.3 Expected benefit, stated honestly
The SIM paper reports higher final scores with SIM than with harness-only continuation, averaging about 2.4 points in a ten-run coding study, and larger gains in single runs elsewhere. It also reports that a harness evolved on one model can start *below* the plain seed on another model. So this PRD treats "smarter" as **measured improvement, verified per Revision**, not a guarantee (BR-15).

### 3.4 Exclusions
- **SIMA 2 / Genie:** not available through a key (limited research preview and a paid consumer tier). Revisit if that changes.
- **Fine-tuning:** model weights stay fixed.
- **Paid usage:** no feature may spend money (BR-16).

---

## 4. Functional Requirements
Priority: M = must for v1, S = should, C = could. `[OWNER]` = chosen by the owner; otherwise `[PROPOSED]`.

### 4.1 Install, projects, providers
| ID | Requirement | Pri |
|---|---|---|
| FR-01 | Install and run as a Windows 11 `.exe`. No account. `[OWNER]` | M |
| FR-02 | Create and open a **Project** as a folder. | M |
| FR-03 | Connect **Cloud Providers** by free-tier API key. Several keys per provider allowed. `[OWNER]` | M |
| FR-04 | Connect a **Local Micro Model**. `[OWNER]` | M |
| FR-05 | Choose the Provider **per Project**, switchable any time. `[OWNER]` | M |
| FR-06 | Store keys only in the Windows secret store. **Secrets never enter model context**: the agent receives capabilities, not credentials. | M |
| FR-07 | When a key is connected, show that provider's published free-tier limits and data-use terms as retrieved or entered, without the harness asserting them. | S |

### 4.2 Runtime, memory, preservation
| ID | Requirement | Pri |
|---|---|---|
| FR-08 | Run an agent session in a Project. **One AI at a time in v1.** `[OWNER]` | M |
| FR-09 | Keep Project Memory as readable files in the reference form. `[OWNER]` | M |
| FR-10 | Append-only history: editing creates a new version; old versions stay readable. | M |
| FR-11 | Track unknowns as `OQ-xx` in a register; never guess. | M |
| FR-12 | Store the harness as immutable, diffable **Harness Revisions**, with the Seed as Revision 0. | M |
| FR-13 | **Event Log and Checkpoints.** Record every step as a typed event; checkpoint after each step; resume after a crash, a full context or a quota pause; replay a session. | M |
| FR-14 | **Filesystem as memory.** Large outputs, notes and plans are Artifacts referenced by handle. Prefer a **Handoff** to a fresh context over compaction. | M |
| FR-15 | **Traceability Matrix** generated from Project Memory: requirement to AC to test to slice to evidence. | M |
| FR-16 | **Requirements interview and documents.** Run a guided interview for the owner's projects and produce Project Memory in the reference form. | S |
| FR-17 | Support three work types: coding, requirements/documentation/planning, and general personal tasks (research, files, browser). `[OWNER]` Tool sets: OQ-07. | M |

### 4.3 Safety and control
| ID | Requirement | Pri |
|---|---|---|
| FR-18 | **Sandbox, policy engine and audit log** for all tool use. Every tool call is checked against policy and logged. | M |
| FR-19 | **Risk Gate.** Before *every* risky action, ask the owner, stating what will happen, why, and **whether it can be undone**. No "always allow" in v1. `[OWNER]` Exact risky-action list: OQ-27. | M |
| FR-20 | **Safe Trash.** Deleting moves files to a restorable trash by default; permanent deletion is a separate, clearly labelled Risk Gate. | M |
| FR-21 | **Quota Guard.** Track requests and tokens per key per window, back off on rate limits, warn before a quota runs out, stop loops and runaway steps, provide a kill switch. | M |
| FR-22 | **Quota exhaustion.** Use the Project's Fallback Chain: another free key, then the Local Micro Model. Ask the owner when the choice is ambiguous or the next step would send content to a different Provider not already approved. `[OWNER]` | M |
| FR-23 | **Trace viewer, Revision diff and quota dashboard.** | M |

### 4.4 Self-improvement (SIM)
| ID | Requirement | Pri |
|---|---|---|
| FR-24 | **Reflection session (the Evaluator).** After each prompt or task, run the AI the owner is already using in a separate **read-only** session (no write tools) that reviews the run trace and the relevant SIM records. `[OWNER]` | M |
| FR-25 | **Prefer automatic signals** (tests, build results, errors, owner corrections) over the AI's own opinion (BR-19). A fixed practice suite with Evolve/Held-out splits is optional and deferred (RM-10). | S |
| FR-26 | The **Proposer** drafts Candidate Edits each round, each referencing an existing recurring problem in the SIM or naming a new one. | M |
| FR-27 | The **Selector** screens and evaluates candidates and retains one or none. | M |
| FR-28 | **SIM record** per accepted edit, in the schema of `docs/sim-schema.md`: root cause, change, predicted tasks, fixed tasks, missed tasks, passed and total counts, round, domain (work type), model and benchmark. The Proposer assigns the edit to an existing root cause or creates one; no separate similarity model. Identical root-cause text is merged, all attempts kept. Written before the edit is applied and completed afterwards. Proposer and Selector read the same full record. | M |
| FR-29 | **Global SIM** carries across all of the owner's Projects. `[OWNER]` Mechanism and privacy rule: BR-12, OQ-23. | M |
| FR-30 | **Sandbox, auto-apply, automatic Rollback.** `[OWNER]` | M |
| FR-31 | **Review Queue** for auto-applied edits; owner records Accept, Revise or Reject afterwards. Reject reverts. `[OWNER]` | M |
| FR-32 | **Continual mode** (needs a fixed set of automatically checked tasks to compare against the Seed: OQ-32). On a Provider or Policy Model change, carry the SIM forward, re-evaluate retained edits on the new model, and compare against the Seed before adopting inherited edits (BR-15). | M |
| FR-33 | Record three quality metrics per Revision: (a) requirement gaps found late, (b) correction loops per slice, (c) **quota efficiency** (requests and tokens for equal quality). Ranking is the owner's, later (OQ-09). `[OWNER]` | M |
| FR-34 | **Quota-aware optimization.** Schedule, pause and resume optimization rounds around free-tier quota; default round, candidate and rollout counts are small and configurable (the paper's reference values are 10 rounds, 5 candidates, 5 rollouts: OQ-24). | M |
| FR-35 | Export and import a Project, and a Global SIM subset, as zip. Exports exclude secrets. | S |
| FR-36 | **Reflection decision.** After each prompt or task the Reflection step records one decision: update **Project** memory, update **Global** memory, or leave both unchanged, with its reasons, written as a SIM record. The AI decides; the owner reviews afterwards. `[OWNER]` Frequency and quota cost: OQ-29. | M |
| FR-37 | **Two-tier SIM.** Global SIM for general improvement across all work; Project SIM for specialised lessons in one Project. `[OWNER]` | M |
| FR-38 | **Tool set** modelled on Claude Code and Codex CLI: read, write/edit, search, shell command, web fetch/search; browser later. Each tool passes the policy engine and Risk Gate. `[OWNER]` See ADR-011. | M |

### 4.5 Notes on shortlist origin
Tier 1 ideas from the shortlist became FR-13, 14, 15, 18, 19, 21, 23, 24. See `docs/shortlist.md`.

### 4.6 Roadmap (not v1)
| ID | Idea | Note |
|---|---|---|
| RM-01 | A lead AI plus helper AIs in parallel | Owner: "for now 1" |
| RM-02 | Model routing: micro model for easy steps, larger model for hard steps | Stretches free quota |
| RM-03 | Skills as shareable files (procedural memory) and MCP tool support | |
| RM-04 | Reuse earlier decisions to skip redundant model calls | Cuts tokens |
| RM-05 | Several different models cross-checking each other | |
| RM-06 | Mid-task hot reload of a revised harness | |
| RM-07 | Sharing harness Revisions with other users | Only if SmartAi is ever released |
| RM-08 | Second-order self-improvement (Optimizer improves itself) | OQ-15 |
| RM-09 | Optional AI judge for criteria that automatic checks cannot score (calibrated against owner labels) | Owner declined a micro-model judge for v1 |
| RM-10 | Optional fixed practice suite with Evolve and Held-out splits, scored automatically (the v02 design) | Demoted by the owner's reflection design |

---

## 5. Non-Functional Requirements
| ID | Requirement | Target |
|---|---|---|
| NFR-01 | Platform | Windows 11 only for v1 `[OWNER]` |
| NFR-02 | Privacy | Nothing leaves the PC except requests to the Provider approved for that Project. No telemetry by default (OQ-13). |
| NFR-03 | Secret safety | Keys never appear in any file, log, SIM record, export, or model context. Verified by test. |
| NFR-04 | Durability | A crash or power loss never leaves a partial record or half-applied Revision; resume from the last Checkpoint. |
| NFR-05 | Rollback | Automatic, no owner action; time target OQ-10. |
| NFR-06 | Traceability | Every retained Revision links to its SIM record and evidence. |
| NFR-07 | Offline | With a Local Micro Model the app is usable offline. |
| NFR-08 | Licence | Private, not released publicly `[OWNER]`. Proposed: all rights reserved. |
| NFR-09 | **No spend** | The product never spends money and never requires a paid account or tier `[OWNER]`. |
| NFR-10 | Performance | Targets undefined (OQ-14). Do not invent numbers. |
| NFR-11 | Accessibility | Keyboard operable; level OQ-21. |

---

## 6. Business Rules
| ID | Rule |
|---|---|
| BR-01 | **Only a person records a Human Decision.** AI never records Accept, Revise or Reject. Pending stays Pending. |
| BR-02 | Self-edits are applied only through Sandbox, then retain, with automatic Rollback on regression or guard breach; the owner reviews afterwards. `[OWNER]` |
| BR-03 | **Protected Core.** No self-edit may change: the Sandbox, Rollback, the secret store, the Risk Gate, the Quota Guard, the policy engine, Human Decision recording, SIM writing, the Held-out Set, the Evaluator's no-write restriction, or this list. |
| BR-04 | A SIM record must exist before an edit can be applied. |
| BR-05 | History is append-only. Supersede, never overwrite or delete. |
| BR-06 | Secrets live only in the secret store and never enter model context. |
| BR-07 | Open questions are never answered by guessing. Mark `TODO(OQ-xx)`. |
| BR-08 | A SIM record is tied to the Provider and model it was evaluated on. A switch never deletes it; affected edits are marked "needs re-validation". |
| BR-09 | Project content is sent only to Providers approved for that Project. |
| BR-10 | (Applies when the optional practice suite is enabled, RM-10.) The Proposer sees **Evolve Set feedback only**, never Held-out results. An edit must not lower Held-out scores to be retained. |
| BR-11 | SIM logs **accepted** edits only, as in the reference design; rejected candidates go to the Event Log, not the SIM. An accepted edit that later rolls back keeps its record, marked rolled back with the reason. Edits that missed their predictions stay in the record as evidence. |
| BR-12 | **Global SIM holds harness-level lessons only.** It never stores project content, secrets, or private file contents. The owner can isolate any Project from sharing. `[PROPOSED]` |
| BR-13 | The Risk Gate asks **every time** for a risky action; there is no remembered "always allow" in v1. A self-edit can never weaken the Risk Gate. `[OWNER]` |
| BR-14 | The Evaluator has no write tools. |
| BR-15 | An edit evolved under one Policy Model is **never assumed better** for another. Compare against the Seed before adopting. |
| BR-16 | The harness never spends money and never prompts the owner to. If a provider requires payment, surface it and stop. |
| BR-17 | Quota fallback never sends content to a Provider that is not approved for the Project. |
| BR-18 | Deletion goes to Safe Trash unless the owner explicitly confirms permanent deletion through the Risk Gate. |
| BR-19 | Automatic signals (test or build results, errors, owner corrections) outrank the AI's self-assessment. The Reflection session may not overrule them. |
| BR-20 | Reflection may update memory tiers directly. Changes to the harness's own configuration or code still go through Sandbox, auto-apply and Rollback (BR-02). |

---

## 7. Major Flows and Edge Cases
**7.1 First run.** Install, launch, no account; create a Project; connect a free key or local model; view that provider's free-tier limits and terms (FR-07); start a session.

**7.2 Risky action.** The AI wants to delete, run a command or write outside scratch. The Risk Gate asks, saying what, why and whether it can be undone. Deletes default to Safe Trash. Edge: owner is away, so the action waits (no auto-allow).

**7.3 Quota runs out mid-task.** Quota Guard warns early, then on exhaustion the task Checkpoints and pauses; the Fallback Chain proposes another free key, then the micro model. If the next option sends content to an unapproved Provider, ask the owner (BR-17). Edge: no fallback available, so the task waits for the quota window with progress saved.

**7.4 Self-improvement round.** Evaluator scores the Revision on the Evolve Set. Proposer reads Evolve feedback and the SIM, drafts candidates. Selector screens them. Each survivor gets a SIM record, then runs in the Sandbox. If it improves the target metric without lowering Held-out scores it is retained as Revision n+1 and enters the Review Queue. Edge: nothing passes, so the harness is unchanged and the round is logged. Edge: quota is short, so the round pauses and resumes (FR-34).

**7.5 Provider switch.** Project Memory is unchanged. SIM records tied to the old model are marked "needs re-validation". The new model is evaluated against the Seed before inherited edits are adopted (BR-15).

**7.6 Automatic Rollback.** A retained edit regresses; Rollback returns to Revision n; the failure and reason are written to the SIM; it appears in the Review Queue.

**7.7 Cross-project lesson.** A lesson learned in Project A is available to Project B through the Global SIM, without any of A's content (BR-12). Edge: a Project is marked isolated, so it neither reads nor writes the Global SIM.

**7.8 Crash during a run or apply.** Restart resumes from the last Checkpoint on the last fully retained Revision; half-run trials are discarded and noted.

**7.9 A self-edit touches the Protected Core.** Refused; a refusal record is written.

---

## 8. Acceptance Criteria
Given / When / Then. EP/BVA design is expected per slice.

**AC-03-01 (FR-03, 06)** Given a valid free key, when saved, then a test call succeeds and a search of every file, log, export and the model's context finds no trace of it.
**AC-03-02 (FR-03)** Given an invalid key, when saved, then the error is shown and nothing is stored.
**AC-04-01 (FR-04)** Given a Local Micro Model, when connected, then a session completes with the network disabled.
**AC-05-01 (FR-05, BR-09)** Given Project A on a cloud Provider and Project B on a local model, when both run, then A's content is never sent to B's Provider and vice versa.
**AC-08-01 (FR-08)** Given a project, when a second AI task is started during a run, then it queues; only one runs at a time.
**AC-09-01 (FR-09)** Given a new Project, when created, then the Project Memory files exist in the agreed structure and open as plain text.
**AC-10-01 (FR-10)** Given a plan is edited, when saved, then the prior version is still readable and the new one has a new version number.
**AC-13-01 (FR-13, NFR-04)** Given a forced crash mid-run (failure injection), when restarted, then the run resumes from the last Checkpoint with no partial file.
**AC-14-01 (FR-14)** Given a tool returns a very large output, when handled, then it is stored as an Artifact and only a handle enters model context.
**AC-15-01 (FR-15)** Given Project Memory, when the matrix is generated, then every FR links to at least one AC, and any gap is listed.
**AC-19-01 (FR-19, BR-13)** Given a risky action, when attempted, then the owner is asked, the prompt states reversibility, and the action does not run without an explicit yes. Repeating the action asks again.
**AC-20-01 (FR-20, BR-18)** Given a deletion, when approved, then the file is in Safe Trash and restorable; permanent deletion needs a second, distinct confirmation.
**AC-21-01 (FR-21)** Given a key near its limit, when use continues, then the owner is warned before exhaustion and rate-limit responses are backed off, not hammered.
**AC-22-01 (FR-22, BR-17)** Given an exhausted key and a fallback to an unapproved Provider, when triggered, then the task pauses and asks; no content is sent until approved.
**AC-24-01 (FR-24, BR-14)** Given the Evaluator session, when it runs, then it has no write tools (verified by test).
**AC-26-01 (FR-26)** Given a Proposer run, when it produces a candidate, then the candidate references an existing recurring problem or names a new one.
**AC-28-01 (FR-28, BR-04)** Given a Candidate Edit with no SIM record, when submitted to the Sandbox, then it is refused.
**AC-28-02 (FR-28)** Given retained edits, when the SIM is read, then each shows modification and rationale, predicted and observed outcome, and provenance.
**AC-28-03 (FR-28)** Given two edits with identical root-cause text, when logged, then they form one root-cause entry holding both attempts.
**AC-28-04 (FR-28, BR-11)** Given a rejected candidate, when the round ends, then it appears in the Event Log and not in the SIM.
**AC-28-05 (FR-28)** Given the task-solving model's prompt, when built, then it contains no SIM content.
**AC-29-01 (FR-29, BR-12)** Given a lesson from Project A, when stored in the Global SIM, then a scan finds no project content, secrets or private paths; Project B can use it.
**AC-29-02 (BR-12)** Given an isolated Project, when it runs, then it neither reads nor writes the Global SIM.
**AC-30-01 (FR-30, BR-02)** Given a candidate that lowers a guarded metric in the Sandbox, when evaluated, then it is not retained.
**AC-30-02 (FR-30)** Given a retained edit that later regresses, when detected, then Rollback occurs with no owner action and the reason is in the SIM.
**AC-31-01 (FR-31, BR-01)** Given auto-applied edits, when the Review Queue opens, then each shows its diff and SIM record, and its decision is **Pending**; with no person acting it stays Pending.
**AC-31-02 (FR-31)** Given a Rejected edit, when confirmed, then the harness returns to the prior Revision.
**AC-32-01 (FR-32, BR-15)** Given a Provider switch, when continual mode runs, then inherited edits are compared against the Seed on the new model and only those that beat it are adopted.
**AC-33-01 (FR-33)** Given an Evaluator run, when finished, then all three metrics are recorded for that Revision.
**AC-34-01 (FR-34)** Given quota exhausted mid-round, when it happens, then the round pauses with progress saved and resumes when quota is available.
**AC-36-01 (FR-24, FR-36)** Given a completed prompt or task, when Reflection runs, then it has no write tools and records exactly one decision (Project, Global, or unchanged) with reasons.
**AC-36-02 (BR-19)** Given a failing test or an owner correction, when Reflection assesses the same task, then the record reflects the failure and does not claim success.
**AC-37-01 (FR-37, BR-12)** Given a Project lesson, when Reflection promotes it to Global, then the Global record contains no project content, paths or secrets.
**AC-BR03-01 (BR-03)** Given a candidate that modifies a Protected Core file (including the Risk Gate), when submitted, then it is refused and a refusal record is written.
**AC-BR10-01 (BR-10)** Given a Proposer run, when it executes, then it has no read access to Held-out results (verified by test).
**AC-NFR09-01 (NFR-09, BR-16)** Given any code path, when audited, then none initiates a payment, upgrade or billing action.

---

## 9. Removed or Superseded Requirements
| Item | Why | Date |
|---|---|---|
| Per-edit owner approval before apply | Owner chose sandbox auto-apply with rollback and review afterwards. | 2026-11-27 |
| macOS and Linux in v1 | Owner chose Windows 11 only. | 2026-11-27 |
| **Cost/budget guard (money)** | Owner uses only free models, keys and tiers. Reworked into the free-tier Quota Guard (FR-21) and quota efficiency (FR-33c); "spend money" removed from risky actions. | 2026-11-27 |
| Parallel multi-AI work in v1 | Owner: "for now 1". Moved to roadmap RM-01. | 2026-11-27 |
| Harness asks owner to choose its features | Process rule: the interviewer derives features, the owner gives goals, constraints and approval (AGENTS.md section 11). | 2026-11-27 |
| Public release; free and open source | Owner: "its private". NFR-08, OQ-03, OQ-20 updated. | 2026-11-27 |
| Fixed practice suite as the main evaluation | Owner: evaluation is the running AI reflecting after each prompt/task. Suite kept as optional RM-10. | 2026-11-27 |
| Micro-model judge | Owner declined (D-18). | 2026-11-27 |

---

## 10. Open Questions and Unresolved Items
Not decided. Do not fill by guessing (BR-07).

| ID | Question | Blocks |
|---|---|---|
| OQ-01 | **Narrowed.** Requirements work is in scope (FR-16, FR-17). Confirm the harness itself should *run the interview* as the AI interviewer did in this pack. | FR-16 |
| OQ-02 | **Resolved (owner):** product name is **SmartAi**. | Packaging |
| OQ-03 | **Resolved (owner):** private, not publicly released, so no open-source licence. Proposed: all rights reserved. Reconfirm if a release returns. | NFR-08 |
| OQ-04 | **Proposed:** Tauri 2 (Rust core, React UI) for a light Windows `.exe`; Electron is the fallback. Study the open-source Claude Code and Codex CLI designs for the agent loop, tools and approvals (ADR-006, ADR-011). | Architecture |
| OQ-05 | **Resolved (owner):** Google Gemini API keys and OpenRouter keys (free tiers) in v1. | FR-03 |
| OQ-06 | **Proposed:** embed llama.cpp and run GGUF models. Owner did not pick a runtime. | FR-04 |
| OQ-07 | **Resolved by reference (owner):** use the tool set and permission model of Claude Code and Codex CLI (ADR-011). Windows sandbox approach follows Codex CLI's; verify when building. | FR-17, FR-18 |
| OQ-08 | **Revised (owner):** the evaluator is the AI the owner is running, in a read-only Reflection session after each prompt or task (FR-24, FR-36). Automatic signals outrank its opinion (BR-19). No separate judge model (D-18). Practice suite optional (RM-10). | FR-24, FR-25 |
| OQ-09 | Ranking of the three quality metrics. Owner: "later". | FR-33 |
| OQ-10 | Rollback triggers without a benchmark: proposed signals are failing tests, errors after an edit, an owner Reject, or a rise in correction loops. Thresholds undefined. | FR-30 |
| OQ-11 | **Prompt size.** The reference design puts the full SIM in every Proposer and Selector prompt with no truncation, and does not measure token cost. On free tiers this may not fit. Proposed: full record while it fits a set share of the context; beyond that, summarise the oldest root causes in the prompt while the full records stay on disk. This deviates from the reference and needs the owner's OK. | FR-28 |
| OQ-12 | **Proposed (private use):** simple installer, no code signing, no auto-update in v1. | FR-01 |
| OQ-13 | **Proposed:** no telemetry, not even opt-in. | NFR-02 |
| OQ-14 | **Proposed:** no numeric targets; SmartAi must stay light enough to run on the owner's 8 GB laptop. | NFR-10 |
| OQ-15 | May the Optimizer improve itself (RM-08)? v1 assumes no. | BR-03 |
| OQ-17 | **Owner:** micro model must use about 100 MB of RAM at most. Feasibility concern: OQ-31. | FR-04 |
| OQ-18 | **Proposed:** English only. | UI |
| OQ-19 | **Proposed:** keep everything by default, show disk usage, clean up only with owner approval. | BR-05 |
| OQ-20 | **Resolved (owner):** owner only; SmartAi is private. | UX |
| OQ-21 | **Proposed:** keyboard operable; no formal accessibility target. | NFR-11 |
| OQ-22 | **Resolved (2026-11-27).** Owner supplied the AlphaSignal report and loop diagram of the Google SIM paper. `docs/sim-schema.md` follows them. The paper itself is still unread and no code was released. | - |
| OQ-23 | **Resolved (owner):** two tiers, Global SIM (general improvement) and Project SIM (specialised). After each task Reflection decides: update Project memory, update Global memory, or leave unchanged (FR-36). The AI decides; the owner reviews afterwards. BR-12 privacy rule still applies to Global. | FR-29, FR-37 |
| OQ-24 | Default rounds, candidates and rollouts per optimization run given free-tier quota. | FR-34 |
| OQ-25 | **Resolved (owner: yes):** fallback order is another free key, then the micro model; owner approves. | FR-22 |
| OQ-26 | Where provider free-tier limits and data-use terms come from, since the harness must not assert unverified facts. | FR-07 |
| OQ-27 | **Resolved by reference:** use the risky-action categories of Claude Code and Codex CLI: shell commands, writes outside the project folder, deletes, installs, network beyond the approved Provider, and anything outside the sandbox. Read-only actions inside the project do not ask. Final list in ADR-011. | FR-19 |
| OQ-28 | **Resolved (owner: yes):** auto-apply of self-edits and the Risk Gate are separate, and a self-edit can never loosen the Risk Gate. | ADR-005 |
| **OQ-29** | **Reflection frequency and quota cost.** Owner wants Reflection after every prompt or task, which roughly doubles requests on free tiers. Keep every prompt, or only at task end, or skip trivial prompts? | FR-36, FR-21 |
| OQ-30 | How the Reflection decision is reviewed by the owner (a list of recent memory changes with undo)? | FR-31 |
| **OQ-31** | **Micro-model size.** About 100 MB of RAM is far below what current small LLMs need to be useful. Keep the cap and accept a very weak fallback, raise it, or use the micro model only for trivial steps? | FR-04, FR-22 |
| **OQ-32** | **Replay Set.** Comparing a harness against the Seed after a model switch (BR-15, FR-32) needs a small fixed set of tasks with automatic checks (for example, your own past tasks with tests). Without it there is nothing to measure against. Proposed: a small Replay Set built from your real tasks, plus a few held out. Confirm. | FR-32, RM-10 |

(OQ-16, parallel agents, is closed for v1 by the owner's "for now 1" and lives on as RM-01.)

---

## 11. Constraints and Exclusions
- Windows 11 only for v1; private (no public release, no open-source licence); free models, keys and tiers only. `[OWNER]`
- Local-first; no telemetry by default.
- Model weights are never trained or modified.
- One AI at a time per project in v1. `[OWNER]`
- Governance of the reference project is binding for process: AI never records Human Decisions, never silently edits this PRD, never guesses open items.

---

## 12. Summary of Changes in This Revision (v01 to v02)
- Added the shortlisted features (FR-13, 14, 15, 18 to 23) and roadmap section 4.6.
- Reworked money into the free-tier Quota Guard, fallback chain and quota-efficiency metric; added NFR-09 and BR-16.
- Added the Risk Gate (ask every time), Safe Trash, and reversibility labelling.
- Aligned SIM with the paper's described setup: Benchmarks with Evolve and Held-out splits, record fields, Evolve-only feedback; added BR-15 (compare against the Seed) from its cross-model finding.
- Added Global SIM across projects with a privacy rule (BR-12).
- Recorded the owner's answers from rounds 4 to 6 in `docs/interview/interview-log.md`.


### v02.1 note
OQ-08 now carries a proposed resolution (owner delegated the choice of evaluation mode). Task contents still open.

### v02.2 note
Owner declined a micro-model judge for now: evaluation is automatic checks only. A judge may return later as a roadmap item (RM-09).

---

## 12.1 Summary of Changes in This Revision (v02 to v03)
- Product named **SmartAi**; now **private**, not for public release (supersedes open-source and public-release goals).
- Evaluation redesigned by the owner: Reflection after each prompt or task by the running AI, read-only, deciding Project memory, Global memory, or unchanged (FR-24, FR-36, FR-37). Automatic signals outrank its opinion (BR-19). The practice suite is optional (RM-10).
- Two-tier SIM confirmed (Global and Project).
- Tool set and risky-action list taken by reference from Claude Code and Codex CLI (FR-38, ADR-011). Desktop framework proposed as Tauri 2 (ADR-006).
- Providers: Gemini and OpenRouter free keys. Micro model cap about 100 MB RAM (feasibility flagged, OQ-31).
- Resolved or proposed: OQ-02 to 07, 11 to 14, 17 to 21, 23, 25, 27, 28. New: OQ-29 to 31.

## 12.2 Summary of Changes in This Revision (v03 to v04)
- Aligned SIM with the owner's reference (the report and loop diagram): root-cause grouping, per-attempt predicted, fixed and missed tasks, pass counts, provenance; accepted edits only; the task-solving model never sees SIM (FR-28, BR-11, `docs/sim-schema.md`).
- OQ-22 resolved. OQ-11 now names the prompt-size problem. New OQ-32: model-switch checks need a Replay Set.
- Kept the owner's Reflection design (FR-36). It feeds the SIM loop; it does not replace the edit, verify and select cycle.
