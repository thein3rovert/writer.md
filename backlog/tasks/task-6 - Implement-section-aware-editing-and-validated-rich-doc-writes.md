---
id: TASK-6
title: Implement section-aware editing and validated rich-doc writes
status: To Do
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - editing
  - cli
dependencies:
  - TASK-3
  - TASK-5
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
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
- [ ] #1 Section set and section append commands modify only the targeted heading section while preserving all surrounding content and frontmatter
- [ ] #2 Full-doc write command accepts markdown from stdin or file and updates the updated timestamp in frontmatter
- [ ] #3 Every write or section edit runs the AST linter before saving and aborts with zero vault changes when blocking errors exist
- [ ] #4 Standalone check command lints a single note, feature, or entire project and exits non-zero on errors
- [ ] #5 Tests confirm rejected writes leave existing vault files untouched and valid edits preserve unrelated sections
<!-- AC:END -->
