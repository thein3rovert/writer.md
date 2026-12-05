use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn writer_cmd() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("writer")
}

fn setup_project(tmp: &TempDir) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let vault = tmp.path().join("vault");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&repo).unwrap();

    let cfg = tmp.path().join("config.toml");
    fs::write(
        &cfg,
        format!(
            "vault_path = \"{}\"\nprojects_dir = \"project\"\n",
            vault.display()
        ),
    )
    .unwrap();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "demo", "--link", "--date", "2026-12-05"])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["feature", "new", "auth", "--date", "2026-12-05"])
        .assert()
        .success();

    (vault, cfg, repo)
}

#[test]
fn section_set_and_append_preserve_unrelated_sections_and_frontmatter() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project(&tmp);
    let overview_path = vault
        .join("project")
        .join("demo")
        .join("features")
        .join("01-auth")
        .join("overview.md");

    let original = fs::read_to_string(&overview_path).unwrap();
    assert!(original.contains("## Usage | How It Works"));

    // Replace only the Overview section
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "set",
            "feature:auth/overview",
            "--section",
            "Overview",
            "--date",
            "2026-12-08",
            "--content",
            "Authentication protects every private API route from unauthorized access. Tokens are signed with Ed25519 so verification stays stateless and fast.",
        ])
        .assert()
        .success();

    // Append a callout to Usage section via stdin
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "append",
            "feature:auth/overview",
            "--section",
            "Usage",
            "--date",
            "2026-12-09",
        ])
        .write_stdin("> [!tip] Local Testing\n> Pass `--dev-token` in local tests to bypass remote JWKS lookups.\n")
        .assert()
        .success();

    let updated = fs::read_to_string(&overview_path).unwrap();
    assert!(updated.contains("updated: 2026-12-09"));
    assert!(updated.contains("Tokens are signed with Ed25519"));
    assert!(updated.contains("## Concepts | Key Terms & Examples"));
    assert!(updated.contains("> [!example]- Starter Example"));
    assert!(updated.contains("> [!tip] Local Testing"));
}

#[test]
fn invalid_section_edit_or_full_write_aborts_with_zero_vault_changes() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project(&tmp);
    let overview_path = vault.join("project").join("demo").join("00-overview.md");
    let before = fs::read_to_string(&overview_path).unwrap();

    // Invalid section set: opens narrative section with a bullet flood + bold Warning hack
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "set",
            "overview",
            "--section",
            "Overview",
            "--content",
            "- Bullet 1\n- Bullet 2\n\n**Warning:** Bad bold hack.",
            "--json",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("LINT_FAILED"))
        .stderr(predicate::str::contains("prose-first"))
        .stderr(predicate::str::contains("callout-types"));

    // File must remain byte-for-byte identical
    assert_eq!(fs::read_to_string(&overview_path).unwrap(), before);

    // Invalid full-doc write via stdin
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["write", "overview"])
        .write_stdin("# Missing Frontmatter\n\n## Broken Heading\n")
        .assert()
        .failure()
        .stderr(predicate::str::contains("LINT_FAILED"))
        .stderr(predicate::str::contains("frontmatter-schema"))
        .stderr(predicate::str::contains("heading-format"));

    assert_eq!(fs::read_to_string(&overview_path).unwrap(), before);
}

#[test]
fn full_doc_write_via_stdin_updates_timestamp_and_check_scans_project_and_feature() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project(&tmp);
    let arch_path = vault.join("project").join("demo").join("01-architecture.md");

    let valid_arch = "\
---
title: Demo — Architecture
type: architecture
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
  - architecture
---

# Demo — Architecture

## Overview | System Shape

Demo runs as a single static Rust binary with zero runtime daemons. Keeping state inside plain Markdown files ensures Obsidian stays the source of truth.

## Components | Core Modules

The CLI crate separates config resolution, markdown parsing, and AST linting into independent modules. This separation keeps each rule directly unit-testable.

## Flow | End-to-End Execution

Commands resolve the target project, mutate a candidate document in memory, and validate the AST before saving. The diagram below summarizes that pipeline.

```mermaid
graph LR
  CLI --> Editor --> Linter --> Vault
```

## Boundaries | External Dependencies

The only external dependency is the local filesystem hosting your Obsidian vault. Configuration files use standard TOML for portability across operating systems.
";

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["write", "architecture", "--date", "2026-12-10", "--json"])
        .write_stdin(valid_arch)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"error_count\": 0"));

    let saved = fs::read_to_string(&arch_path).unwrap();
    assert!(saved.contains("updated: 2026-12-10"));

    // Whole project check passes cleanly
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ok\tfiles=7\terrors=0\twarnings=0"));

    // Feature-level check passes cleanly
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "feature:auth", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"total_files\": 3"))
        .stdout(predicate::str::contains("\"passed\": true"));

    // Inject an external broken edit directly into disk and verify `check` exits non-zero
    fs::write(&arch_path, "# Completely Broken\n").unwrap();
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "architecture"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("LINT_FAILED"))
        .stderr(predicate::str::contains("frontmatter-schema"));
}
