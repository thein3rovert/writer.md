use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn writer_cmd() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("writer")
}

#[test]
fn help_and_version_work() {
    writer_cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("writer 0.1.0"));

    writer_cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("config"))
        .stdout(predicate::str::contains("init"))
        .stdout(predicate::str::contains("check"))
        .stdout(predicate::str::contains("section"));
}

#[test]
fn config_set_and_show_resolve_linux_and_windows_paths() {
    let tmp = TempDir::new().unwrap();
    let cfg_path = tmp.path().join("global").join("config.toml");

    // Linux path via WRITER_MD_CONFIG
    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg_path)
        .args([
            "config",
            "set",
            "--vault",
            "/home/user/obsidian_vault",
            "--projects-dir",
            "project",
        ])
        .assert()
        .success();

    writer_cmd()
        .env("WRITER_MD_CONFIG", &cfg_path)
        .args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "\"projects_root\": \"/home/user/obsidian_vault/project\"",
        ));

    // Windows path via --config override
    let win_cfg = tmp.path().join("win-config.toml");
    writer_cmd()
        .args([
            "--config",
            win_cfg.to_str().unwrap(),
            "config",
            "set",
            "--vault",
            r"C:\Users\02719269\Documents\03-Resources\work_Elanco",
            "--projects-dir",
            "project",
        ])
        .assert()
        .success();

    writer_cmd()
        .args([
            "--config",
            win_cfg.to_str().unwrap(),
            "--project",
            "writer.md",
            "config",
            "show",
            "--json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            r#"C:\\Users\\02719269\\Documents\\03-Resources\\work_Elanco\\project\\writer.md"#,
        ));
}

#[test]
fn auto_detects_writer_toml_and_allows_project_flag_override() {
    let tmp = TempDir::new().unwrap();
    let cfg_path = tmp.path().join("config.toml");
    fs::write(
        &cfg_path,
        "vault_path = \"/vault\"\nprojects_dir = \"project\"\n",
    )
    .unwrap();

    let repo = tmp.path().join("demo-repo");
    let nested = repo.join("crates").join("core");
    fs::create_dir_all(&nested).unwrap();
    fs::write(repo.join(".writer.toml"), "project = \"demo-app\"\n").unwrap();

    // Auto-detect from nested subdirectory
    writer_cmd()
        .current_dir(&nested)
        .env("WRITER_MD_CONFIG", &cfg_path)
        .args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"project\": \"demo-app\""))
        .stdout(predicate::str::contains(
            "\"project_dir\": \"/vault/project/demo-app\"",
        ))
        .stdout(predicate::str::contains("\"type\": \"repo-config\""));

    // Override with --project from the same nested directory
    writer_cmd()
        .current_dir(&nested)
        .env("WRITER_MD_CONFIG", &cfg_path)
        .args(["--project", "other-app", "config", "show", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"project\": \"other-app\""))
        .stdout(predicate::str::contains(
            "\"project_dir\": \"/vault/project/other-app\"",
        ))
        .stdout(predicate::str::contains("\"type\": \"cli-flag\""));
}

#[test]
fn missing_or_invalid_config_exits_nonzero_with_actionable_error() {
    let tmp = TempDir::new().unwrap();
    let missing_cfg = tmp.path().join("does-not-exist.toml");

    // Missing global config
    writer_cmd()
        .env("WRITER_MD_CONFIG", &missing_cfg)
        .args(["config", "show"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("MISSING_GLOBAL_CONFIG"))
        .stderr(predicate::str::contains("writer config set --vault"));

    // Invalid TOML in global config
    let broken_cfg = tmp.path().join("broken.toml");
    fs::write(&broken_cfg, "vault_path = [unclosed").unwrap();
    writer_cmd()
        .env("WRITER_MD_CONFIG", &broken_cfg)
        .args(["config", "show"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("INVALID_TOML"));

    // Invalid project slug via --project
    let good_cfg = tmp.path().join("good.toml");
    fs::write(&good_cfg, "vault_path = \"/vault\"\n").unwrap();
    writer_cmd()
        .env("WRITER_MD_CONFIG", &good_cfg)
        .args(["--project", "../escape", "config", "show", "--json"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("INVALID_PROJECT_SLUG"));
}
