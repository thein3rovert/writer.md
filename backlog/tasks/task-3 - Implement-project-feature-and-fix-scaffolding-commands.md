---
id: TASK-3
title: Implement project, feature, and fix scaffolding commands
status: To Do
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - scaffolding
  - cli
dependencies:
  - TASK-1
  - TASK-2
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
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
- [ ] #1 Project init creates 00-overview.md, 01-architecture.md, 02-changelog.md, and 03-decisions.md in the vault and optionally writes .writer.toml in the current repo
- [ ] #2 Feature creation scaffolds features/<slug>/{overview.md,implementation.md,updates.md} with status in-progress and adds a wikilink entry in 00-overview.md
- [ ] #3 Fix creation generates a dated note under fixes/YYYY-MM-DD-<slug>.md with the standard problem/root-cause/fix/prevention template
- [ ] #4 Duplicate project or feature creation fails safely without overwriting existing notes
- [ ] #5 Automated tests verify generated directory layouts, frontmatter, and wikilinks
<!-- AC:END -->
