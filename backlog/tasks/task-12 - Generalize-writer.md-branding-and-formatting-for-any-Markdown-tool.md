---
id: TASK-12
title: Generalize writer.md branding and formatting for any Markdown tool
status: Done
assignee: []
created_date: '2026-12-05T17:38:00Z'
updated_date: '2026-12-05T17:49:00Z'
labels:
  - dx
  - markdown
  - standards
dependencies: []
modified_files:
  - Cargo.toml
  - src/cli.rs
  - src/config.rs
  - src/error.rs
  - src/linter.rs
  - src/reader.rs
  - src/schema.rs
  - tests/cli_overrides.rs
priority: medium
type: enhancement
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Current package metadata, CLI help text, and agent instructions describe writer.md as Obsidian-only, even though the tool manages plain Markdown knowledge bases usable across Obsidian, VS Code, Logseq, Foam, GitHub, MkDocs, and other Markdown tools. Broadening the framing and supporting universal Markdown constructs (such as HTML `<details><summary>` alongside `[!example]-` callouts and optional standard Markdown links alongside wikilinks) keeps the tool portable across Markdown ecosystems.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cargo.toml description, CLI `--help` text, `writer rules`, and `writer instructions` present writer.md as a tool-agnostic Markdown knowledge base CLI (compatible with Obsidian and any Markdown tool)
- [x] #2 Linter `require-examples` and collapsible example support accept standard Markdown `<details><summary>` blocks as well as `[!example]-` callouts (configurable via TOML if a vault prefers one style)
- [x] #3 Config key naming and documentation clearly support any Markdown knowledge base root directory without requiring Obsidian-specific assumptions
- [x] #4 Tests verify both standard Markdown `<details>` examples and callout examples pass cleanly
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Generalize Cargo.toml description, CLI help/about strings, error hints, `writer rules`, and `writer instructions` so writer.md is framed as a tool-agnostic Markdown knowledge base CLI compatible with Obsidian and any Markdown tool.
2. Support universal Markdown `<details><summary>...</summary>...</details>` collapsible blocks in `src/linter.rs` (`require-examples` accepts `<details>`, plus configurable `example_style`: `any` | `callout` | `details` in LintConfig/LintRuleOverrides so vaults can allow either or standardize on one).
3. Support config alias `kb_path` alongside `vault_path` (and CLI `--kb` alias on `config set --vault`) so users of non-Obsidian Markdown knowledge bases have natural terminology with 100% backward compatibility.
4. Add unit and CLI tests verifying `<details><summary>` examples, callout examples, `example_style` TOML override, and `--kb` / `kb_path` config compatibility.
5. Run cargo test, cargo clippy, reinstall binary, update project docs in vault (`00-overview`, `01-architecture`, `03-decisions`, `02-changelog` / `check --strict`), finalize TASK-12, and commit cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Broadened Cargo.toml description, CLI help text, `writer rules`, and `writer instructions` to tool-agnostic Markdown knowledge base framing, added `--kb`/`--root` and `kb_path`/`root_path` config aliases, and added universal `<details><summary>` collapsible example support with `example_style` (`any` | `callout` | `details`) TOML overrides. Verified 38 passing tests, zero clippy warnings, updated release binary, and strict vault check (7 files, 0 errors, 0 warnings).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Generalized writer.md branding, CLI help/instructions, config aliases (`--kb`/`kb_path`), and example linting to support any Markdown tool alongside Obsidian. Standard Markdown `<details><summary>` blocks now satisfy `require-examples` alongside collapsible `[!example]-` callouts with configurable `example_style` TOML overrides. Verified with 38 passing tests, clean clippy, reinstalled binary, and strict project check.
<!-- SECTION:FINAL_SUMMARY:END -->
