---
id: TASK-5
title: Build deterministic Markdown AST linter for writing rules
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:59:00Z'
labels:
  - linter
  - rust
dependencies:
  - TASK-1
  - TASK-2
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - Cargo.toml
  - Cargo.lock
  - src/lib.rs
  - src/schema.rs
  - src/linter.rs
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
- [x] #1 Linter validates frontmatter fields, ordered required H2 sections, and Category | Title format on H2/H3 headings
- [x] #2 Linter enforces paragraph sentence bounds, prose-first section openings, bullet-list caps, and scannable bullet length
- [x] #3 Linter restricts Obsidian callouts to approved types and flags plain bold hacks like **Warning:**
- [x] #4 Linter requires examples (code block or example callout) in concept/usage sections and explanatory prose alongside diagrams
- [x] #5 Diagnostics report file, line number, rule ID, severity, and a concrete fix hint, backed by unit tests for passing and failing fixtures
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add pulldown-cmark dependency to Cargo.toml and DocType::from_str helper in src/schema.rs.
2. Implement src/linter.rs with configurable LintConfig, Severity, Diagnostic (file, line, rule, severity, message, hint), and LintReport.
3. Implement AST-based checks for all 10 rules: frontmatter-schema, required-sections, heading-format, callout-types, prose-first, require-examples, diagram-context, bullet-hygiene, paragraph-length, and section-length.
4. Add comprehensive unit tests covering every passing/failing fixture for all 10 rules plus verifying all 8 starter templates from src/schema.rs pass with zero errors and zero warnings.
5. Run cargo test and cargo clippy, finalize TASK-5, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built pulldown-cmark AST linter in src/linter.rs implementing all 10 rules from doc-1 (frontmatter-schema, required-sections, heading-format, callout-types, prose-first, require-examples, diagram-context, bullet-hygiene, paragraph-length, section-length) with configurable Severity (error/warn/off) and actionable diagnostics. Verified all 8 scaffold templates pass with zero errors/warnings and 24 total tests + clippy pass cleanly.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built the deterministic Markdown AST linter powered by pulldown-cmark. Enforces frontmatter schema, ordered required H2 sections, Category | Title H2/H3 formatting, approved Obsidian callouts (plus bold-hack rejection), prose-first narrative sections, mandatory examples on concept/usage sections, explanatory prose adjacent to diagrams, bullet-list caps/nesting/word limits, paragraph sentence bounds, and section word budgets. Every diagnostic reports file, 1-based line, rule ID, severity, message, and concrete fix hint. Verified with 24 passing tests and zero clippy warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
