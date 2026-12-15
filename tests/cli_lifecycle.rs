use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn writer_cmd() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("writer")
}

fn setup_project_with_feature(
    tmp: &TempDir,
) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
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
        .args(["feature", "new", "sync-engine", "--date", "2026-12-05"])
        .assert()
        .success();

    (vault, cfg, repo)
}

#[test]
fn structured_updates_decisions_and_question_promotion_format_cleanly() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project_with_feature(&tmp);
    let project_dir = vault.join("project").join("demo");

    // Append feature update
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "update",
            "add",
            "sync-engine",
            "--title",
            "Added Retry Backoff",
            "--summary",
            "Added exponential backoff for transient write locks so agents recover automatically. Capped retries at three attempts to keep CLI latency predictable.",
            "--date",
            "2026-12-06",
        ])
        .assert()
        .success();

    let updates = fs::read_to_string(
        project_dir
            .join("features")
            .join("01-sync-engine")
            .join("updates.md"),
    )
    .unwrap();
    assert!(updates.contains("### 2026-12-06 | Added Retry Backoff"));
    assert!(updates.contains("exponential backoff"));

    // Add project-level decision
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "decision",
            "add",
            "--title",
            "Use Local Markdown Storage",
            "--context",
            "Notes must stay editable directly inside Obsidian without proprietary databases",
            "--decision",
            "Store all project state in plain YAML-fronted Markdown files",
            "--tradeoffs",
            "Parsing happens on every CLI invocation, which Rust completes in milliseconds",
            "--date",
            "2026-12-06",
        ])
        .assert()
        .success();

    // Add and resolve a project question with decision promotion
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Should strict lint mode block warnings by default?",
            "--date",
            "2026-12-06",
        ])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "resolve",
            "strict lint mode",
            "--answer",
            "Keep warnings non-blocking by default and require --strict to fail on warnings",
            "--promote-decision",
            "Default Warning Behavior",
            "--tradeoffs",
            "Soft style warnings stay visible without halting agent workflows",
            "--date",
            "2026-12-07",
            "--json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Default Warning Behavior"));

    let decisions = fs::read_to_string(project_dir.join("03-decisions.md")).unwrap();
    assert!(decisions.contains("### 2026-12-06 | Use Local Markdown Storage"));
    assert!(decisions.contains("- [x] Should strict lint mode block warnings by default? — Resolved (2026-12-07):"));
    assert!(decisions.contains("### 2026-12-07 | Default Warning Behavior"));

    // Entire project still passes AST linter cleanly!
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check"])
        .assert()
        .success();
}

#[test]
fn feature_finish_blocks_on_open_questions_then_updates_status_and_changelog_atomically() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project_with_feature(&tmp);
    let project_dir = vault.join("project").join("demo");

    // Add an open question on the feature
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "How should concurrent sync writes lock the folder?",
            "--feature",
            "sync-engine",
            "--date",
            "2026-12-06",
        ])
        .assert()
        .success();

    let changelog_before = fs::read_to_string(project_dir.join("02-changelog.md")).unwrap();

    // Attempt to finish feature while open question remains -> MUST block with zero changes
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "feature",
            "finish",
            "sync-engine",
            "--summary",
            "Shipped initial sync engine with deterministic conflict checks",
            "--date",
            "2026-12-08",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("UNRESOLVED_OPEN_QUESTIONS"))
        .stderr(predicate::str::contains("concurrent sync writes"));

    assert_eq!(
        fs::read_to_string(project_dir.join("02-changelog.md")).unwrap(),
        changelog_before
    );
    let feat_overview_before = fs::read_to_string(
        project_dir
            .join("features")
            .join("01-sync-engine")
            .join("overview.md"),
    )
    .unwrap();
    assert!(feat_overview_before.contains("status: in-progress"));

    // Resolve the feature open question
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "resolve",
            "concurrent sync writes",
            "--feature",
            "sync-engine",
            "--answer",
            "Use atomic temp-file writes per document so partial files never exist",
            "--date",
            "2026-12-07",
        ])
        .assert()
        .success();

    // Now finish feature with --arch-changed
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "feature",
            "finish",
            "sync-engine",
            "--summary",
            "Shipped the sync engine with atomic writes and verified edge-case recovery",
            "--arch-changed",
            "--date",
            "2026-12-08",
            "--json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"status\": \"done\""))
        .stdout(predicate::str::contains(
            "\"architecture_review_required\": true",
        ))
        .stdout(predicate::str::contains("01-architecture.md"));

    // Verify all 3 feature docs are marked done
    for file in ["overview.md", "implementation.md", "updates.md"] {
        let content = fs::read_to_string(
            project_dir.join("features").join("01-sync-engine").join(file),
        )
        .unwrap();
        assert!(content.contains("status: done"), "{file} not marked done");
        assert!(content.contains("updated: 2026-12-08"), "{file} date not updated");
    }

    // Verify 00-overview badge flipped to done
    let overview = fs::read_to_string(project_dir.join("00-overview.md")).unwrap();
    assert!(overview.contains("[[features/01-sync-engine/overview|Sync Engine]] — `done`"));

    // Verify 02-changelog received summary entry
    let changelog = fs::read_to_string(project_dir.join("02-changelog.md")).unwrap();
    assert!(changelog.contains("### 2026-12-08 | Feature Completed — Sync Engine"));
    assert!(changelog.contains("Shipped the sync engine with atomic writes"));

    // Verify entire project passes AST lint check with zero errors
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "--strict"])
        .assert()
        .success();
}

#[test]
fn decision_paragraphs_many_questions_and_chronological_updates_pass_strict_check() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project_with_feature(&tmp);
    let project_dir = vault.join("project").join("demo");

    // 1. Decision writes Context, Decision, and Trade-offs as separate paragraphs (even with multi-sentence inputs)
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "decision",
            "add",
            "--feature",
            "sync-engine",
            "--title",
            "Separate Decision Paragraphs",
            "--context",
            "Joining all three fields into one paragraph quickly exceeded five sentences. That triggered paragraph-length warnings on real decisions",
            "--decision",
            "Render Context, Decision, and Trade-offs as separate labelled paragraphs. Keep each paragraph concise and readable",
            "--tradeoffs",
            "Slightly taller entries in Markdown. Much easier to scan and edit without tripping sentence limits",
            "--date",
            "2026-12-06",
        ])
        .assert()
        .success();

    let impl_text = fs::read_to_string(
        project_dir
            .join("features")
            .join("01-sync-engine")
            .join("implementation.md"),
    )
    .unwrap();
    assert!(impl_text.contains("**Context:** Joining all three fields"));
    assert!(impl_text.contains("\n\n**Decision:** Render Context"));
    assert!(impl_text.contains("\n\n**Trade-offs:** Slightly taller entries"));

    // 2. Adding 8 open questions to a feature passes lint without hitting the 6-item narrative bullet cap
    for idx in 1..=8 {
        writer_cmd()
            .current_dir(&repo)
            .env("WRITER_MD_CONFIG", &cfg)
            .args([
                "question",
                "add",
                &format!("Open question number {idx} for sync engine?"),
                "--feature",
                "sync-engine",
                "--date",
                "2026-12-06",
            ])
            .assert()
            .success();
    }

    // 3. Backdated updates insert in chronological date order BEFORE `2026-12-05 | Feature Started`
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "update",
            "add",
            "sync-engine",
            "--title",
            "Initial Spike",
            "--summary",
            "Prototyped sync loop before formal tracking started. Verified baseline throughput on sample fixtures.",
            "--date",
            "2026-11-20",
        ])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "update",
            "add",
            "sync-engine",
            "--title",
            "Midway Checkpoint",
            "--summary",
            "Hardened retry handling after initial spike. Added structured diagnostics for transient lock errors.",
            "--date",
            "2026-11-28",
        ])
        .assert()
        .success();

    let updates = fs::read_to_string(
        project_dir
            .join("features")
            .join("01-sync-engine")
            .join("updates.md"),
    )
    .unwrap();
    let idx_spike = updates
        .find("### 2026-11-20 | Initial Spike")
        .expect("missing 2026-11-20 entry");
    let idx_mid = updates
        .find("### 2026-11-28 | Midway Checkpoint")
        .expect("missing 2026-11-28 entry");
    let idx_started = updates
        .find("### 2026-12-05 | Feature Started")
        .expect("missing 2026-12-05 Feature Started entry");
    assert!(
        idx_spike < idx_mid && idx_mid < idx_started,
        "Expected chronological order in updates.md:\n{updates}"
    );

    // 4. Whole project passes strict lint check with 0 errors and 0 warnings
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "--strict"])
        .assert()
        .success();
}

#[test]
fn enforces_required_tradeoffs_and_strict_decision_structure_on_cli_and_section_writes() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project_with_feature(&tmp);
    let impl_path = vault
        .join("project")
        .join("demo")
        .join("features")
        .join("01-sync-engine")
        .join("implementation.md");

    // 1. `decision add` without `--tradeoffs` fails CLI argument parsing
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "decision",
            "add",
            "--feature",
            "sync-engine",
            "--title",
            "Missing Tradeoffs",
            "--context",
            "Need a sync cadence.",
            "--decision",
            "Run every 60 seconds.",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--tradeoffs"));

    // 2. `question resolve --promote-decision` without `--tradeoffs` fails CLI argument parsing
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Should sync retry on 429?",
            "--feature",
            "sync-engine",
        ])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "resolve",
            "429",
            "--feature",
            "sync-engine",
            "--answer",
            "Yes, retry with jitter.",
            "--promote-decision",
            "Retry 429 Responses",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--tradeoffs"));

    // 3. `section append` with a dated decision missing `**Trade-offs:**` fails `decision-structure`
    let before = fs::read_to_string(&impl_path).unwrap();
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "append",
            "feature:sync-engine/implementation",
            "--section",
            "Decisions",
            "--content",
            "### 2026-12-07 | Incomplete Entry\n\n**Context:** Background context.\n\n**Decision:** Chose option A.",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("decision-structure"))
        .stderr(predicate::str::contains("**Trade-offs:**"));
    assert_eq!(fs::read_to_string(&impl_path).unwrap(), before);

    // 4. `section append` with complete Context / Decision / Trade-offs succeeds cleanly
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "section",
            "append",
            "feature:sync-engine/implementation",
            "--section",
            "Decisions",
            "--content",
            "### 2026-12-07 | Complete Entry\n\n**Context:** Background context.\n\n**Decision:** Chose option A over option B.\n\n**Trade-offs:** Revisit if payload size doubles.",
        ])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "--strict"])
        .assert()
        .success();
}

#[test]
fn question_list_filters_open_resolved_all_feature_and_project_only() {
    let tmp = TempDir::new().unwrap();
    let (_vault, cfg, repo) = setup_project_with_feature(&tmp);

    // Add 1 project-wide question and 2 feature questions
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "add", "Which storage backend should we standardize on?"])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Should sync retry on 429?",
            "--feature",
            "sync-engine",
        ])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "What batch size should sync use?",
            "--feature",
            "sync-engine",
        ])
        .assert()
        .success();

    // Resolve one feature question
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "resolve",
            "429",
            "--feature",
            "sync-engine",
            "--answer",
            "Yes, retry 3 times with jitter.",
            "--date",
            "2026-12-15",
        ])
        .assert()
        .success();

    // 1. Default `question list` shows 2 open questions grouped by source, excluding resolved
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Open Questions (2):"))
        .stdout(predicate::str::contains("03-decisions.md:"))
        .stdout(predicate::str::contains("Which storage backend should we standardize on?"))
        .stdout(predicate::str::contains("features/01-sync-engine/implementation.md:"))
        .stdout(predicate::str::contains("What batch size should sync use?"))
        .stdout(predicate::str::contains("Should sync retry on 429?").not());

    // 2. `--feature sync-engine --plain` resolves unnumbered shorthand and filters to that feature
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--feature", "sync-engine", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "open features/01-sync-engine/implementation.md:L",
        ))
        .stdout(predicate::str::contains("What batch size should sync use?"))
        .stdout(predicate::str::contains("03-decisions.md").not());

    // 3. `--project-only --plain` shows only 03-decisions.md
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--project-only", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("open 03-decisions.md:L"))
        .stdout(predicate::str::contains("features/01-sync-engine").not());

    // 4. `--resolved --plain` shows only resolved questions
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--resolved", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("resolved features/01-sync-engine/implementation.md:L"))
        .stdout(predicate::str::contains("Should sync retry on 429?"))
        .stdout(predicate::str::contains("What batch size should sync use?").not());

    // 5. `--all --json` includes open and resolved with accurate counts
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--all", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"filter\": \"all\""))
        .stdout(predicate::str::contains("\"open_count\": 2"))
        .stdout(predicate::str::contains("\"resolved_count\": 1"))
        .stdout(predicate::str::contains("\"resolved\": true"))
        .stdout(predicate::str::contains("\"resolved\": false"));

    // 6. Unknown feature exits non-zero cleanly
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--feature", "does-not-exist"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("NOTE_NOT_FOUND"));
}
