use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn writer_cmd() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("writer")
}

#[test]
fn global_and_project_rule_overrides_follow_precedence_and_affect_lint_and_rules_output() {
    let tmp = TempDir::new().unwrap();
    let vault = tmp.path().join("vault");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&repo).unwrap();

    let cfg = tmp.path().join("config.toml");
    // Step 1: Global config upgrades `paragraph_length` from default `warn` -> `error`
    fs::write(
        &cfg,
        format!(
            "\
vault_path = \"{}\"
projects_dir = \"project\"

[rules]
paragraph_length = \"error\"
max_bullets_per_list = 5
",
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

    // With global override, a 1-sentence paragraph is now a blocking error!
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
            "Just one lonely sentence.",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("LINT_FAILED"))
        .stderr(predicate::str::contains("paragraph-length"));

    // Step 2: Project `.writer.toml` overrides global `paragraph_length = "error"` back to `"off"`
    // and raises `max_bullets_per_list = 8`
    fs::write(
        repo.join(".writer.toml"),
        "\
project = \"demo\"

[rules]
paragraph_length = \"off\"
max_bullets_per_list = 8
",
    )
    .unwrap();

    // `writer rules` reflects the effective layered rules (project override wins!)
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["rules", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("paragraph-length\toff"))
        .stdout(predicate::str::contains("Max 8 bullets/list"));

    // Now the same 1-sentence edit succeeds because project override turned `paragraph_length` off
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
            "Just one lonely sentence.",
        ])
        .assert()
        .success();
}

#[test]
fn invalid_toml_rule_keys_and_invalid_ranges_fail_with_clear_schema_errors() {
    let tmp = TempDir::new().unwrap();
    let cfg = tmp.path().join("config.toml");

    // Unknown key in [rules] must name the offending key
    fs::write(
        &cfg,
        "\
vault_path = \"/vault\"
projects_dir = \"project\"

[rules]
made_up_rule_key = 99
",
    )
    .unwrap();

    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["config", "show"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("INVALID_TOML"))
        .stderr(predicate::str::contains("made_up_rule_key"));

    // Invalid range (min > max) must fail with clear InvalidConfig message
    fs::write(
        &cfg,
        "\
vault_path = \"/vault\"
projects_dir = \"project\"

[rules]
min_paragraph_sentences = 6
max_paragraph_sentences = 3
",
    )
    .unwrap();

    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["config", "show"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("INVALID_CONFIG"))
        .stderr(predicate::str::contains("min_paragraph_sentences"));
}

#[test]
fn instructions_command_outputs_copy_ready_agent_workflow_contract() {
    writer_cmd()
        .args(["instructions"])
        .assert()
        .success()
        .stdout(predicate::str::contains("WRITER.MD GUIDELINES START"))
        .stdout(predicate::str::contains("writer status --plain"))
        .stdout(predicate::str::contains("writer section set"))
        .stdout(predicate::str::contains("writer feature finish"))
        .stdout(predicate::str::contains("LINT_FAILED"));

    writer_cmd()
        .args(["instructions", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"instructions\""));
}

#[test]
fn collapsible_examples_rule_and_toml_override_work_end_to_end() {
    let tmp = TempDir::new().unwrap();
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
        .args(["feature", "new", "verbosity", "--date", "2026-12-05"])
        .assert()
        .success();

    // Non-collapsible `[!example]` is rejected
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "set",
            "feature:verbosity/overview",
            "--section",
            "Concepts",
            "--content",
            "Verbosity filters noisy logs. Set an explicit level per debug task.\n\n> [!example] Not Collapsible\n> Missing minus sign.",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("collapsible-examples"));

    // Collapsible `[!example]-` succeeds
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "set",
            "feature:verbosity/overview",
            "--section",
            "Concepts",
            "--content",
            "Verbosity filters noisy logs. Set an explicit level per debug task.\n\n> [!example]- Debug Verbosity\n> Collapsed cleanly by default.",
        ])
        .assert()
        .success();

    // Override mode to `any` in `.writer.toml` so `[!example]+` passes too
    fs::write(
        repo.join(".writer.toml"),
        "project = \"demo\"\n\n[rules]\nexample_collapse_mode = \"any\"\n",
    )
    .unwrap();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "set",
            "feature:verbosity/overview",
            "--section",
            "Concepts",
            "--content",
            "Verbosity filters noisy logs. Set an explicit level per debug task.\n\n> [!example]+ Expanded Example\n> Allowed under any mode.",
        ])
        .assert()
        .success();

    // Standard Markdown `<details><summary>` example works out of the box too
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "set",
            "feature:verbosity/overview",
            "--section",
            "Concepts",
            "--content",
            "Verbosity filters noisy logs. Set an explicit level per debug task.\n\n<details>\n<summary>Debug Verbosity</summary>\n\nUniversal collapsible Markdown example.\n\n</details>",
        ])
        .assert()
        .success();
}

#[test]
fn supports_tool_agnostic_kb_flag_and_kb_path_config_key() {
    let tmp = TempDir::new().unwrap();
    let cfg = tmp.path().join("config.toml");

    // `--kb` alias works identically to `--vault`
    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["config", "set", "--kb", "/notes/kb", "--projects-dir", "projects"])
        .assert()
        .success();

    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"projects_root\": \"/notes/kb/projects\""));

    // Hand-written `kb_path` key in config.toml is accepted cleanly
    let kb_cfg = tmp.path().join("kb-config.toml");
    fs::write(&kb_cfg, "kb_path = \"/docs/markdown-kb\"\nprojects_dir = \"project\"\n").unwrap();
    writer_cmd()
        .env("WRITER_MD_CONFIG", &kb_cfg)
        .args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "\"projects_root\": \"/docs/markdown-kb/project\"",
        ));

    // `--help` and `instructions` reflect Markdown-first tool-agnostic framing
    writer_cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("any Markdown tool"));

    writer_cmd()
        .arg("instructions")
        .assert()
        .success()
        .stdout(predicate::str::contains("<details><summary>"));
}
