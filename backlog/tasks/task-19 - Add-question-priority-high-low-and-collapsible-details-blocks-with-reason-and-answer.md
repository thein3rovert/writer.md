---
id: TASK-19
title: >-
  Add question priority (high/low) and collapsible details blocks with reason
  and answer
status: Done
assignee: []
created_date: '2026-12-15T11:12:00Z'
updated_date: '2026-12-15T11:17:00Z'
labels:
  - cli
  - markdown
  - lifecycle
  - reader
dependencies: []
modified_files:
  - src/markdown.rs
  - src/lifecycle.rs
  - src/reader.rs
  - src/cli.rs
  - tests/cli_lifecycle.rs
  - README.md
priority: medium
type: feature
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Upgrade `writer question add`, `writer question resolve`, and `writer question list` to use collapsible `<details><summary>` blocks carrying priority (`high` or `low`, default `low`), optional `**Why:**` reason, and in-block `**Answer (YYYY-MM-DD):**` upon resolution while preserving full backward compatibility with existing `- [ ]` / `- [x]` checklist questions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `writer question add` accepts `--priority <high|low>` (default `low`) and optional `--reason <text>`, writing a collapsible `<details><summary>[ ] [<priority>] <question></summary>` block with `**Why:** <reason>` when provided
- [x] #2 `writer question resolve` marks `<details>` questions `[x] ... (Resolved YYYY-MM-DD)` and appends `**Answer (YYYY-MM-DD):** <answer>` inside the collapsible block (while still resolving legacy `- [ ]` checklist questions in place)
- [x] #3 `writer question list` parses both `<details>` and legacy `- [ ]`/`- [x]` questions, shows priority/reason/answer, sorts high-priority items first within each group, and supports `--priority <high|low>` filtering across grouped, `--plain`, and `--json` outputs
- [x] #4 Unit and CLI integration tests verify `<details>` creation/resolution, priority defaults and sorting, `--priority` filter, `--reason` + answer rendering, legacy `- [ ]` compatibility, and strict AST lint compliance
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `src/markdown.rs`: add `QuestionPriority` (`High`, `Low`, default `Low`, deriving `clap::ValueEnum`), extend `QuestionItem` and `OpenQuestion` with `priority` (`reason`, `answer`, `end_line`, `is_details_block` on `QuestionItem`), and update `extract_questions` to parse both `<details><summary>` blocks and legacy `- [ ]`/`- [x]` lines while skipping fenced code blocks.
2. Update `src/lifecycle.rs`: extend `add_question` with `priority` and `reason` to render `<details><summary>` blocks; update `resolve_question` to resolve `<details>` blocks in place (flip `[ ]` -> `[x]`, append `(Resolved YYYY-MM-DD)`, insert `**Answer (YYYY-MM-DD):** <answer>` before `</details>`) while preserving legacy `- [ ]` resolution.
3. Update `src/reader.rs`: extend `list_questions` and `QuestionListReport` with optional `priority: Option<QuestionPriority>` filter, high-priority count, and high-first sorting within groups; update `agent_instructions`.
4. Update `src/cli.rs`: add `--priority` and `--reason` to `QuestionAction::Add`, add `--priority` to `QuestionAction::List`, and render priority + reason/answer cleanly in grouped, `--plain`, `--json`, and `status` outputs.
5. Update and expand unit and CLI integration tests; run `cargo test`, `cargo clippy`, reinstall binary, verify live on `writer.md` and `ztp`, update `README.md` and `sk-writer-md`, document & finish `14-prioritized-collapsible-questions`, finalize TASK-19, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented collapsible <details><summary> question blocks with QuestionPriority (high/low, default low), optional --reason (**Why:**), in-place resolution adding (Resolved YYYY-MM-DD) and **Answer (YYYY-MM-DD):**, high-first sorting, and --priority filtering on writer question list while preserving full backward compatibility with legacy - [ ] / - [x] checklists. Verified 49/49 tests passing, zero clippy warnings, updated release binary, and strict pass across 46 writer.md vault files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added high/low priority (default low) and universal collapsible <details><summary> question blocks with Why and Answer sections across question add, resolve, and list, keeping full backward compatibility with existing - [ ] checklists. Verified with 49 passing tests, clean clippy, reinstalled binary, updated docs and skill, and strict check across 46 vault files.
<!-- SECTION:FINAL_SUMMARY:END -->
