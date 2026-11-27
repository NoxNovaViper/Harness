# ADR-008: Risk Gate asks every time; reversibility labelled; Safe Trash

| Field | Value |
|---|---|
| **Status** | Proposed (owner-chosen: ask before any risky action, every time) |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-18, FR-19, FR-20, BR-13, BR-18, OQ-27 |

## Context
The owner wants to be asked before every risky action. A prompt is far more useful if it says whether the action can be undone, and deletions are the clearest case of irreversible harm.

## Decision
A policy engine checks every tool call and logs it. Risky actions stop at the Risk Gate, which states what will happen, why, and whether it can be undone. There is no remembered 'always allow' in v1. Deletes move to a restorable Safe Trash; permanent deletion is a separate, distinctly labelled gate. The Risk Gate is in the Protected Core. (The reversibility label and Safe Trash were proposed by the interviewer; owner confirmation pending.)

## Alternatives considered
Per-session allow lists (declined: owner said every time). Auto-allow inside a project folder (declined). Permanent deletes by default (rejected for safety).

## Trade-offs
More prompts and slower flow. That is the owner's chosen trade.

## Open points
The exact risky-action list (OQ-27).

## Verification
AC-19-01, AC-20-01.
