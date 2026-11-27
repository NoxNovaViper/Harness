# ADR-006: Desktop shell for SmartAi (revised v03)

| Field | Value |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-11-27 |
| **Related** | PRD OQ-04, NFR-01, NFR-14 (light footprint), FR-01 |

## Context
SmartAi is a private Windows 11 `.exe` for an owner with an 8 GB laptop. It must stay light and keep all data local. The owner pointed to the open-source designs of Claude Code and Codex CLI as the reference for how an agent harness is built.

## Decision
Build with **Tauri 2**: a Rust core (agent loop, policy engine, sandbox, event log, llama.cpp embedding) and a React UI. The owner already works in React and Node. Rust suits the sandbox, file safety and local model embedding, and Tauri apps are far lighter than Electron.

## Alternatives considered
Electron (heavier RAM use, but all JavaScript, so the simplest if Rust proves a burden). A pure terminal app (matches Claude Code, but the owner asked for an `.exe` app with review screens).

## Trade-offs
Rust has a learning curve. Mitigation: AI agents write most of it under the AGENTS.md rules, and Electron stays as the fallback.

## Open points
Confirm with the owner. Verify Windows sandbox options when building (ADR-011).

## Verification
Smoke test: app installs and starts on the owner's laptop within an acceptable memory footprint (target undefined, OQ-14).

## Amendment v04 (2026-11-27, interviewer proposal, owner approval pending)
Owner said "start building". The build machine (a Linux cloud container) cannot run or package a Windows window, and the owner knows JavaScript, not Rust. So the **core is written in TypeScript on Node 22** (a plain library with tests, no UI dependency), and the window shell comes after it. Shell options, both proposed: **Electron** (all JavaScript, `electron-builder` makes the Windows `.exe`; heavier on RAM) or **Tauri 2** (lighter, but needs a Rust toolchain and a Rust or sidecar bridge to this core). Default if the owner does not choose: Electron, because it is the shortest path to a working `.exe` on an 8 GB laptop, and the core stays reusable either way. This changes the earlier "Rust core" proposal and needs the owner's OK (OQ-04).


## Amendment v05 (2026-11-27)
Owner asked in chat to use Rust instead of the TypeScript core. The H-01 core was ported to Rust (`crates/core`, workspace at the repo root) with the same 11 tests. This restores the Decision above: Rust core, Tauri 2 shell, React UI. The v04 amendment (TypeScript core, Electron default) is superseded; v04 text is kept in `docs/history/ADR-006-v04.md`. Status stays Proposed and the shell choice stays pending the owner's explicit confirmation of Tauri 2 (OQ-04).


## Amendment v06 (2026-11-27)
The interviewer proposed starting the Tauri 2 window shell; the owner replied "sure" in chat. Built: a React UI (`src/`) and a thin Tauri layer (`src-tauri/`) that forwards to `smartai_core::api` (`crates/core/src/api.rs`), so the logic is tested without the Tauri toolchain. The web view has no file-system or shell permission; it can only call six commands and the folder picker. Windows installer target is NSIS (per-user install, no admin rights), built by CI. Status stays Proposed: a chat "sure" is not a recorded decision on OQ-04, and nothing has yet been run on the owner's laptop (memory footprint target is still undefined, OQ-14).
