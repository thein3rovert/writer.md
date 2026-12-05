---
id: TASK-1
title: Finalize writing standards, doc schemas, and lint severity tiers
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - brainstorm
  - spec
dependencies: []
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
priority: high
type: spike
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Rust linter and scaffolding templates cannot be built reliably while parts of the writing standard are still open in Obsidian Note Writer.md. Finalizing exact required sections per doc type, frontmatter fields, bullet/diagram/section rules, and error-vs-warn severity tiers establishes the contract all CLI commands enforce.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Required frontmatter fields and ordered H2 sections are specified for every doc type (00-overview, 01-architecture, 02-changelog, 03-decisions, fixes, and feature overview/implementation/updates)
- [x] #2 Concrete measurable thresholds are defined for paragraph sentence counts, bullet-list limits, callout types, mandatory examples, and diagram context
- [x] #3 Lint severity model (error vs warn tiers and override behavior) and CLI binary name are finalized
- [x] #4 Decisions are recorded in doc-1 so implementation tasks share a single source of truth
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Lock lint severity tiers (Option A: error/warn + TOML overrides) and CLI binary name.
2. Finalize writing rule thresholds (bullets, diagrams, sections, examples, paragraphs, callouts) aligning with Obsidian Note Writer.md.
3. Finalize required frontmatter fields and ordered H2 sections for every doc type.
4. Record the completed v1 contract in doc-1 and verify all acceptance criteria.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Locked lint severity model to Option A: error vs warn tiers with built-in defaults and global/project TOML overrides.

Confirmed CLI binary name 'writer.md', all 10 AST lint rules and default severity tiers, and ordered H2 section + frontmatter schemas across all 8 doc types. Recorded complete v1 spec in doc-1.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Finalized the writer.md v1 specification in doc-1: locked agent-first CLI ('writer.md'), global config + .writer.toml resolution, 8 standardized doc schemas with frontmatter and ordered Category | Title H2 sections, 10 measurable AST lint rules with error/warn tiers and TOML overrides, section-aware editing, and status-driven lifecycle transitions.
<!-- SECTION:FINAL_SUMMARY:END -->
