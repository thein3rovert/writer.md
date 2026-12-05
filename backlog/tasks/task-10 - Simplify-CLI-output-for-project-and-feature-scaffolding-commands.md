---
id: TASK-10
title: Simplify CLI output for project and feature scaffolding commands
status: Done
assignee: []
created_date: '2026-12-05T17:23:00Z'
updated_date: '2026-12-05T17:36:00Z'
labels:
  - cli
  - dx
dependencies: []
modified_files:
  - src/scaffold.rs
  - src/cli.rs
  - tests/cli_scaffold.rs
priority: low
type: enhancement
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When running `writer init` (including `--adopt`) or scaffolding commands, the human-readable terminal output repeats the full vault directory path on every created file line, creating visual clutter. Showing the target directory once and listing created/adopted files as concise bullet points makes CLI output much easier to scan.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Human-readable `writer init` output prints the full project directory path once and lists created files as short relative filenames in bullet points
- [x] #2 When `--adopt` is used, output clearly indicates the project folder was adopted alongside the concise bullet list of newly created base files
- [x] #3 Linked `.writer.toml` confirmation remains clearly shown without repeating redundant path noise
- [x] #4 JSON output (`--json`) remains unchanged for machine consumers, and CLI tests verify the cleaner human output format
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `adopted: bool` to `InitProjectResult` in src/scaffold.rs so CLI output knows when an existing project directory was adopted.
2. Simplify human-readable CLI output in src/cli.rs for `writer init` and `writer feature new` to show the directory path once and list created files as short relative filenames in bullet points (preserving `--json` output unchanged).
3. Add CLI integration tests in tests/cli_scaffold.rs verifying the cleaner non-repetitive human output for init, init --adopt, and feature new while confirming --json stays intact.
4. Run cargo test and cargo clippy, finalize TASK-10, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added `adopted` flag on `InitProjectResult` and simplified human-readable CLI output for `writer init` and `writer feature new` to show the directory path once and list created files as concise bulleted filenames without repeating long paths. Preserved `--json` output and verified 34 passing tests + clean clippy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Simplified human-readable output for `writer init` (including `--adopt`) and `writer feature new` so the full vault directory is printed once followed by short bulleted filenames and clean `.writer.toml` / wikilink confirmation. JSON output remains intact, and all 34 tests + clippy pass.
<!-- SECTION:FINAL_SUMMARY:END -->
