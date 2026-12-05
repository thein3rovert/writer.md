---
id: TASK-11
title: Enforce collapsible example callouts in templates, rules, and AST linter
status: Done
assignee: []
created_date: '2026-12-05T17:34:00Z'
updated_date: '2026-12-05T17:38:00Z'
labels:
  - linter
  - templates
  - standards
dependencies: []
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - src/linter.rs
  - src/schema.rs
  - src/reader.rs
  - tests/cli_edit.rs
  - tests/cli_overrides.rs
priority: medium
type: feature
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Long technical examples inside narrative notes create visual clutter when expanded inline. Standardizing on Obsidian native collapsible callouts (`> [!example]- <Title>`, collapsed by default) keeps notes scannable while ensuring every concept or usage explanation still provides concrete examples on demand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 AST linter enforces that `[!example]` callouts use Obsidian collapsible syntax (`[!example]-` or `[!example]+`, configurable with collapsed `-` as default) and emits an actionable fix hint when non-collapsible `[!example]` is used
- [x] #2 Concept/definition and usage sections (`require-examples`) accept collapsible `[!example]-` callouts (with optional embedded code blocks) and flag non-collapsible example callouts
- [x] #3 Starter feature overview template, `writer rules`, and `writer instructions` document and emit the `> [!example]- <Title>` format
- [x] #4 Unit and CLI tests verify passing collapsible examples, failing non-collapsible `[!example]` callouts, and TOML override support
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend callout parsing in src/linter.rs to distinguish collapsible state (`[!kind]-` collapsed, `[!kind]+` expanded, `[!kind]` non-collapsible) and add `collapsible_examples` rule (default Severity::Error, `example_collapse_mode`: collapsed | any | off, default collapsed) to LintConfig and LintRuleOverrides.
2. Update `require-examples` so concept/usage sections require a fenced code block or valid collapsible `[!example]-` callout, and emit actionable fix hints whenever a non-collapsible `[!example]` callout is used.
3. Update starter feature overview template in src/schema.rs, `active_rules` and `agent_instructions` in src/reader.rs to emit and document `> [!example]- <Title>`.
4. Add unit and CLI tests covering `[!example]-`, `[!example]+`, failing non-collapsible `[!example]`, and TOML override support.
5. Run cargo test, cargo clippy, reinstall binary, document & finish `collapsible-examples` in Obsidian using `writer`, finalize TASK-11, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented collapsible-examples AST rule with ExampleCollapseMode (collapsed default for `[!example]-`, or any for `[!example]-`/`[!example]+`), full TOML override support, updated starter template/rules/instructions, and dogfooded end-to-end on the `collapsible-examples` feature in the vault (`writer check --strict`: 7 files, 0 errors, 0 warnings). Verified 36 passing tests, clean clippy, and updated release binary.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented the collapsible-examples feature: AST linter enforces collapsible `[!example]-` callouts (configurable via `collapsible_examples` severity and `example_collapse_mode = "collapsed" | "any"` in TOML), updated feature overview starter templates, `writer rules`, and `writer instructions`, and verified with 36 passing tests, clean clippy, updated release binary, and live feature completion in the vault.
<!-- SECTION:FINAL_SUMMARY:END -->
