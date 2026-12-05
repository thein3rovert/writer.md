---
id: TASK-9
title: Support adopting existing vault project folders in init
status: Done
assignee: []
created_date: '2026-12-05T17:19:00Z'
updated_date: '2026-12-05T17:20:00Z'
labels:
  - scaffolding
  - cli
dependencies: []
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - src/scaffold.rs
  - src/cli.rs
  - tests/cli_scaffold.rs
priority: medium
type: enhancement
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users migrating existing Obsidian project folders that already contain draft notes cannot run `writer init` because it rejects any existing directory. Adding an explicit `--adopt` flag lets users scaffold the four standard base files into an existing folder without modifying or overwriting any existing notes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Running `writer init <slug>` without `--adopt` still fails safely when the project directory already exists
- [x] #2 Running `writer init <slug> --adopt` into an existing directory with non-base notes creates the four base files and preserves existing notes untouched
- [x] #3 Running `writer init <slug> --adopt` fails safely if any standard base file already exists
- [x] #4 Automated tests cover non-adopt rejection, adopt preservation of existing notes, and duplicate base-file protection
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `adopt: bool` option to `init_project` in src/scaffold.rs (allowing an existing directory when none of the 4 standard base files exist, while still rejecting existing directories when adopt is false and rejecting any pre-existing base file).
2. Expose `--adopt` flag on `writer init` in src/cli.rs.
3. Add CLI integration tests in tests/cli_scaffold.rs covering non-adopt rejection, adopt preserving existing notes, and duplicate base-file protection.
4. Run cargo test, cargo clippy, reinstall binary via cargo install --path ., finalize TASK-9, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added `--adopt` flag to `writer init` via `InitProjectOptions` so existing vault folders with non-base draft notes can be initialized without touching existing files, while still blocking when `--adopt` is omitted or any standard base file already exists. Verified 34 passing tests, zero clippy warnings, and reinstalled release binary.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added `--adopt` support to `writer init` so existing Obsidian project folders containing draft notes can be adopted safely without modifying existing files, while preserving strict duplicate protection for both non-adopt calls and pre-existing base files. Verified with 34 passing tests, clean clippy, and updated release binary.
<!-- SECTION:FINAL_SUMMARY:END -->
