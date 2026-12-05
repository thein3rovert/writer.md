---
id: TASK-8
title: Support TOML rule overrides and agent onboarding guide
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T17:13:00Z'
labels:
  - config
  - dx
dependencies:
  - TASK-5
  - TASK-7
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - src/linter.rs
  - src/config.rs
  - src/reader.rs
  - src/scaffold.rs
  - src/cli.rs
  - tests/cli_overrides.rs
priority: medium
type: enhancement
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Personal writing standards evolve over time as real project docs accumulate. Allowing global and per-project TOML rule overrides prevents recompiling Rust for every threshold tweak, and a built-in onboarding snippet makes any AI agent immediately productive with the CLI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Built-in default rules and severity tiers can be overridden via global config and optional per-project .writer.toml settings
- [x] #2 Invalid TOML rule overrides fail with clear schema error messages pointing to the offending key
- [x] #3 An instructions/guide command outputs a concise copy-ready workflow contract for agent AGENTS.md or skills
- [x] #4 Tests verify default fallback, global override precedence, and project override precedence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add strict LintRuleOverrides (with serde deny_unknown_fields) and merge/validation methods in src/linter.rs.
2. Extend GlobalConfig, optional sibling rules.toml, and RepoConfig (.writer.toml) in src/config.rs to load and layer rule overrides (defaults < global config/rules.toml < repo .writer.toml) with clear offending-key errors.
3. Wire resolved LintConfig into all write/edit/check/lifecycle commands and make `writer rules` display effective active thresholds and severities.
4. Add `writer instructions` command outputting a concise copy-ready workflow contract for AGENTS.md or agent skills.
5. Write unit and CLI integration tests in tests/cli_overrides.rs covering default fallback, global override precedence, project override precedence, invalid key schema errors, and `writer instructions` output.
6. Run cargo test, cargo clippy, and backlog doctor, finalize TASK-8, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added strict LintRuleOverrides (serde deny_unknown_fields + range validation) layered across defaults < global config.toml [rules] < sibling rules.toml < repo .writer.toml [rules], wired effective LintConfig into all write/edit/check/lifecycle/rules commands, and added `writer instructions` copy-ready agent workflow guide. Verified 33 tests passing and clean cargo clippy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented layered TOML rule overrides and the agent onboarding command (`writer instructions`). Built-in defaults can now be overridden via global config.toml `[rules]`, sibling `rules.toml`, and per-project `.writer.toml` `[rules]` with strict schema error reporting on unknown keys or invalid ranges, and `writer rules` dynamically reflects the active merged configuration. Verified with 33 passing unit/integration tests and zero clippy warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
