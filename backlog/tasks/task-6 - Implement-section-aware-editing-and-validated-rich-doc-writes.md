---
id: TASK-6
title: Implement section-aware editing and validated rich-doc writes
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T17:06:00Z'
labels:
  - editing
  - cli
dependencies:
  - TASK-3
  - TASK-5
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - src/lib.rs
  - src/main.rs
  - src/cli.rs
  - src/error.rs
  - src/markdown.rs
  - src/editor.rs
  - tests/cli_edit.rs
priority: high
type: feature
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When agents rewrite an entire documentation file to update one feature detail, they frequently drop valuable existing context or introduce formatting drift. Section-aware mutation commands combined with pre-write lint gating let agents update targeted sections safely while blocking invalid markdown from ever touching the vault.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Section set and section append commands modify only the targeted heading section while preserving all surrounding content and frontmatter
- [x] #2 Full-doc write command accepts markdown from stdin or file and updates the updated timestamp in frontmatter
- [x] #3 Every write or section edit runs the AST linter before saving and aborts with zero vault changes when blocking errors exist
- [x] #4 Standalone check command lints a single note, feature, or entire project and exits non-zero on errors
- [x] #5 Tests confirm rejected writes leave existing vault files untouched and valid edits preserve unrelated sections
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add frontmatter field update helper in src/markdown.rs and LintFailed error variant in src/error.rs.
2. Implement src/editor.rs for section set/append, validated full-doc write, and standalone check (single note, feature folder, or entire project) with pre-write AST lint gating.
3. Wire write, section set, section append, and check CLI commands in src/cli.rs (supporting --content, --file, or stdin, plus --strict, --plain, and --json).
4. Render structured lint diagnostics on failed writes/checks in src/main.rs and add CLI integration tests in tests/cli_edit.rs confirming zero-change rejection and unrelated-section preservation.
5. Run cargo test and cargo clippy, finalize TASK-6, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented section set/append, validated full-doc write (stdin/--file/--content with allow_hyphen_values), frontmatter updated timestamp refresh, pre-write AST lint gating (zero vault mutations on failure), and standalone check (single note, feature:<slug> folder, or whole project). Verified 27 tests passing and clean cargo clippy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented section-aware editing (section set, section append), validated full-doc writes (write), and standalone linting (check). All edits update frontmatter timestamps and pass through the Markdown AST linter before touching disk, aborting with structured diagnostics and zero vault modifications when blocking errors occur. Verified with 27 passing unit/integration tests and clean clippy.
<!-- SECTION:FINAL_SUMMARY:END -->
