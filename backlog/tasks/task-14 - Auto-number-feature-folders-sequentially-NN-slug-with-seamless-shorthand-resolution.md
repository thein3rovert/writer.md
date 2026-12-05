---
id: TASK-14
title: >-
  Auto-number feature folders sequentially (NN-slug) with seamless shorthand
  resolution
status: Done
assignee: []
created_date: '2026-12-05T18:23:00Z'
updated_date: '2026-12-05T18:27:00Z'
labels:
  - scaffold
  - cli
  - dx
dependencies: []
modified_files:
  - src/target.rs
  - src/scaffold.rs
  - src/editor.rs
  - src/lifecycle.rs
  - README.md
  - tests/cli_scaffold.rs
  - tests/cli_read.rs
  - tests/cli_edit.rs
  - tests/cli_lifecycle.rs
priority: medium
type: feature
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Markdown editors such as Obsidian sort folders alphabetically, making it difficult to see which features are oldest or most recent inside `features/`. Auto-prefixing feature folders with zero-padded sequential numbers (`01-<slug>`, `02-<slug>`, ...) matches base note numbering (`00-overview.md` .. `03-decisions.md`) while keeping shorthand commands ergonomic without requiring users or agents to type the number prefix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `writer feature new <slug>` automatically assigns the next sequential zero-padded prefix (`01-<slug>`, `02-<slug>`, ...) based on existing folders in `features/`, preserving explicit numeric prefixes if supplied and blocking duplicate slugs across numbered and unnumbered folders
- [x] #2 Feature display titles, frontmatter `feature:` slugs, and `00-overview.md` wikilinks stay clean and accurate (linking `[[features/01-<slug>/overview|<Title>]]`)
- [x] #3 All read, edit, check, and lifecycle commands (`view`, `outline`, `section`, `write`, `check`, `update add`, `decision add --feature`, `question add|resolve --feature`, `feature finish`) resolve both unnumbered `<slug>` and numbered `NN-<slug>` seamlessly while staying backward compatible with existing unnumbered folders
- [x] #4 Unit and CLI integration tests verify sequential numbering, duplicate blocking, unnumbered/numbered shorthand resolution, and backward compatibility with legacy unnumbered feature folders
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add shared feature-folder helpers in src/target.rs: `strip_numeric_prefix`, `next_feature_number`, and `resolve_feature_dir(project_dir, slug)` supporting exact match (`01-auth` or legacy `auth`) and suffix match (`auth` -> `01-auth`), with clean error on missing/ambiguous.
2. Update `create_feature` in src/scaffold.rs to auto-number new feature directories (`{:02}-{slug}`), preserve an explicit `NN-` prefix if provided, reject duplicate slugs across numbered/unnumbered folders, and generate clean humanized titles & wikilinks (`[[features/01-<slug>/overview|<Title>]]`).
3. Update `src/target.rs`, `src/lifecycle.rs`, and `src/reader.rs` to use `resolve_feature_dir` so all read/edit/check/lifecycle commands accept both `<slug>` and `NN-<slug>` seamlessly.
4. Update existing CLI tests and add dedicated tests for sequential numbering, duplicate detection, shorthand lookup without numbers, and legacy unnumbered folder compatibility.
5. Run cargo test, cargo clippy, reinstall `writer`, renumber the 8 existing `project/writer.md/features/` folders chronologically (and update `00-overview.md` links), document feature `09-numbered-features`, run `writer check --strict`, finalize TASK-14, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented sequential zero-padded feature folder numbering (`01-<slug>`, `02-<slug>`, ...) in `create_feature` with shared prefix/resolution helpers in `src/target.rs`, allowing all read/edit/check/lifecycle commands to resolve both unnumbered `<slug>` and numbered `NN-<slug>` seamlessly while staying backward compatible with legacy unnumbered folders. Migrated existing `project/writer.md/features/` folders to `01-`..`08-` and dogfooded `09-numbered-features` (`writer check --strict`: 31 files, 0 errors, 0 warnings). Verified 40 passing tests, zero clippy warnings, and updated release binary.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added automatic sequential feature folder numbering (`01-<slug>`, `02-<slug>`, ...) so Markdown editors sort features chronologically, paired with transparent shorthand resolution across every CLI command so users and agents can continue passing unnumbered `<slug>` or numbered `NN-<slug>`. Verified with 40 passing tests, clean clippy, updated release binary, and strict validation across all 31 vault files.
<!-- SECTION:FINAL_SUMMARY:END -->
