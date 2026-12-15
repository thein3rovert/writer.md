---
id: TASK-20
title: Auto-sync all feature questions into a fenced index inside 03-decisions.md
status: Done
assignee: []
created_date: '2026-12-15T11:24:00Z'
updated_date: '2026-12-15T11:32:00Z'
labels:
  - cli
  - markdown
  - lifecycle
dependencies: []
modified_files:
  - src/markdown.rs
  - src/lifecycle.rs
  - src/linter.rs
  - src/editor.rs
  - src/cli.rs
  - src/reader.rs
  - tests/cli_lifecycle.rs
  - README.md
priority: medium
type: feature
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Maintain a single-source-of-truth, auto-synced `<!-- WRITER:QUESTIONS-INDEX START/END -->` rollup block inside `03-decisions.md` (`## Questions | Open Questions`) that aggregates all questions from `features/*/implementation.md` as collapsible `<details><summary>` entries with clickable `[[features/<slug>/implementation|<slug>]]` source links, kept in sync automatically on feature `question add`/`resolve` and on demand via `writer question sync`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `extract_questions` skips content inside `<!-- WRITER:QUESTIONS-INDEX START --> ... <!-- WRITER:QUESTIONS-INDEX END -->` so synced feature questions in `03-decisions.md` are never double-counted by `status`, `question list`, or `question resolve`
- [x] #2 `writer question sync` regenerates the `### Feature Questions | Synced Index` block inside `03-decisions.md` from all `features/*/implementation.md` notes, sorted open (`high` then `low`) before resolved, with `[[features/<slug>/implementation|<slug>]]` source links, `**Why:**`, and `**Answer:**` details
- [x] #3 `writer question add --feature` and `writer question resolve --feature` automatically refresh the synced index in `03-decisions.md` (without failing the feature write if `03-decisions.md` has unrelated pre-existing lint errors), and project-wide `writer question add` inserts new questions above the synced index block
- [x] #4 Unit and CLI integration tests verify zero double-counting, index generation/updates/removal, project-wide insertion order, `writer question sync` output modes, and strict AST lint compliance
- [x] #5 `writer question add` requires `--reason`, and new `question-structure` AST rule (default `error`, TOML-configurable) flags any question missing a collapsible `<details><summary>` block or a `**Why:**` reason
- [x] #6 New `questions-index-sync` check rule (default `error`, TOML-configurable) flags any feature question in `features/*/implementation.md` that is missing or out of sync with the synced index in `03-decisions.md`, directing the user to run `writer question sync`
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `src/markdown.rs`: define `QUESTIONS_INDEX_START` / `QUESTIONS_INDEX_END` markers, skip lines between them in `extract_questions`, and parse legacy ` — Resolved (YYYY-MM-DD): <answer>` suffix into clean `text` + `answer`.
2. Update `src/lifecycle.rs`: add `QuestionsSyncResult` and `sync_questions_index` to render and upsert (or remove when empty) the fenced `### Feature Questions | Synced Index` block inside `03-decisions.md` `## Questions | Open Questions`; insert new project-wide questions before the marker block when present; auto-sync `03-decisions.md` after feature `add_question` and `resolve_question`.
3. Update `src/cli.rs` and `src/reader.rs`: add `QuestionAction::Sync` subcommand (`writer question sync` with `--plain`/`--json`), report sync status on `question add`/`resolve`, and update `agent_instructions`.
4. Add unit and CLI integration tests covering zero double-counting, sync, auto-sync, project-wide insertion above index, and strict lint check.
5. Run `cargo test`, `cargo clippy`, reinstall `writer`, update `README.md` & `sk-writer-md`, document & finish `15-synced-questions-index`, finalize TASK-20, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented fenced Feature Questions rollup inside 03-decisions.md (auto-synced on feature question add/resolve and via writer question sync), zero double-counting skip logic in extract_questions, required --reason on writer question add, question-structure AST rule (requiring collapsible <details> + **Why:**), and cross-file questions-index-sync rule in check_notes flagging any feature question missing or out of sync in 03-decisions.md. Verified 52/52 tests passing, zero clippy warnings, updated release binary, and strict pass across 49 writer.md vault files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added auto-synced Feature Questions index inside 03-decisions.md (writer question sync), required --reason on writer question add, and enforced question-structure and questions-index-sync rules (now 15 total lint rules). Verified with 52 passing tests, zero clippy warnings, reinstalled binary, updated docs and skill, and strict check across 49 vault files.
<!-- SECTION:FINAL_SUMMARY:END -->
