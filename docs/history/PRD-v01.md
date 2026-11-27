# PRODUCT REQUIREMENTS DOCUMENT (PRD)

## HARNESS: a Windows desktop agent harness with pluggable AI and recursive self-improvement

| Field | Value |
|---|---|
| **PRD version** | v01 (first draft from owner interview) |
| **Date** | 2026-11-27 |
| **Status** | **Proposed.** Owner decisions from the interview are marked `[OWNER]`. Everything else is drafted by the AI interviewer and is `[PROPOSED]` until the owner records a decision. |
| **Working name** | "Harness" (placeholder, see OQ-02) |
| **Source of truth for** | *What* the product must do. Structure is in `architecture.md`; rules for AI agents are in `AGENTS.md`. |

---

## 1. Purpose and Scope

### 1.1 Purpose
A Windows 11 desktop application (`.exe`) that is a **harness**: the layer of prompts, control flow, tools, memory and context management that wraps a language model and turns it into a working agent. The owner plugs in **a cloud API key or a local micro model**, switchable per project. The harness **improves itself** over time using **Self-Improvement Memory (SIM)**, and **keeps and preserves** all project knowledge and all of its own change history in files the owner can read.

### 1.2 Why it exists `[OWNER]`
- Be built in collaboration with AI agents, with requirements elicited and preserved in the form of the reference project (PRD, ADRs, versioned plans, evidence log, agent rules).
- Plug in any model without lock-in.
- Use the recursive self-improvement (RSI) technique described in Google DeepMind / Google Cloud AI's Self-Improvement Memory work.
- Be released publicly, free and open source.

### 1.3 In scope for v1 `[OWNER]` + `[PROPOSED]`
Windows 11 only; local-first; provider plug-in (cloud key or local micro model); project workspace with preserved memory; a harness runtime; a self-improvement loop with SIM; sandboxed auto-apply with automatic rollback and post-hoc owner review.

### 1.4 Out of scope for v1 `[PROPOSED]`
macOS and Linux (`[OWNER]`: Windows 11 only for v1); mobile; cloud sync or accounts; multi-user collaboration; a marketplace; training or fine-tuning model weights; integration with Google's SIMA 2 or Genie (see 3.3).

---

## 2. Product Context and Glossary

| Term | Meaning |
|---|---|
| **Harness** | The prompts, control flow, tool set, memory and context policy around a frozen model. The thing being improved. |
| **Provider** | A source of model completions: a **Cloud Provider** (via API key) or a **Local Micro Model** (runs on the PC). |
| **Local Micro Model** | A small model run locally (size cap undefined, OQ-17). |
| **Project** | A folder the owner opens in the app. Holds the **Project Memory** and a chosen Provider. |
| **Project Memory** | The preserved, append-only, human-readable record of a project: PRD, ADRs, plans (every version), evidence log, agent rules, interview logs. |
| **Policy Model** | The model that actually does tasks, as opposed to the Optimizer. |
| **Optimizer** | The part that proposes and selects edits to the harness. Contains the **Proposer**, **Evaluator** and **Selector**. |
| **Harness Revision** | One immutable, versioned snapshot of the harness configuration. |
| **Candidate Edit** | A proposed change that turns Revision *n* into Revision *n+1*, not yet retained. |
| **Evolve Set** | Tasks the Evaluator runs to score a Revision. |
| **Held-out Set** | Tasks kept away from the Proposer, used to catch memorisation of the Evolve Set. `[PROPOSED]` |
| **SIM (Self-Improvement Memory)** | A structured memory kept for the **Optimizer**, not for the Policy Model. Per edit it records the rationale, what the edit was expected to change, what evaluation actually showed, and the evidence and evaluation context. Edits are grouped by the recurring harness problem they address and the history is extended and revised as optimization continues. |
| **CRSI (Continual Recursive Self-Improvement)** | Continuing harness optimization across changing benchmarks or Policy Models, reusing and revising earlier edits. |
| **Sandbox** | An isolated environment where a Candidate Edit is trialled before it can affect the live harness. |
| **Rollback** | Automatic return to the last retained Revision. |
| **Protected Core** | Parts of the harness that no self-edit may change (BR-03). |
| **Review Queue** | The owner's list of auto-applied edits to inspect after the fact. |
| **Human Decision** | Accept, Revise or Reject, recorded by a person only (BR-01). |
| **Slice** | A vertical increment of work with its own acceptance criteria and evidence row. |

### 2.1 Terminology traps
- **SIM here means Self-Improvement Memory.** It is **not** SIMA 2 (an agent that plays 3D games) and **not** a simulator.
- **Harness** is the wrapper around a model, not a test harness.
- **Policy Model** (does the work) is not the **Optimizer** (improves the harness). SIM serves the Optimizer.
- **Retained** (kept in the live harness) is not **Reviewed** (seen by the owner). An edit can be retained and still `Pending` review.
- **Auto-applied** means applied by the system without prior approval, inside the Sandbox-then-retain flow (BR-02). It is never a Human Decision.

---

## 3. Product Intent and Scope Boundaries

### 3.1 Users `[OWNER]`
The owner first, then **anyone** (public release). Do not assume a developer-only audience (OQ-20).

### 3.2 Principles `[PROPOSED]`
1. Local-first. Data stays on the PC except calls to the Provider the owner chose.
2. Nothing the harness learns about itself is lost or unexplained (SIM).
3. Self-improvement may be autonomous only inside a Sandbox with automatic Rollback, and is always reviewable afterward `[OWNER]`.
4. Open questions stay open. The harness and the AI agents building it never guess (BR-07).

### 3.3 Exclusions
- **Google SIMA 2 / Genie 3 integration.** Not accessible through an API key as of 2026-11-27. SIMA 2 is a limited research preview; Project Genie is limited to a paid consumer tier. Revisit if public access appears. Source in `docs/interview/sources.md`.
- **Fine-tuning or training model weights.** The RSI here edits the harness only; model weights stay fixed.

---

## 4. Functional Requirements

All FRs are `[PROPOSED]` unless marked `[OWNER]`. Priority: M = must for v1, S = should, C = could.

### 4.1 Install, projects, providers
| ID | Requirement | Pri |
|---|---|---|
| FR-01 | Install and run as a Windows 11 desktop app via an `.exe` installer. No account is required. `[OWNER]` | M |
| FR-02 | Create and open a **Project** as a folder on disk. | M |
| FR-03 | Connect a **Cloud Provider** by entering an API key. | M |
| FR-04 | Connect a **Local Micro Model**. `[OWNER]` | M |
| FR-05 | Choose the Provider **per Project** and switch it at any time. `[OWNER]` | M |
| FR-06 | Store API keys only in the Windows secret store, never in Project files, logs, SIM or exports (BR-06). | M |

### 4.2 Harness runtime and project memory
| ID | Requirement | Pri |
|---|---|---|
| FR-07 | Run an agent session in a Project: the harness loop calls the Policy Model, uses the harness's tools, and logs every step. | M |
| FR-08 | Keep Project Memory as human-readable files in the Project folder: PRD, ADRs, every plan version, evidence log, agent rules, interview logs. `[OWNER]` (preserve data in the reference form) | M |
| FR-09 | **Append-only history.** Editing a record creates a new version. Prior versions are kept and readable. | M |
| FR-10 | Mark unknowns as open questions (`OQ-xx`) instead of guessing, and keep a register of them. | M |
| FR-11 | Store the harness as **Harness Revisions**: versioned, immutable, diffable files. | M |

### 4.3 Self-improvement
| ID | Requirement | Pri |
|---|---|---|
| FR-12 | The **Evaluator** runs the current Revision on the Evolve Set and records scores per metric (FR-20). | M |
| FR-13 | The **Proposer** suggests Candidate Edits using the Evaluator's traces and the SIM. | M |
| FR-14 | The **Selector** screens and evaluates candidates and either retains one or leaves the harness unchanged. | M |
| FR-15 | Write a **SIM record** for every Candidate Edit *before* it can be applied: problem it targets, rationale, expected effect, observed result, evaluation context, and evidence source. Group records by recurring problem. Records may be revised, with history kept. | M |
| FR-16 | **Sandbox then auto-apply, automatic Rollback.** A candidate is trialled in the Sandbox; if it passes, it is retained without prior approval; if it regresses or trips a guard, Rollback is automatic. `[OWNER]` | M |
| FR-17 | **Review Queue.** After the fact, the owner can inspect each auto-applied edit with its SIM record and Accept, Revise or Reject it. Reject reverts to the prior Revision. `[OWNER]` | M |
| FR-18 | **Continual mode.** When the Provider or Policy Model changes, carry the SIM forward, re-evaluate retained edits on the new model, and record which still hold. (Basis: CRSI.) | S |
| FR-19 | Track tokens, cost and time per session and per evaluation run. | M |
| FR-20 | Record three quality metrics for every Revision: (a) requirement gaps found late, (b) correction loops per slice, (c) token/API cost for equal quality. **Ranking of the three is the owner's, later** (OQ-09). `[OWNER]` | M |
| FR-21 | Export and import a Project as a zip (backup). Exports exclude secrets. | S |
| FR-22 | Run a guided **requirements interview** for the owner's *other* projects, producing the Project Memory form of FR-08. **Conditional on OQ-01.** | C |

---

## 5. Non-Functional Requirements

| ID | Requirement | Target |
|---|---|---|
| NFR-01 | Platform | Windows 11 only for v1 `[OWNER]` |
| NFR-02 | Privacy | No data leaves the PC except requests to the Provider chosen for that Project. **No telemetry by default** (OQ-13). |
| NFR-03 | Secret safety | Keys never appear in any file, log, SIM record or export. Verified by test. |
| NFR-04 | Durability | A crash or power loss never leaves a partial record or a half-applied Revision. On restart the harness is on the last fully retained Revision. |
| NFR-05 | Rollback | Automatic, and completes without owner action. Time target undefined (OQ-10). |
| NFR-06 | Traceability | Every retained Revision links to its SIM record and evaluation evidence. |
| NFR-07 | Offline | With a Local Micro Model the app is fully usable offline. |
| NFR-08 | Licence | Free and open source `[OWNER]`; licence choice open (OQ-03). |
| NFR-09 | Performance | Targets undefined (OQ-14). Do not invent numbers. |
| NFR-10 | Accessibility | Keyboard operable and screen-reader friendly. Level undefined (OQ-21). |

---

## 6. Business Rules

| ID | Rule |
|---|---|
| BR-01 | **Only a person records a Human Decision.** AI never records Accept, Revise or Reject on the owner's behalf. Pending stays Pending. |
| BR-02 | Self-edits are applied only through Sandbox, then retain, with automatic Rollback on regression or guard breach. Owner review happens afterwards. `[OWNER]` |
| BR-03 | **Protected Core.** No self-edit may change: the Sandbox, Rollback, the secret store, Human Decision recording, SIM writing, the Held-out Set, or the Protected Core list itself. Changing these needs a human-made code change. `[PROPOSED]` |
| BR-04 | A SIM record must exist before an edit can be applied. No record, no apply. |
| BR-05 | History is append-only. Nothing is deleted or overwritten. Superseding creates a new version and keeps the old. |
| BR-06 | Secrets are never written outside the secret store. |
| BR-07 | Open questions are never answered by guessing. Mark `TODO(OQ-xx)`. |
| BR-08 | A SIM record is tied to the Provider and model it was evaluated on. Switching Provider does not delete it, but marks affected edits "needs re-validation". |
| BR-09 | Project content is sent only to the Provider selected for that Project. |
| BR-10 | The Proposer cannot see the Held-out Set. An edit must not lower Held-out scores to be retained. `[PROPOSED]` |
| BR-11 | A Rolled-back edit is kept in the SIM with the reason it failed. Failures are knowledge. |

---

## 7. Major Flows and Edge Cases

**7.1 First run.** Install, launch, no account. Create a Project, connect a Provider (FR-03 or FR-04), start a session.

**7.2 Provider switch.** Owner changes a Project's Provider. Project Memory is unchanged. SIM records tied to the old model are marked "needs re-validation" (BR-08). Edge: the new Provider is unreachable, so the Project keeps the old one and says so.

**7.3 One self-improvement round.** Evaluator scores the Revision. Proposer reads traces and SIM, proposes edits. Selector screens them. Each survivor gets a SIM record, then runs in the Sandbox. If it improves the target metric without lowering Held-out scores, it is retained as Revision n+1 and appears in the Review Queue. Otherwise nothing changes. Edge: no candidate passes, so the harness stays on Revision n and the round is still logged.

**7.4 Automatic Rollback.** A retained edit later regresses or trips a guard. Rollback returns to Revision n, the failure and reason are written to the SIM (BR-11), and the owner sees it in the Review Queue.

**7.5 Owner review.** Owner opens the Review Queue, reads the SIM record and diff, then Accepts, Revises or Rejects. Reject reverts. The decision is recorded as made by the owner.

**7.6 Crash during apply.** On restart the harness is on the last fully retained Revision. Any half-run Sandbox trial is discarded and noted.

**7.7 A self-edit touches the Protected Core.** Refused. A refusal record is written.

**7.8 Disk full or locked file.** The operation fails whole. No partial record. The owner is told.

---

## 8. Acceptance Criteria

Each is Given / When / Then. EP/BVA test design is expected in each slice's plan.

**AC-03-01 (FR-03, 06)** Given a valid cloud key, when the owner saves it, then a test session succeeds and a search of every Project file, log and export finds no trace of the key.
**AC-03-02 (FR-03)** Given an invalid key, when the owner saves it, then the error is shown and nothing is stored.
**AC-04-01 (FR-04)** Given a Local Micro Model is installed, when the owner connects it, then a test session completes with the network disabled.
**AC-05-01 (FR-05)** Given Project A uses a cloud Provider and Project B a local model, when both run, then A's content is never sent to B's Provider and vice versa.
**AC-05-02 (FR-05, BR-08)** Given a Project with SIM records, when the Provider is switched, then no record is lost and affected edits are marked "needs re-validation".
**AC-08-01 (FR-08)** Given a new Project, when created, then the Project Memory files exist in the agreed structure and open as plain text.
**AC-09-01 (FR-09)** Given a plan is edited, when saved, then the prior version is still readable and the new one has a new version number.
**AC-11-01 (FR-11)** Given Revision n, when an edit is retained, then Revision n+1 exists and Revision n is byte-for-byte unchanged.
**AC-14-01 (FR-14)** Given no candidate beats the current Revision, when the Selector finishes, then the harness is unchanged and the round is logged.
**AC-15-01 (FR-15, BR-04)** Given a Candidate Edit with no SIM record, when it is submitted to the Sandbox, then it is refused.
**AC-15-02 (FR-15)** Given retained edits, when the SIM is read, then each shows rationale, expected effect, observed result, evaluation context and evidence source.
**AC-16-01 (FR-16, BR-02)** Given a candidate that lowers a guarded metric in the Sandbox, when evaluated, then it is not retained and the live harness is unchanged.
**AC-16-02 (FR-16)** Given a retained edit that later regresses, when detected, then Rollback happens with no owner action and the reason is in the SIM.
**AC-17-01 (FR-17, BR-01)** Given auto-applied edits, when the owner opens the Review Queue, then each shows its diff and SIM record and its decision state is **Pending**.
**AC-17-02 (BR-01)** Given a Pending edit, when no person acts, then it stays Pending forever. No component changes it.
**AC-17-03 (FR-17)** Given a Rejected edit, when confirmed, then the harness returns to the prior Revision.
**AC-BR03-01 (BR-03)** Given a candidate that modifies a Protected Core file, when submitted, then it is refused and a refusal record is written.
**AC-BR10-01 (BR-10)** Given a Proposer run, when it executes, then it has no read access to the Held-out Set (verified by test).
**AC-NFR04-01 (NFR-04)** Given a forced crash mid-apply (failure injection), when restarted, then the harness is on the last fully retained Revision and no partial file exists.
**AC-20-01 (FR-20)** Given an Evaluator run, when finished, then all three metrics and cost are recorded for that Revision.

---

## 9. Removed or Superseded Requirements

| Item | Why | Date |
|---|---|---|
| Per-edit owner approval before apply | Owner chose sandbox auto-apply with rollback and review afterwards. | 2026-11-27 |
| macOS and Linux support in v1 | Owner chose Windows 11 only. | 2026-11-27 |
| Harness asks owner to choose its features | Owner instructed: the interviewer derives features, owner supplies goals and constraints. Recorded as a process rule in `AGENTS.md` §11. | 2026-11-27 |

---

## 10. Open Questions and Unresolved Items

Not decided. Do not fill by guessing (BR-07). The three that block the most are **OQ-01, OQ-08 and OQ-07**.

| ID | Question | Blocks |
|---|---|---|
| **OQ-01** | Does the harness also **run requirements interviews for the owner's other projects** (FR-22), or was the interview only to specify the harness itself? | FR-22, scope |
| OQ-02 | Product name. | Packaging |
| OQ-03 | Open-source licence (MIT, Apache-2.0, GPL...). | Repo, NFR-08 |
| OQ-04 | Desktop shell technology (see ADR-006). | Architecture |
| OQ-05 | Which cloud providers in v1, and via which API styles? | FR-03 |
| OQ-06 | Which local model runtime (bring-your-own such as Ollama, or bundled)? | FR-04 |
| **OQ-07** | What does the harness give the Policy Model as **tools**, and what sandbox technology on Windows isolates them? | FR-07, FR-16 |
| **OQ-08** | What are the **Evolve Set and Held-out Set**, who writes them, and how large? RSI cannot run without an Evaluator. | FR-12, FR-14 |
| OQ-09 | Ranking of the three quality metrics (gaps, rework loops, cost). Owner said "later". | FR-20, Selector |
| OQ-10 | Rollback triggers and thresholds; time to roll back. | FR-16, NFR-05 |
| OQ-11 | SIM record granularity and retention. | FR-15 |
| OQ-12 | Installer, code signing and auto-update for public release. | FR-01 |
| OQ-13 | Telemetry: default none. Any opt-in crash reporting? | NFR-02 |
| OQ-14 | Performance and minimum hardware targets for local models. | NFR-09 |
| OQ-15 | May the Optimizer improve its own Proposer or Selector (second-order RSI)? v1 assumes no. | BR-03 |
| OQ-16 | Several AI agents working in parallel on one Project? | FR-07 |
| OQ-17 | What counts as a "micro" model (parameter or memory cap)? | FR-04 |
| OQ-18 | Languages and locales for the UI. | UI |
| OQ-19 | Retention and disk limits for append-only history and traces. | BR-05 |
| OQ-20 | Public-user skill level: is a non-developer audience in scope? | UX |
| OQ-21 | Accessibility level (e.g. WCAG target). | NFR-10 |
| OQ-22 | How the owner's "SIM" maps to the cited paper: confirm it is *Self-Improvement Memory* (arXiv 2611.18856). | Whole SIM design |

---

## 11. Constraints and Exclusions

- Windows 11 only for v1. Free and open source. `[OWNER]`
- Local-first. No telemetry by default.
- Model weights are never trained or modified.
- No feature may require an account or a paid service from the project itself.
- Reference-project governance is binding for process: AI agents never record Human Decisions, never edit this PRD silently, and never guess open items.

---

## 12. Summary of Changes in This Revision
First draft. Built from owner interview rounds 1 to 3 (`docs/interview/interview-log.md`) and the reference project's structure.
