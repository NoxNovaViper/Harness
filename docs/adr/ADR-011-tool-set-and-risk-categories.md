# ADR-011: Tool set and risky-action categories modelled on Claude Code and Codex CLI

| Field | Value |
|---|---|
| **Status** | Proposed (owner chose "the ones Claude Code or Codex use") |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-17, FR-18, FR-19, FR-38, BR-13, OQ-07, OQ-27 |

## Context
The owner wants SmartAi to use the same kind of tools and permissions as Claude Code and Codex CLI, and believes open code exists to follow.

## Decision
**Tools (v1):** read file, write file, edit file, search files (glob and grep), run shell command, fetch web page, web search. **Later:** browser control (RM-03 area). Keep the set small and well described.

**Risky actions (always ask, every time, BR-13):** shell commands; writing or editing outside the project folder; deleting (to Safe Trash by default); installing software; network access other than to the approved Provider; any action outside the sandbox. **No ask:** read-only actions inside the project folder, and writes to the project's own scratch area.

**Sandbox:** isolate shell and file tools to the project folder. Use Codex CLI's open-source approach as the reference. Its exact Windows mechanism must be verified against the current code when building; this ADR does not assert it.

## Alternatives considered
Inventing a custom tool set (more work, less proven). A larger tool set (more risk and more tokens).

## Trade-offs
Asking every time is slower; that is the owner's choice. A small tool set limits what the AI can do until browser control is added.

## Open points
The exact per-tool policy rules, and the sandbox mechanism on Windows (to verify).

## Verification
AC-19-01, AC-20-01, AC-18 tests: out-of-project writes are refused or ask; Risk Gate asks again on repeat.
