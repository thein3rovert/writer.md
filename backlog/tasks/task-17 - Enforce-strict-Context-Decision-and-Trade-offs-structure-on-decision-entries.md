---
id: TASK-17
title: Enforce strict Context, Decision, and Trade-offs structure on decision entries
status: Done
assignee: []
created_date: '2026-12-07T11:33:00Z'
updated_date: '2026-12-07T11:39:00Z'
labels:
  - linter
  - lifecycle
  - dx
dependencies: []
modified_files:
  - src/linter.rs
  - src/cli.rs
  - src/lifecycle.rs
  - src/schema.rs
  - src/reader.rs
  - tests/cli_lifecycle.rs
  - README.md
priority: high
type: feature
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Enforce the strict 3-paragraph decision format (`**Context:**`, `**Decision:**`, `**Trade-offs:**`) on every dated `### YYYY-MM-DD | ...` entry inside `## Decisions | ...` sections (`03-decisions.md` and `features/*/implementation.md`), and require `--tradeoffs` in the CLI when recording or promoting decisions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 New `decision-structure` AST lint rule (default `error`, TOML-configurable via `decision_structure`) requires every dated `### YYYY-MM-DD | ...` entry inside `## Decisions | ...` sections to contain separate `**Context:**`, `**Decision:**`, and `**Trade-offs:**` paragraphs in order with non-empty content, while ignoring `### Questions | ...` subheadings and checklist items
- [x] #2 `writer decision add` requires `--tradeoffs` (non-empty), and `writer question resolve --promote-decision` requires `--tradeoffs` (non-empty) so CLI-generated decisions always satisfy `decision-structure`
- [x] #3 Templates (`03-decisions.md`, `implementation.md`), `writer rules`, `writer instructions`, `README.md`, and `sk-writer-md` document the strict 3-part decision format
- [x] #4 Unit and CLI integration tests cover valid decisions, missing/out-of-order labels, `### Questions | ...` exemption, TOML severity override, and CLI `--tradeoffs` enforcement
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `src/linter.rs`: add `decision_structure` severity config (default `error`), record normalized leading bold label on `SectionBlock::Paragraph`, and validate dated `### YYYY-MM-DD | ...` entries inside `Decisions` sections require `**Context:**`, `**Decision:**`, and `**Trade-offs:**` paragraphs in order with content.
2. Update `src/cli.rs` and `src/lifecycle.rs`: make `--tradeoffs` required on `writer decision add` and required whenever `--promote-decision` is passed on `writer question resolve`; enforce non-empty tradeoffs in `add_decision` and `resolve_question`.
3. Update `src/schema.rs` and `src/reader.rs`: reflect strict `**Context:**` / `**Decision:**` / `**Trade-offs:**` guidance in scaffold templates, `writer rules`, and `writer instructions`.
4. Update existing tests and add thorough unit + CLI tests for `decision-structure` and required `--tradeoffs`.
5. Run cargo test, cargo clippy, reinstall binary, migrate `writer.md` existing 4 decisions in `03-decisions.md`, document & finish `12-strict-decision-structure`, update `README.md` & `sk-writer-md`, finalize TASK-17, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented decision-structure AST rule (default error, TOML-configurable via decision_structure) checking dated ### YYYY-MM-DD | ... entries inside Decisions sections for separate **Context:**, **Decision:**, and **Trade-offs:** paragraphs in order with non-empty bodies while skipping ### Questions | ... subheadings. Required --tradeoffs on writer decision add and writer question resolve --promote-decision. Verified 46/46 cargo tests, clean clippy, reinstalled binary, migrated writer.md 03-decisions.md, and verified strict pass across all 40 writer.md vault files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Enforced strict Context / Decision / Trade-offs paragraph structure on dated decision entries via the new decision-structure AST lint rule (default error, TOML-configurable) and required --tradeoffs on CLI decision commands. Verified with 46 passing tests, zero clippy warnings, updated release binary, updated docs/skill, and strict validation across 40 vault files.
<!-- SECTION:FINAL_SUMMARY:END -->
