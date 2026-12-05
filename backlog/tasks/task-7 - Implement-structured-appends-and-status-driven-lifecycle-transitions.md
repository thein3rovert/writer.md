---
id: TASK-7
title: Implement structured appends and status-driven lifecycle transitions
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T17:09:00Z'
labels:
  - lifecycle
  - cli
dependencies:
  - TASK-3
  - TASK-6
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - src/lib.rs
  - src/cli.rs
  - src/error.rs
  - src/linter.rs
  - src/lifecycle.rs
  - tests/cli_lifecycle.rs
priority: medium
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Chronological logs, decisions, and open questions degrade quickly when edited freeform, and changelogs are easy to forget when wrapping up a feature. Structured append commands and status transitions guarantee consistent entries and ensure completed features update project-level history atomically.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Structured commands append dated entries to feature updates.md, project 03-decisions.md, and feature/project open questions with consistent formatting
- [x] #2 Resolving an open question marks it resolved and supports promoting the outcome into a decision record
- [x] #3 Finishing a feature checks for unresolved open questions, requires a changelog summary, updates feature status to done, and appends the summary to 02-changelog.md
- [x] #4 Finishing a feature flags when 01-architecture.md review is indicated by the caller
- [x] #5 Tests cover append formatting, question resolution, blocked finish on unresolved questions, and atomic changelog updates
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add lifecycle error variants (UnresolvedOpenQuestions, QuestionNotFound, AmbiguousQuestion) in src/error.rs.
2. Implement src/lifecycle.rs for structured update add, decision add, question add/resolve (with optional decision promotion), and atomic feature finish (open-question guard, status flip to done, 00-overview badge update, 02-changelog append, --arch-changed flag, and AST lint verification).
3. Wire update, decision, question, and feature finish subcommands in src/cli.rs with plain and --json output.
4. Add comprehensive CLI integration tests in tests/cli_lifecycle.rs covering all structured appends, question resolution + promotion, blocked finish on open questions, atomic changelog updates, and --arch-changed flagging.
5. Run cargo test and cargo clippy, finalize TASK-7, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented structured append commands (update add, decision add, question add/resolve with --promote-decision) and status-driven feature finish (blocking on unresolved open questions, flipping all feature docs and 00-overview badge to done, appending dated summary to 02-changelog.md, pre-validating all mutated docs via AST linter, and flagging 01-architecture.md review with --arch-changed). Verified 29 passing tests and clean clippy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented structured appends and status-driven lifecycle transitions: update add, decision add, question add/resolve (with optional decision promotion), and atomic feature finish (checks unresolved open questions, updates feature docs and 00-overview status badge to done, appends summary to 02-changelog.md, validates all outputs through the AST linter, and flags 01-architecture.md review when --arch-changed is passed). Verified with 29 passing tests and zero clippy warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
