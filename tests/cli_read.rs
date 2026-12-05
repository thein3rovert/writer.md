use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn writer_cmd() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("writer")
}

fn setup_populated_project(tmp: &TempDir) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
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
        .args(["init", "writer.md", "--link", "--date", "2026-12-05"])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["feature", "new", "ast-linter", "--date", "2026-12-06"])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "fix",
            "new",
            "heading-edge-case",
            "--feature",
            "ast-linter",
            "--date",
            "2026-12-07",
        ])
        .assert()
        .success();

    // Add an open question to 03-decisions.md and feature implementation.md
    let project_dir = vault.join("project").join("writer.md");
    let decisions_path = project_dir.join("03-decisions.md");
    let decisions = fs::read_to_string(&decisions_path).unwrap().replace(
        "## Decisions | Recorded Choices",
        "- [ ] Should strict mode fail on paragraph warnings?\n\n## Decisions | Recorded Choices",
    );
    fs::write(&decisions_path, decisions).unwrap();

    let impl_path = project_dir
        .join("features")
        .join("01-ast-linter")
        .join("implementation.md");
    let mut impl_text = fs::read_to_string(&impl_path).unwrap();
    impl_text.push_str("\n- [ ] How should nested callouts be validated?\n");
    fs::write(&impl_path, impl_text).unwrap();

    (vault, cfg, repo)
}

#[test]
fn status_and_list_summarize_projects_features_fixes_and_open_questions() {
    let tmp = TempDir::new().unwrap();
    let (_, cfg, repo) = setup_populated_project(&tmp);

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["status", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"project\": \"writer.md\""))
        .stdout(predicate::str::contains("\"slug\": \"01-ast-linter\""))
        .stdout(predicate::str::contains("\"status\": \"in-progress\""))
        .stdout(predicate::str::contains(
            "Should strict mode fail on paragraph warnings?",
        ))
        .stdout(predicate::str::contains(
            "How should nested callouts be validated?",
        ));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["status", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("open_questions: 2"))
        .stdout(predicate::str::contains("feature 01-ast-linter [in-progress]"));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["list", "--projects", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"slug\": \"writer.md\""))
        .stdout(predicate::str::contains("\"feature_count\": 1"))
        .stdout(predicate::str::contains("\"fix_count\": 1"));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["list", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("base\t00-overview.md"))
        .stdout(predicate::str::contains("feature\t01-ast-linter\tin-progress"))
        .stdout(predicate::str::contains(
            "fix\tfixes/2026-12-07-heading-edge-case.md",
        ));
}

#[test]
fn view_and_outline_work_for_shorthand_targets_and_sections() {
    let tmp = TempDir::new().unwrap();
    let (_, cfg, repo) = setup_populated_project(&tmp);

    // Full note view
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["view", "feature:ast-linter/overview"])
        .assert()
        .success()
        .stdout(predicate::str::contains("## Overview | Purpose & Scope"))
        .stdout(predicate::str::contains("## Usage | How It Works"));

    // Targeted section view by category prefix
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["view", "feature:ast-linter/overview", "--section", "Usage"])
        .assert()
        .success()
        .stdout(predicate::str::contains("## Usage | How It Works"))
        .stdout(predicate::str::contains("## Overview | Purpose & Scope").not());

    // Outline omits body paragraphs and reports line ranges
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["outline", "fix:heading-edge-case", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("type: fix"))
        .stdout(predicate::str::contains("H2\tL"))
        .stdout(predicate::str::contains("Problem | What Broke"))
        .stdout(predicate::str::contains("User-visible symptom").not());
}

#[test]
fn rules_outputs_hard_rules_prose_guidance_and_schemas() {
    writer_cmd()
        .args(["rules", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("frontmatter-schema"))
        .stdout(predicate::str::contains("heading-format"))
        .stdout(predicate::str::contains("bullet-hygiene"))
        .stdout(predicate::str::contains("Context -> Explanation -> Outcome"))
        .stdout(predicate::str::contains("feature-implementation"));

    writer_cmd()
        .args(["rules", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("[LINT_RULES]"))
        .stdout(predicate::str::contains("[PROSE_GUIDANCE]"))
        .stdout(predicate::str::contains("[DOC_SCHEMAS]"));
}

#[test]
fn missing_targets_and_missing_sections_fail_cleanly() {
    let tmp = TempDir::new().unwrap();
    let (_, cfg, repo) = setup_populated_project(&tmp);

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["view", "feature:does-not-exist", "--json"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("NOTE_NOT_FOUND"));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["view", "overview", "--section", "Nonexistent"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("MISSING_SECTION"));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["outline", "../outside.md"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("INVALID_TARGET"));
}
