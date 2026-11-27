# ADR-003: API keys only in the Windows secret store

| Field | Value |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-11-27 |
| **Related** | PRD FR-06, BR-06, NFR-03 |

## Context
The app is for public release. Leaked keys are a serious harm and would be easy to cause by writing keys into project files, logs or SIM records.

## Decision
Store keys only in the Windows secret store (Credential Manager, DPAPI-backed). Provider adapters request a key at call time. Redact keys from every log. Exports exclude secrets. Keys never enter model context: the agent is given capabilities (a tool that can call a Provider), not credentials.

## Alternatives considered
Keys in a config file (leaks into backups and git). Keys in the project folder (shared by export).

## Trade-offs
Keys are tied to the Windows user; moving to another PC needs re-entry.

## Open points
The exact API used depends on the shell choice (OQ-04).

## Verification
AC-03-01, plus a leak test that searches every file, log and export.
