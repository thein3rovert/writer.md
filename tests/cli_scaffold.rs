use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn writer_cmd() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("writer")
}

fn setup_vault_and_config(tmp: &TempDir) -> (std::path::PathBuf, std::path::PathBuf) {
    let vault = tmp.path().join("vault");
    fs::create_dir_all(&vault).unwrap();
    let cfg = tmp.path().join("config.toml");
    fs::write(
        &cfg,
        format!(
            "vault_path = \"{}\"\nprojects_dir = \"project\"\n",
            vault.display()
        ),
    )
    .unwrap();
    (vault, cfg)
}

#[test]
fn init_creates_base_files_and_optional_repo_link() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg) = setup_vault_and_config(&tmp);
    let repo = tmp.path().join("my-repo");
    fs::create_dir_all(&repo).unwrap();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "writer.md", "--title", "Writer MD", "--link", "--date", "2026-12-05", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"project\": \"writer.md\""))
        .stdout(predicate::str::contains(".writer.toml"));

    let project_dir = vault.join("project").join("writer.md");
    for name in [
        "00-overview.md",
        "01-architecture.md",
        "02-changelog.md",
        "03-decisions.md",
    ] {
        assert!(project_dir.join(name).is_file(), "missing {name}");
    }

    let overview = fs::read_to_string(project_dir.join("00-overview.md")).unwrap();
    assert!(overview.contains("type: project-overview"));
    assert!(overview.contains("project: writer.md"));
    assert!(overview.contains("created: 2026-12-05"));
    assert!(overview.contains("## Overview | What This Project Does"));
    assert!(overview.contains("## Stack | Core Technologies"));
    assert!(overview.contains("## Features | Active & Planned"));

    let repo_toml = fs::read_to_string(repo.join(".writer.toml")).unwrap();
    assert!(repo_toml.contains("project = \"writer.md\""));

    // Duplicate init must fail safely without overwriting
    fs::write(project_dir.join("00-overview.md"), "do-not-overwrite").unwrap();
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "writer.md"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("ALREADY_EXISTS"));
    assert_eq!(
        fs::read_to_string(project_dir.join("00-overview.md")).unwrap(),
        "do-not-overwrite"
    );
}

#[test]
fn feature_new_scaffolds_files_links_overview_and_blocks_duplicates() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg) = setup_vault_and_config(&tmp);
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "demo-app", "--link", "--date", "2026-12-05"])
        .assert()
        .success();

    // Auto-targeted via .writer.toml created by --link
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["feature", "new", "ast-linter", "--title", "AST Linter", "--date", "2026-12-06", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"feature\": \"ast-linter\""))
        .stdout(predicate::str::contains("\"status\": \"in-progress\""));

    let feature_dir = vault
        .join("project")
        .join("demo-app")
        .join("features")
        .join("ast-linter");
    for name in ["overview.md", "implementation.md", "updates.md"] {
        let content = fs::read_to_string(feature_dir.join(name)).unwrap();
        assert!(content.contains("project: demo-app"));
        assert!(content.contains("feature: ast-linter"));
        assert!(content.contains("status: in-progress"));
    }

    let overview = fs::read_to_string(
        vault.join("project").join("demo-app").join("00-overview.md"),
    )
    .unwrap();
    assert!(overview.contains("- [[features/ast-linter/overview|AST Linter]] — `in-progress`"));
    assert!(overview.contains("updated: 2026-12-06"));

    // Duplicate feature fails safely without touching existing note
    fs::write(feature_dir.join("overview.md"), "preserve-me").unwrap();
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["feature", "new", "ast-linter"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("ALREADY_EXISTS"));
    assert_eq!(
        fs::read_to_string(feature_dir.join("overview.md")).unwrap(),
        "preserve-me"
    );
}

#[test]
fn fix_new_creates_dated_fix_note_with_required_sections() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg) = setup_vault_and_config(&tmp);

    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "demo-app", "--date", "2026-12-05"])
        .assert()
        .success();

    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "--project",
            "demo-app",
            "fix",
            "new",
            "callout-parser-panic",
            "--feature",
            "ast-linter",
            "--date",
            "2026-12-07",
            "--json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("2026-12-07-callout-parser-panic.md"));

    let fix_path = vault
        .join("project")
        .join("demo-app")
        .join("fixes")
        .join("2026-12-07-callout-parser-panic.md");
    let fix_text = fs::read_to_string(&fix_path).unwrap();
    assert!(fix_text.contains("type: fix"));
    assert!(fix_text.contains("project: demo-app"));
    assert!(fix_text.contains("feature: ast-linter"));
    assert!(fix_text.contains("status: done"));
    assert!(fix_text.contains("## Problem | What Broke"));
    assert!(fix_text.contains("## Cause | Root Cause"));
    assert!(fix_text.contains("## Fix | What Changed"));
    assert!(fix_text.contains("## Prevention | Guardrails Added"));

    // Duplicate fix on same date fails safely
    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "--project",
            "demo-app",
            "fix",
            "new",
            "callout-parser-panic",
            "--date",
            "2026-12-07",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("ALREADY_EXISTS"));
}

#[test]
fn init_adopt_scaffolds_existing_folder_preserving_existing_notes_and_blocking_base_overwrites() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg) = setup_vault_and_config(&tmp);
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();

    // Existing vault project folder containing user draft notes
    let existing_dir = vault.join("project").join("writer.md");
    fs::create_dir_all(&existing_dir).unwrap();
    let draft_note = existing_dir.join("Note Writer.md");
    fs::write(&draft_note, "# My personal draft\n").unwrap();

    // Without --adopt, init must fail safely
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "writer.md"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("ALREADY_EXISTS"));

    // With --adopt --link, base files and .writer.toml are created while existing note stays untouched
    // and human output prints the full path once with short bulleted filenames
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "writer.md", "--adopt", "--link", "--date", "2026-12-05"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Adopted project 'writer.md' at "))
        .stdout(predicate::str::contains("  - 00-overview.md\n"))
        .stdout(predicate::str::contains("  - 01-architecture.md\n"))
        .stdout(predicate::str::contains("  - 02-changelog.md\n"))
        .stdout(predicate::str::contains("  - 03-decisions.md\n"))
        .stdout(predicate::str::contains("Linked: .writer.toml\n"))
        .stdout(predicate::str::contains("created: /").not());

    // Feature new human output also prints concise short filenames
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["feature", "new", "cleaner-output", "--date", "2026-12-06"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Created feature 'cleaner-output'"))
        .stdout(predicate::str::contains("  - overview.md\n"))
        .stdout(predicate::str::contains("  - implementation.md\n"))
        .stdout(predicate::str::contains("  - updates.md\n"))
        .stdout(predicate::str::contains("Linked: 00-overview.md -> "));

    for name in [
        "00-overview.md",
        "01-architecture.md",
        "02-changelog.md",
        "03-decisions.md",
    ] {
        assert!(existing_dir.join(name).is_file(), "missing {name}");
    }
    assert_eq!(
        fs::read_to_string(&draft_note).unwrap(),
        "# My personal draft\n"
    );
    assert!(repo.join(".writer.toml").is_file());

    // Running --adopt a second time must STILL fail because base files already exist
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["init", "writer.md", "--adopt"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("ALREADY_EXISTS"));
}
