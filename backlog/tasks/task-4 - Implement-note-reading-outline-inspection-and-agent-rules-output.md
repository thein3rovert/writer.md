---
id: TASK-4
title: Implement note reading, outline inspection, and agent rules output
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:55:00Z'
labels:
  - reading
  - cli
dependencies:
  - TASK-3
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - src/lib.rs
  - src/cli.rs
  - src/error.rs
  - src/markdown.rs
  - src/target.rs
  - src/reader.rs
  - tests/cli_read.rs
priority: high
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Agents need to inspect project status, navigate headings without reading entire vaults, and fetch the active writing contract before authoring notes. Dedicated read commands mirror backlog.md ergonomics and keep token usage focused.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Status and list commands summarize projects, features with lifecycle statuses, and unresolved open questions
- [x] #2 View command prints full notes or a single targeted section cleanly to stdout
- [x] #3 Outline command returns heading hierarchy and line ranges without printing full note bodies
- [x] #4 Rules command prints the active writing standards (both hard lint rules and prose guidance) for agents
- [x] #5 All read commands support machine-friendly plain/JSON output and fail clearly on missing targets
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add src/markdown.rs for fence-aware frontmatter, heading outline/line-range extraction, targeted section lookup, and open-question detection.
2. Add src/target.rs to resolve shorthand and project-relative note targets safely without path traversal.
3. Add src/reader.rs implementing project_status, list_items (projects/notes/features/fixes), view_note (full or --section), outline_note, and active_rules (hard AST rules + prose guidance + doc schemas).
4. Wire status, list, view, outline, and rules commands (with --plain and --json support) in src/cli.rs and add NoteNotFound/InvalidTarget errors.
5. Write unit and CLI integration tests in tests/cli_read.rs, run cargo test and clippy, finalize TASK-4, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented fence-aware frontmatter/outline/section/open-question parser (src/markdown.rs), shorthand + path-safe note target resolver (src/target.rs), and status/list/view/outline/rules commands with --plain and --json support. Verified 18 passing tests (7 unit + 11 CLI integration) and clean cargo clippy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented read and inspection commands: status (project overview, feature statuses, unresolved open questions), list (projects/base/features/fixes), view (full note or --section slice), outline (heading hierarchy with line ranges only), and rules (active hard AST rules, prose guidance, and doc schemas). All commands support --plain and --json output and fail cleanly on missing or invalid targets. Verified with 18 passing tests and zero clippy warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
