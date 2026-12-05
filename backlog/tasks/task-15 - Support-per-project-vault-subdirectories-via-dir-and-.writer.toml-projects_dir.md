---
id: TASK-15
title: >-
  Support per-project vault subdirectories via --dir and .writer.toml
  projects_dir
status: Done
assignee: []
created_date: '2026-12-05T21:25:00Z'
updated_date: '2026-12-05T21:30:00Z'
labels:
  - config
  - cli
  - dx
dependencies: []
modified_files:
  - src/config.rs
  - src/scaffold.rs
  - src/cli.rs
  - tests/cli_scaffold.rs
  - README.md
priority: high
type: feature
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Currently writer.md assumes every project lives under a single global `projects_dir` (e.g. `project/<slug>`), preventing repos from targeting nested folders inside the same vault such as `work/projects/Network Automation/ztp`. Supporting a vault-relative `projects_dir` override in `.writer.toml` and a global `--dir` / `--projects-dir` CLI flag lets each repository live anywhere inside the knowledge base while keeping path-traversal safety intact.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `RepoConfig` (`.writer.toml`) supports an optional vault-relative `projects_dir` (alias `dir`) that overrides global `projects_dir` for that repository, supporting nested paths and spaces while rejecting `..` or absolute paths
- [x] #2 Global CLI option `--dir` (alias `--projects-dir`) overrides `.writer.toml` and global `projects_dir` across commands including `init`, `status`, `list --projects`, `view`, `section`, and `check`
- [x] #3 `writer init <slug> --dir "<vault-relative-path>" --link` creates the project inside `<vault>/<dir>/<slug>` and persists `projects_dir` into `.writer.toml` so subsequent commands in that repo require no extra flags
- [x] #4 Unit and CLI integration tests verify nested paths with spaces (`work/projects/Network Automation`), `.writer.toml` persistence, `--dir` precedence, and rejection of unsafe paths (`..` or absolute paths)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `validate_projects_dir` helper in src/config.rs rejecting `..`, leading `/` or `\`, and Windows drive/UNC paths while allowing nested subdirectories with spaces (e.g. `work/projects/Network Automation`).
2. Add optional `projects_dir` (alias `dir`) to `RepoConfig` and add `dir_override: Option<&str>` to `resolve_context` with precedence: CLI `--dir` > `.writer.toml` `projects_dir` > global `config.toml` `projects_dir`.
3. Add global `--dir` / `--projects-dir` CLI flag in src/cli.rs, pass `repo_projects_dir: Option<&str>` into `InitProjectOptions` in src/scaffold.rs so `writer init --dir ... --link` writes `projects_dir` into `.writer.toml`.
4. Add unit and CLI integration tests covering `work/projects/Network Automation/ztp` (init --dir --link, auto-resolution on status/feature/check, --adopt, and invalid traversal/absolute dir rejection).
5. Run cargo test, cargo clippy, reinstall `writer`, document feature `10-custom-project-dirs`, update README.md & sk-writer-md, finalize TASK-15, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented vault-relative `projects_dir` (alias `dir`) inside `.writer.toml` and global `-d` / `--dir` CLI flag across all commands, persisted automatically by `writer init --dir "<path>" --link`. Supports nested paths with spaces such as `work/projects/Network Automation` while rejecting `..` and absolute paths. Verified 42 passing tests, zero clippy warnings, updated release binary, and strict validation across all 34 vault files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added per-project vault subdirectory support via global `-d`/`--dir` and `.writer.toml` `projects_dir` (alias `dir`), allowing repositories to live in any nested vault subfolder (e.g. `work/projects/Network Automation/ztp`) while preserving vault-relative path safety and zero-flag follow-up commands. Verified with 42 passing tests, clean clippy, reinstalled binary, and strict vault check.
<!-- SECTION:FINAL_SUMMARY:END -->
