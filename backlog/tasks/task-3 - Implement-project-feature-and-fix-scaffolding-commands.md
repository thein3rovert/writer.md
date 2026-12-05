---
id: TASK-3
title: Implement project, feature, and fix scaffolding commands
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:50:00Z'
labels:
  - scaffolding
  - cli
dependencies:
  - TASK-1
  - TASK-2
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - Cargo.toml
  - Cargo.lock
  - src/lib.rs
  - src/cli.rs
  - src/error.rs
  - src/schema.rs
  - src/scaffold.rs
  - tests/cli_scaffold.rs
priority: high
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Without deterministic scaffolding, AI agents invent ad-hoc filenames and omit required base documents. Scaffolding commands establish the exact project, feature, and fix folder structure with valid starter frontmatter and headings from day one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Project init creates 00-overview.md, 01-architecture.md, 02-changelog.md, and 03-decisions.md in the vault and optionally writes .writer.toml in the current repo
- [x] #2 Feature creation scaffolds features/<slug>/{overview.md,implementation.md,updates.md} with status in-progress and adds a wikilink entry in 00-overview.md
- [x] #3 Fix creation generates a dated note under fixes/YYYY-MM-DD-<slug>.md with the standard problem/root-cause/fix/prevention template
- [x] #4 Duplicate project or feature creation fails safely without overwriting existing notes
- [x] #5 Automated tests verify generated directory layouts, frontmatter, and wikilinks
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add chrono dependency and create src/schema.rs defining DocType, DocStatus, frontmatter, and ordered H2 section templates from doc-1.
2. Extend src/error.rs with scaffolding errors (AlreadyExists, ProjectNotFound, InvalidSlug, InvalidDate) and add src/scaffold.rs for init_project, create_feature (including 00-overview.md wikilink insertion), and create_fix.
3. Wire CLI commands in src/cli.rs: `writer init`, `writer feature new`, and `writer fix new` with plain and --json output.
4. Add unit and CLI integration tests in tests/cli_scaffold.rs covering directory layouts, frontmatter, wikilinks, --link .writer.toml creation, and safe duplicate rejection.
5. Run cargo test, cargo clippy, and manual smoke verification, then finalize TASK-3 and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented DocType/DocStatus schemas and starter templates matching doc-1 in src/schema.rs, scaffolding logic in src/scaffold.rs, and CLI commands (init, feature new, fix new) with plain and JSON output. Verified 12 tests passing (5 unit + 7 CLI integration) and clean cargo clippy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented deterministic project, feature, and fix scaffolding commands (init, feature new, fix new). Project init creates the four base files and optionally links the repo with .writer.toml; feature creation scaffolds features/<slug>/{overview,implementation,updates}.md with in-progress status and inserts a wikilink into 00-overview.md; fix creation generates dated notes under fixes/YYYY-MM-DD-<slug>.md; duplicate targets fail safely without overwriting existing notes. All 12 tests and clippy checks pass.
<!-- SECTION:FINAL_SUMMARY:END -->
