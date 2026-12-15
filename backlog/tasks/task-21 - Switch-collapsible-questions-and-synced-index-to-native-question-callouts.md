---
id: TASK-21
title: >-
  Switch collapsible questions and synced index to native > [!question]-
  callouts
status: Done
assignee: []
created_date: '2026-12-15T11:39:00Z'
updated_date: '2026-12-15T11:42:00Z'
labels:
  - cli
  - markdown
  - linter
  - obsidian
dependencies: []
modified_files:
  - src/markdown.rs
  - src/linter.rs
  - src/lifecycle.rs
  - src/reader.rs
  - tests/cli_lifecycle.rs
  - README.md
priority: high
type: bug
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Obsidian does not render Markdown formatting (**bold**, paragraph breaks) or clickable [[wikilinks]] inside raw HTML <details> blocks. Switch `writer question add`, `writer question resolve`, and `writer question sync` to emit native collapsible `> [!question]-` callouts (adding `question` to `approved_callouts` and exempting question callouts from `section-length`), while continuing to parse `<details><summary>` and legacy `- [ ]` questions cleanly.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `writer question add` emits collapsible `> [!question]-` callouts with priority pill (`` `[high]` ``/`` `[low]` ``) and `> **Why:** <reason>`, and `writer question resolve` updates callout headers with `` `[resolved]` `` and appends `> **Answer (YYYY-MM-DD):** <answer>`
- [x] #2 `writer question sync` renders `> [!question]-` callouts inside `03-decisions.md` with real Markdown formatting and clickable `[[features/<slug>/implementation|<slug>]]` source links
- [x] #3 `extract_questions` parses `> [!question]-` callouts, `<details><summary>` blocks, and legacy `- [ ]` checklists seamlessly, and `LintConfig::default()` includes `question` in `approved_callouts` while exempting `question` callouts from `section-length`
- [x] #4 All unit and CLI integration tests pass with zero clippy warnings and strict vault check passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `src/markdown.rs`: replace `is_details_block: bool` with `QuestionFormat` (`Callout`, `Details`, `LegacyChecklist`) and parse `> [!question]-` / `> [!question]+` callouts (open + resolved, priority, Why, Answer) alongside `<details>` and legacy `- [ ]`.
2. Update `src/linter.rs`: add `"question"` to `LintConfig::default().approved_callouts`, skip `question` callout words in `section-length`, and accept both `Callout` and `Details` in `question-structure`.
3. Update `src/lifecycle.rs` & `src/editor.rs`: emit `> [!question]-` callouts in `add_question`, `resolve_question`, and `render_questions_index_block` (`format_synced_question_header`), and check synced headers in `check_notes`.
4. Update `src/reader.rs`, `README.md`, `sk-writer-md`, and tests; run `cargo test`, `cargo clippy`, reinstall `writer`, document & finish `16-callout-questions`, finalize TASK-21, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Switched writer question add, resolve, and sync to emit native collapsible > [!question]- callouts with inline priority/resolved badges and formatted > **Source:** / > **Why:** / > **Answer:** lines. Added QuestionFormat (Callout, Details, LegacyChecklist) in src/markdown.rs, added "question" to LintConfig::default().approved_callouts, and exempted question callouts from section-length. Verified 53/53 tests passing, 0 clippy warnings, reinstalled release binary, documented feature 16-callout-questions, and passed strict vault check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Switched collapsible questions and synced 03-decisions.md rollups to native > [!question]- callouts for clean Obsidian Markdown and clickable wikilink rendering while keeping <details> and legacy checklist parsing intact. Verified 53 passing tests, zero clippy warnings, reinstalled binary, updated docs and skill, and strict check across 52 vault files.
<!-- SECTION:FINAL_SUMMARY:END -->
