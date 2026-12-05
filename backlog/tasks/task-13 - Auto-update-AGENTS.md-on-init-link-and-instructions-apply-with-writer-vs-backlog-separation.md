---
id: TASK-13
title: >-
  Auto-update AGENTS.md on init --link and instructions --apply with writer vs
  backlog separation
status: Done
assignee: []
created_date: '2026-12-05T17:57:00Z'
updated_date: '2026-12-05T18:01:00Z'
labels:
  - cli
  - agents
  - dx
dependencies: []
modified_files:
  - src/reader.rs
  - src/scaffold.rs
  - src/cli.rs
  - tests/cli_scaffold.rs
  - AGENTS.md
priority: high
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Repos initialized with `writer init --link` often already contain an `AGENTS.md` file managed by `backlog.md`. Updating `AGENTS.md` automatically (via fenced `<!-- WRITER.MD GUIDELINES START/END -->` markers) preserves existing `backlog.md` instructions while ensuring every agent uses the `writer` CLI for reading and updating documentation instead of the `backlog.md` document section.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `writer init <slug> --link` creates or updates `AGENTS.md` in the repository with a fenced `<!-- WRITER.MD GUIDELINES START -->` ... `<!-- WRITER.MD GUIDELINES END -->` block while preserving existing content such as `backlog.md` guidelines (with `--no-agents` opt-out)
- [x] #2 `writer instructions --apply` creates or idempotently updates the fenced `WRITER.MD GUIDELINES` block in `AGENTS.md` (with optional `--file <path>`) without duplicating or disturbing surrounding content
- [x] #3 The injected guidelines explicitly instruct agents to always use `writer` CLI for reading and writing project documentation and not to use `backlog.md` documents (`backlog doc`) for documentation
- [x] #4 Unit and CLI integration tests verify creating new `AGENTS.md`, appending to an existing `AGENTS.md` containing `backlog.md` guidelines, idempotent re-updates, and `--no-agents` opt-out
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `agent_instructions()` in src/reader.rs with `<!-- WRITER.MD GUIDELINES START/END -->` markers, version header, `<CRITICAL_INSTRUCTION>` block, and explicit guidance requiring `writer` CLI for all documentation reads/writes instead of `backlog.md` docs (`backlog doc`).
2. Add `apply_agents_guidelines(path: &Path) -> Result<AgentsUpdateResult>` helper in src/scaffold.rs that creates `AGENTS.md` if absent, replaces the existing fenced `WRITER.MD GUIDELINES` block in place if present, or appends it cleanly while preserving all surrounding content (including `backlog.md` blocks).
3. Wire `writer init --link` to automatically update/create `AGENTS.md` (with `--no-agents` opt-out) and add `writer instructions --apply [--file <path>]` so existing repos can inject/update `AGENTS.md` anytime.
4. Add unit and CLI integration tests covering new `AGENTS.md`, appending to an existing `backlog.md` `AGENTS.md`, idempotent re-runs, and `--no-agents`.
5. Run cargo test, cargo clippy, reinstall `writer`, run `writer instructions --apply` on this repo, document & finish `agents-integration` via `writer`, finalize TASK-13, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented fenced `WRITER.MD GUIDELINES` auto-injection in `AGENTS.md` via `writer init --link` (with `--no-agents` opt-out) and `writer instructions --apply [--file <path>]`, preserving existing `backlog.md` blocks and explicitly instructing agents to use `writer` CLI instead of `backlog doc` for all documentation reads/writes. Verified 40 passing tests, zero clippy warnings, updated release binary, applied to this repo AGENTS.md, and passed `writer check --strict` across all 28 vault files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added automatic fenced AGENTS.md integration on `writer init --link` (with `--no-agents` opt-out) and `writer instructions --apply`, preserving existing `backlog.md` guidelines and establishing clear separation between `backlog` (tasks) and `writer` (all documentation reads and writes). Verified with 40 passing tests, clean clippy, reinstalled binary, and strict project check.
<!-- SECTION:FINAL_SUMMARY:END -->
