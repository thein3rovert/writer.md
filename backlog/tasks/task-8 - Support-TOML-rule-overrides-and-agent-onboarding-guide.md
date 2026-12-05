---
id: TASK-8
title: Support TOML rule overrides and agent onboarding guide
status: To Do
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:14:00Z'
labels:
  - config
  - dx
dependencies:
  - TASK-5
  - TASK-7
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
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
- [ ] #1 Built-in default rules and severity tiers can be overridden via global config and optional per-project .writer.toml settings
- [ ] #2 Invalid TOML rule overrides fail with clear schema error messages pointing to the offending key
- [ ] #3 An instructions/guide command outputs a concise copy-ready workflow contract for agent AGENTS.md or skills
- [ ] #4 Tests verify default fallback, global override precedence, and project override precedence
<!-- AC:END -->
