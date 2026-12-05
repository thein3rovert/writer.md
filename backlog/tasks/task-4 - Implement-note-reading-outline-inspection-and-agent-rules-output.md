---
id: TASK-4
title: Implement note reading, outline inspection, and agent rules output
status: To Do
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - reading
  - cli
dependencies:
  - TASK-3
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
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
- [ ] #1 Status and list commands summarize projects, features with lifecycle statuses, and unresolved open questions
- [ ] #2 View command prints full notes or a single targeted section cleanly to stdout
- [ ] #3 Outline command returns heading hierarchy and line ranges without printing full note bodies
- [ ] #4 Rules command prints the active writing standards (both hard lint rules and prose guidance) for agents
- [ ] #5 All read commands support machine-friendly plain/JSON output and fail clearly on missing targets
<!-- AC:END -->
