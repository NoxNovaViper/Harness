# Interview log (preserved verbatim)

Raw owner answers are kept as given. The AI interviewer never edits them.

## Opening request (owner)
Wants an `.exe` app on their PC, built in collaboration with AIs. There must be a **harness** where the owner puts a **micro AI or an API key**. Supplied an example project ("ISE Catalogue") as the model for how requirements are elicited and how data is kept and preserved. Asked to be grilled so the interviewer can make the required PRDs and deliver them in a zip.

## Round 1
| Question | Owner answer |
|---|---|
| What is the .exe for? | "no, i meant u interview me and collect these things from the info, the app is only a harness a .exe that runs on current high end techniques like the latest sim by google etc" |
| How does the AI plug in? | Both, switchable per project |
| Where should data be kept and preserved? | No preference |

Interpretation: the interviewer elicits requirements; the product is a thin harness; Provider is cloud key or local model, switchable per project. Storage left to the interviewer (recorded as ADR-001, Proposed).

## Round 2
| Question | Owner answer |
|---|---|
| What do you mean by "runs on the latest sim by Google etc"? | "SIM the technique of RSI on the harness, its clarified by deep minds new reasrch paper" |
| Beyond eliciting and storing requirements, what should the harness do? | "im asking U to elicit requirements to make the harness, not the fucking harness unless its part iof the grilling session, dont ask me for the features of the app" |
| Who uses the harness? | Anyone: may release publicly |

Interpretation: SIM = Self-Improvement Memory for recursive self-improvement of the harness (identified as the Google DeepMind / Google Cloud AI paper, arXiv 2611.18856; confirmed as OQ-22). Process rule: **do not ask the owner to choose features; ask goals and constraints** (AGENTS.md section 11). The question of whether the harness itself should interview users on other projects is left open as OQ-01.

## Round 3
| Question | Owner answer |
|---|---|
| When the harness improves itself, what should "better" mean? | All of these (fewer late requirement gaps, less rework, lower cost), ranked by the owner later |
| How much freedom may the harness have to change itself? | May auto-apply in a sandbox with automatic rollback, and the owner reviews afterwards |
| v1 scope for public release? | Windows 11 only for v1, free and open source |

## Decisions recorded from the interview
| ID | Decision | Source |
|---|---|---|
| D-01 | Harness `.exe`, Windows 11 only for v1 | Round 3 |
| D-02 | Free and open source | Round 3 |
| D-03 | Provider is cloud key or local micro model, switchable per Project | Round 1 |
| D-04 | RSI with Self-Improvement Memory is a core requirement | Round 2 |
| D-05 | Auto-apply in sandbox, automatic rollback, review afterwards | Round 3 |
| D-06 | Three quality goals recorded; ranking later | Round 3 |
| D-07 | Public release, any user | Round 2 |
| D-08 | Interviewer derives features; owner gives goals and constraints | Round 2 |

---
## Round 4 (shortlist and shaping questions)
Owner's reaction to the tiered shortlist: "all these sound good, remove the money one since ill use only free models/keys only or rather rework it for free tiers instead". (Round 5 was re-asked afterwards; the pasted message did not answer it.)

| Question | Owner answer |
|---|---|
| What is the main work the harness will actually run day to day? | All of these (coding, requirements/docs/planning, general personal tasks) |
| How many AIs should work on one project at once? | "for now 1" |
| Default when an AI wants to do something risky? | Ask me before any risky action, every time |

## Round 5 (re-asked as round 6 below)
Not answered in the form asked; folded into round 6.

## Round 6
| Question | Owner answer |
|---|---|
| Where should the self-improvement loop get the tasks it scores itself on? | "the way the deepmind research paper descrinbed it i guess" |
| Should lessons carry over to other projects? | "yes since sim should be a core part of the harness, it gets smarter" |
| When a free-tier quota runs out mid-task? | "fallback to a micro model or switch to another free key, it can ask me" |

## Decisions recorded from rounds 4 to 6
| ID | Decision | Source |
|---|---|---|
| D-09 | Shortlist tiers approved; money budget reworked into a free-tier Quota Guard | Round 4 |
| D-10 | Work types: coding, requirements/docs/planning, general personal tasks | Round 4 |
| D-11 | One AI at a time in v1 | Round 4 |
| D-12 | Risk Gate asks before every risky action, every time | Round 4 |
| D-13 | Free models, keys and tiers only; the product never spends money | Round 4 |
| D-14 | Self-improvement tasks follow the paper's Benchmark structure | Round 6 |
| D-15 | Lessons carry across projects (Global SIM); mechanism open (OQ-23) | Round 6 |
| D-16 | On quota exhaustion: another free key or the micro model, asking when ambiguous | Round 6 |

## Interviewer notes
- The reversibility label on the Risk Gate and the Safe Trash default were proposed by the interviewer, following the owner's "ask me every time". The owner has not yet confirmed them explicitly.
- The paper's effect sizes are modest, so the PRD says "measured improvement", not "gets smarter".

## Round 7
Owner: "dont overcomplicate, the improvement i speak of is general to every ai, baiscally better performancea, u can for now decide the optimal mode for that,its evaluation means"

| ID | Decision | Source |
|---|---|---|
| D-17 | Evaluation mode delegated to the interviewer: model-agnostic fixed practice suite, pass-rate scoring, automatic checks first, micro-model judge for leftovers, per-model scores vs Seed. Status: [PROPOSED], owner delegated, not explicitly confirmed. | Round 7 |

Owner: "no small ai, i aint runnin that micro ai as the eval for now"

| ID | Decision | Source |
|---|---|---|
| D-18 | No micro-model judge in v1. Evaluator uses automatic checks only. Amends D-17. | Round 7 |

## Round 8 (owner answers to the open list)
Owner: tools, risky actions, desktop framework: "the ones which claude code or codex utilize, im sure there is open code for how to make this". Global SIM: "its 2 tiered a general improvement overall and a project based specialized one, also for the testing, ... itll use the ai which im running itself, after every prompt code end etc it asks it uses the SIM record of what it did and how and can it improve, and decides whether to update the local project mem or the global mem or preserve the stuff in them". Self-edits vs Risk Gate: "yes". Fallback order: "yes". Providers: "gemmin api keys or openrouter keys"; micro: "ig around 100 mb in ram running is the max". Name and release: "its priveate, its name is SmartAi, the rest can be decided by u based on my prior ans".

| ID | Decision | Source |
|---|---|---|
| D-19 | Tools and risky actions follow Claude Code and Codex CLI (ADR-011) | Round 8 |
| D-20 | Desktop framework delegated; proposed Tauri 2 (ADR-006) | Round 8 |
| D-21 | Two-tier SIM; Reflection after each prompt/task decides Project, Global, or unchanged | Round 8 |
| D-22 | Evaluation by the running AI in a read-only session; supersedes the practice-suite design | Round 8 |
| D-23 | Self-edit auto-apply and Risk Gate are separate; self-edits can never loosen the Risk Gate | Round 8 |
| D-24 | Fallback order: another free key, then micro model | Round 8 |
| D-25 | Providers: Gemini and OpenRouter free keys; micro model about 100 MB RAM | Round 8 |
| D-26 | Name SmartAi; private, not for public release | Round 8 |
| D-27 | Remaining release details (licence, installer, telemetry, retention, language, accessibility, audience) decided by the interviewer, marked Proposed | Round 8 |

## Interviewer notes
- "Private" was read as: not released publicly, so no open-source licence. Correct this if you meant only a private repository.
- Reflection after every prompt roughly doubles free-tier requests (OQ-29). About 100 MB of RAM is too small for a useful LLM (OQ-31).

## Round 9
Owner attached the SIM report and loop diagram: "thsi si what i wnat as sim".

| ID | Decision | Source |
|---|---|---|
| D-28 | SIM follows the report and diagram: root-cause grouped log of accepted edits with predicted/fixed/missed and provenance, read by Proposer and Selector only. [OWNER] | Round 9 |
| D-29 | Reflection (D-21) feeds this loop; model-switch checks use a Replay Set. [PROPOSED] OQ-32 | Round 9 |
