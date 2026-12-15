---
id: TASK-18
title: Add dedicated writer question list command with filtering
status: Done
assignee: []
created_date: '2026-12-15T09:18:00Z'
updated_date: '2026-12-15T09:22:00Z'
labels:
  - cli
  - reader
  - dx
dependencies: []
modified_files:
  - src/markdown.rs
  - src/reader.rs
  - src/cli.rs
  - tests/cli_lifecycle.rs
  - README.md
priority: medium
type: feature
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a dedicated `writer question list` subcommand so users and agents can inspect open (and optionally resolved) questions across the project or filtered to a specific feature or project-wide 03-decisions.md, with default grouped, `--plain`, and `--json` output.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `writer question list` lists all open questions across `03-decisions.md` and `features/*/implementation.md` in grouped human-readable, `--plain`, and `--json` formats
- [x] #2 Supports `--feature <slug>` (resolving unnumbered shorthands), `--project-only` (`03-decisions.md` only), `--all` (open + resolved), and `--resolved` (resolved only) filters
- [x] #3 Unit and CLI integration tests cover open/resolved extraction, `--feature`, `--project-only`, `--all`, `--resolved`, `--plain`, `--json`, and missing feature error handling
- [x] #4 Docs (`writer instructions`, `README.md`, `sk-writer-md`, and vault feature docs) reflect `writer question list`
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `src/markdown.rs`: add `QuestionItem` and `extract_questions` parsing both open (`- [ ]`) and resolved (`- [x]`/`- [X]`) items in question sections while skipping fenced code blocks.
2. Update `src/reader.rs`: add `QuestionFilter`, `QuestionListReport`, and `list_questions` supporting all, `--feature <slug>`, and `--project-only`, plus update `agent_instructions()`.
3. Update `src/cli.rs`: add `QuestionAction::List` with `--feature`, `--project-only`, `--all`, `--resolved`, and `--plain` (plus global `--json`), and implement `run_question` handler.
4. Add unit tests in `src/markdown.rs` and CLI integration tests in `tests/cli_lifecycle.rs`.
5. Run `cargo test`, `cargo clippy`, reinstall `writer`, verify live on `writer.md` and `ztp`, update `README.md` and `sk-writer-md`, document & finish `13-question-list` via `writer`, finalize TASK-18, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented dedicated writer question list command with --feature (supporting unnumbered shorthands), --project-only, --all, --resolved, --plain, and --json. Added fence-aware extract_questions in src/markdown.rs and list_questions in src/reader.rs. Verified 48/48 tests passing, clean clippy, reinstalled binary, live check on ztp (32 total: 8 open, 24 resolved), and strict pass across 43 writer.md vault files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added writer question list with feature/project/state filtering and grouped, plain, and JSON output formats. Verified with 48 passing tests, zero clippy warnings, updated release binary, live test against ztp, updated docs and skill, and strict check across 43 vault files.
<!-- SECTION:FINAL_SUMMARY:END -->
