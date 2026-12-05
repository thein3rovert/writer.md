---
id: TASK-7
title: Implement structured appends and status-driven lifecycle transitions
status: To Do
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - lifecycle
  - cli
dependencies:
  - TASK-3
  - TASK-6
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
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
- [ ] #1 Structured commands append dated entries to feature updates.md, project 03-decisions.md, and feature/project open questions with consistent formatting
- [ ] #2 Resolving an open question marks it resolved and supports promoting the outcome into a decision record
- [ ] #3 Finishing a feature checks for unresolved open questions, requires a changelog summary, updates feature status to done, and appends the summary to 02-changelog.md
- [ ] #4 Finishing a feature flags when 01-architecture.md review is indicated by the caller
- [ ] #5 Tests cover append formatting, question resolution, blocked finish on unresolved questions, and atomic changelog updates
<!-- AC:END -->
