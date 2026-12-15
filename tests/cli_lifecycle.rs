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
            "--reason",
            "Need to balance strictness with smooth agent iteration",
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
    assert!(decisions.contains(
        "<summary>[x] [low] Should strict lint mode block warnings by default? (Resolved 2026-12-07)</summary>"
    ));
    assert!(decisions.contains(
        "**Answer (2026-12-07):** Keep warnings non-blocking by default and require --strict to fail on warnings."
    ));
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
            "--reason",
            "Concurrent runs could corrupt partial state files",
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
                "--reason",
                "Tracks unresolved design constraint before rollout",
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
            "--reason",
            "Upstream API enforces per-minute rate limits",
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
fn question_list_filters_open_resolved_all_feature_priority_and_collapsible_details() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project_with_feature(&tmp);
    let impl_path = vault
        .join("project")
        .join("demo")
        .join("features")
        .join("01-sync-engine")
        .join("implementation.md");

    // Add 1 project-wide low-priority question (default) and 2 feature questions (low first, then high with reason)
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Which storage backend should we standardize on?",
            "--reason",
            "Affects backup tooling and local setup across repos",
        ])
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
            "--reason",
            "Rate limits can occur during initial backfill",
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
            "--priority",
            "high",
            "--reason",
            "Large batches risk gateway timeouts in production",
        ])
        .assert()
        .success();

    // Also add a legacy `- [ ]` checklist question directly (with `question_structure = "off"` for legacy-repo compat)
    fs::write(
        repo.join(".writer.toml"),
        "project = \"demo\"\n\n[rules]\nquestion_structure = \"off\"\n",
    )
    .unwrap();
    let mut impl_raw = fs::read_to_string(&impl_path).unwrap();
    impl_raw.push_str("\n- [ ] Legacy plain checklist question?\n");
    fs::write(&impl_path, impl_raw).unwrap();

    // Resolve one `<details>` feature question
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
            "Yes, retry 3 times with jitter",
            "--date",
            "2026-12-15",
        ])
        .assert()
        .success();

    // Verify `<details>` markdown structure in implementation.md
    let impl_after = fs::read_to_string(&impl_path).unwrap();
    assert!(impl_after.contains(
        "<summary>[x] [low] Should sync retry on 429? (Resolved 2026-12-15)</summary>"
    ));
    assert!(impl_after.contains("**Why:** Rate limits can occur during initial backfill."));
    assert!(impl_after.contains("**Answer (2026-12-15):** Yes, retry 3 times with jitter."));
    assert!(impl_after.contains("<summary>[ ] [high] What batch size should sync use?</summary>"));

    // 1. Default `question list` shows 3 open questions (1 high, 2 low), high sorted before low in feature group
    let list_out = writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Open Questions (3: 1 high, 2 low):"))
        .stdout(predicate::str::contains("03-decisions.md:"))
        .stdout(predicate::str::contains("Which storage backend should we standardize on?"))
        .stdout(predicate::str::contains("features/01-sync-engine/implementation.md:"))
        .stdout(predicate::str::contains("[high]"))
        .stdout(predicate::str::contains("Why: Large batches risk gateway timeouts in production."))
        .stdout(predicate::str::contains("Legacy plain checklist question?"))
        .stdout(predicate::str::contains("Should sync retry on 429?").not())
        .get_output()
        .stdout
        .clone();
    let list_text = String::from_utf8(list_out).unwrap();
    let high_pos = list_text.find("What batch size should sync use?").unwrap();
    let legacy_pos = list_text.find("Legacy plain checklist question?").unwrap();
    assert!(
        high_pos < legacy_pos,
        "Expected high-priority question before low-priority question:\n{list_text}"
    );

    // 2. `--priority high --plain` returns only high-priority open questions
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--priority", "high", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "open high features/01-sync-engine/implementation.md:L",
        ))
        .stdout(predicate::str::contains("What batch size should sync use?"))
        .stdout(predicate::str::contains("03-decisions.md").not())
        .stdout(predicate::str::contains("Legacy plain checklist question?").not());

    // 3. `--feature sync-engine --plain` resolves unnumbered shorthand and filters to that feature
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--feature", "sync-engine", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "open high features/01-sync-engine/implementation.md:L",
        ))
        .stdout(predicate::str::contains("03-decisions.md").not());

    // 4. `--project-only --plain` shows only 03-decisions.md
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--project-only", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("open low 03-decisions.md:L"))
        .stdout(predicate::str::contains("features/01-sync-engine").not());

    // 5. `--resolved` shows resolved question with both Why and Answer
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--resolved"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Resolved Questions (1):"))
        .stdout(predicate::str::contains("Should sync retry on 429?"))
        .stdout(predicate::str::contains("Why: Rate limits can occur during initial backfill."))
        .stdout(predicate::str::contains("Answer: Yes, retry 3 times with jitter."));

    // 6. `--all --json` includes open + resolved + priority counts + reason/answer fields
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--all", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"filter\": \"all\""))
        .stdout(predicate::str::contains("\"open_count\": 3"))
        .stdout(predicate::str::contains("\"resolved_count\": 1"))
        .stdout(predicate::str::contains("\"high_count\": 1"))
        .stdout(predicate::str::contains("\"low_count\": 3"))
        .stdout(predicate::str::contains("\"priority\": \"high\""))
        .stdout(predicate::str::contains("\"reason\":"))
        .stdout(predicate::str::contains("\"answer\":"));

    // 7. Resolving the legacy `- [ ]` question still works cleanly
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "resolve",
            "Legacy plain",
            "--feature",
            "sync-engine",
            "--answer",
            "Handled cleanly",
            "--date",
            "2026-12-15",
        ])
        .assert()
        .success();
    let impl_final = fs::read_to_string(&impl_path).unwrap();
    assert!(impl_final.contains("- [x] Legacy plain checklist question? — Resolved (2026-12-15): Handled cleanly"));

    // 8. Unknown feature exits non-zero cleanly
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--feature", "does-not-exist"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("NOTE_NOT_FOUND"));

    // 9. Entire project with collapsible details questions passes strict AST lint check
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "--strict"])
        .assert()
        .success();
}

#[test]
fn feature_questions_auto_sync_into_decisions_without_double_counting() {
    let tmp = TempDir::new().unwrap();
    let (vault, cfg, repo) = setup_project_with_feature(&tmp);
    let decisions_path = vault.join("project").join("demo").join("03-decisions.md");
    let impl_path = vault
        .join("project")
        .join("demo")
        .join("features")
        .join("01-sync-engine")
        .join("implementation.md");

    // 0. `question add` without `--reason` fails CLI argument parsing
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Question missing reason?",
            "--feature",
            "sync-engine",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--reason"));

    // 1. Add a high-priority feature question -> auto-syncs into 03-decisions.md
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Which retry cap should sync enforce?",
            "--feature",
            "sync-engine",
            "--priority",
            "high",
            "--reason",
            "Prevents runaway retry loops on 5xx spikes",
            "--date",
            "2026-12-15",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("synced: 03-decisions.md"));

    let decisions = fs::read_to_string(&decisions_path).unwrap();
    assert!(decisions.contains("<!-- WRITER:QUESTIONS-INDEX START -->"));
    assert!(decisions.contains("### Feature Questions | Synced Index"));
    assert!(decisions.contains(
        "<summary>[ ] [high] Which retry cap should sync enforce? (01-sync-engine)</summary>"
    ));
    assert!(decisions.contains("**Source:** [[features/01-sync-engine/implementation|01-sync-engine]]"));
    assert!(decisions.contains("**Why:** Prevents runaway retry loops on 5xx spikes."));
    assert!(decisions.contains("<!-- WRITER:QUESTIONS-INDEX END -->"));

    // 2. Add a project-wide question -> must insert ABOVE the synced index marker
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "add",
            "Should project metrics use OpenTelemetry?",
            "--reason",
            "Keeps telemetry portable across observability backends",
            "--date",
            "2026-12-15",
        ])
        .assert()
        .success();

    let decisions_after_proj = fs::read_to_string(&decisions_path).unwrap();
    let proj_pos = decisions_after_proj
        .find("Should project metrics use OpenTelemetry?")
        .unwrap();
    let index_pos = decisions_after_proj
        .find("<!-- WRITER:QUESTIONS-INDEX START -->")
        .unwrap();
    assert!(
        proj_pos < index_pos,
        "Expected project-wide question above synced index:\n{decisions_after_proj}"
    );

    // 3. Zero double-counting in `question list` and `status` (exactly 2 open questions total)
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "list", "--all", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"open_count\": 2"))
        .stdout(predicate::str::contains("\"resolved_count\": 0"));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["status", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains("open_questions: 2"));

    // 4. Resolving the feature question auto-updates the synced block in 03-decisions.md
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args([
            "question",
            "resolve",
            "retry cap",
            "--feature",
            "sync-engine",
            "--answer",
            "Cap retries at 3 attempts with jitter",
            "--date",
            "2026-12-15",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("synced: 03-decisions.md"));

    let decisions_resolved = fs::read_to_string(&decisions_path).unwrap();
    assert!(decisions_resolved.contains(
        "<summary>[x] [high] Which retry cap should sync enforce? (01-sync-engine, Resolved)</summary>"
    ));
    assert!(decisions_resolved.contains("**Answer:** Cap retries at 3 attempts with jitter."));

    // 5. Explicit `writer question sync` is idempotent when already up to date
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "sync"])
        .assert()
        .success()
        .stdout(predicate::str::contains("already up to date"));

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "sync", "--plain"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "synced=03-decisions.md total=1 open=0 resolved=1 high=1",
        ));

    // 6. A feature question appended via `section append` without syncing MUST be flagged by `writer check`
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
            "<details>\n<summary>[ ] [low] Unsynced manual question?</summary>\n\n**Why:** Added directly via section append.\n\n</details>",
        ])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("questions-index-sync"))
        .stderr(predicate::str::contains("Unsynced manual question?"))
        .stderr(predicate::str::contains("writer question sync"));

    // 7. A `<details>` question without `**Why:**` MUST be blocked by `question-structure`
    let before_bad = fs::read_to_string(&impl_path).unwrap();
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
            "<details>\n<summary>[ ] [low] Question with no why?</summary>\n\n</details>",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("question-structure"))
        .stderr(predicate::str::contains("**Why:**"));
    assert_eq!(fs::read_to_string(&impl_path).unwrap(), before_bad);

    // 8. Running `writer question sync` fixes `questions-index-sync` and passes `writer check --strict`
    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["question", "sync"])
        .assert()
        .success();

    writer_cmd()
        .current_dir(&repo)
        .env("WRITER_MD_CONFIG", &cfg)
        .args(["check", "--strict"])
        .assert()
        .success();
}
