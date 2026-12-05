---
id: TASK-2
title: Bootstrap Rust CLI and vault/project configuration
status: Done
assignee: []
created_date: '2026-12-05T16:08:00Z'
updated_date: '2026-12-05T16:42:00Z'
labels:
  - foundation
  - rust
  - config
dependencies: []
documentation:
  - backlog/docs/doc-1 - writer.md-v1-Design-Specification.md
modified_files:
  - Cargo.toml
  - .gitignore
  - src/lib.rs
  - src/main.rs
  - src/cli.rs
  - src/config.rs
  - src/error.rs
  - tests/cli_config.rs
priority: high
type: feature
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Agents work across multiple code repositories while all documentation lives centrally in one Obsidian vault. The CLI needs a reliable Rust foundation that resolves the vault root from global config and automatically maps the active repository to its vault project folder without agents guessing filesystem paths.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rust CLI project compiles cleanly and exposes subcommand help and version output
- [x] #2 Global config resolves the Obsidian vault projects root across Linux and Windows paths
- [x] #3 Running inside a repo with .writer.toml automatically targets the linked project folder
- [x] #4 Passing --project <slug> overrides repo detection from any directory
- [x] #5 Missing or invalid config returns a clear, actionable error with non-zero exit code
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Scaffold Cargo project (package writer-md, binary writer.md, library writer_md) and .gitignore.
2. Implement structured error types and global/repo config resolution (XDG/Windows dirs, WRITER_MD_CONFIG, tilde expansion, upward .writer.toml discovery, --project override, slug validation).
3. Implement clap CLI skeleton with version, help, global flags (--project, --config, --json), and working config subcommands (path, set, show).
4. Add unit and CLI integration tests covering Linux/Windows path resolution, .writer.toml auto-detection, --project override, and actionable errors on missing/invalid configs.
5. Run cargo test, cargo clippy, and manual CLI verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built Cargo crate writer-md (lib writer_md, bin writer). Note: rustc/Cargo forbids '.' inside [[bin]] crate names ('writer.md' fails with invalid character '.'), so the compiled binary is named 'writer' (matching backlog.md -> backlog). Verified 4 unit tests + 4 CLI integration tests passing and zero clippy warnings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Bootstrapped the writer.md Rust CLI foundation (package writer-md, binary writer). Implemented structured WriterError codes/messages, cross-platform global config loading/saving (XDG/Windows dirs, WRITER_MD_CONFIG, --config, tilde & Windows path joining), upward .writer.toml repo discovery, --project override with slug validation, and clap CLI skeleton with working config path/set/show commands (--json supported). Verified with 8 passing unit/integration tests and clean cargo clippy.
<!-- SECTION:FINAL_SUMMARY:END -->
