---
id: TASK-5
title: Build deterministic Markdown AST linter for writing rules
status: To Do
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - linter
  - rust
dependencies:
  - TASK-1
  - TASK-2
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
priority: high
type: feature
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Prompt instructions alone do not stop AI agents from dumping bullet floods, vague fragments, or inconsistent headings into Obsidian notes. A deterministic Markdown AST linter guarantees that every structural and measurable style rule from Note Writer.md is verified by code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Linter validates frontmatter fields, ordered required H2 sections, and Category | Title format on H2/H3 headings
- [ ] #2 Linter enforces paragraph sentence bounds, prose-first section openings, bullet-list caps, and scannable bullet length
- [ ] #3 Linter restricts Obsidian callouts to approved types and flags plain bold hacks like **Warning:**
- [ ] #4 Linter requires examples (code block or example callout) in concept/usage sections and explanatory prose alongside diagrams
- [ ] #5 Diagnostics report file, line number, rule ID, severity, and a concrete fix hint, backed by unit tests for passing and failing fixtures
<!-- AC:END -->
