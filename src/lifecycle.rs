use crate::editor::append_section_body;
use crate::error::{Result, WriterError};
use crate::linter::{LintConfig, lint_markdown};
use crate::markdown::{
    QuestionPriority, extract_open_questions, extract_questions, extract_section,
    update_frontmatter_field,
};
use crate::scaffold::validate_slug;
use crate::schema::{
    DocStatus, FEATURE_IMPLEMENTATION_FILE, FEATURE_OVERVIEW_FILE, FEATURE_UPDATES_FILE,
    PROJECT_ARCHITECTURE_FILE, PROJECT_CHANGELOG_FILE, PROJECT_DECISIONS_FILE,
    PROJECT_OVERVIEW_FILE, humanize_slug,
};
use crate::target::{resolve_feature_folder, split_numeric_prefix};
use chrono::NaiveDate;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct AppendEntryResult {
    pub relative_path: String,
    pub path: PathBuf,
    pub heading: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestionAddResult {
    pub relative_path: String,
    pub path: PathBuf,
    pub question: String,
    pub priority: QuestionPriority,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestionResolveResult {
    pub relative_path: String,
    pub path: PathBuf,
    pub resolved_question: String,
    pub answer: String,
    pub promoted_decision: Option<AppendEntryResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FeatureFinishResult {
    pub project: String,
    pub feature: String,
    pub status: DocStatus,
    pub date: String,
    pub updated_files: Vec<String>,
    pub changelog_entry: String,
    pub architecture_review_required: bool,
    pub architecture_note: Option<String>,
}

pub struct DecisionInput<'a> {
    pub title: &'a str,
    pub context: &'a str,
    pub decision: &'a str,
    pub tradeoffs: &'a str,
    pub feature: Option<&'a str>,
    pub date: &'a str,
}

pub struct AddQuestionInput<'a> {
    pub question: &'a str,
    pub priority: QuestionPriority,
    pub reason: Option<&'a str>,
    pub feature: Option<&'a str>,
    pub date: &'a str,
}

pub struct ResolveQuestionInput<'a> {
    pub query: &'a str,
    pub answer: &'a str,
    pub feature: Option<&'a str>,
    pub promote_decision_title: Option<&'a str>,
    pub tradeoffs: Option<&'a str>,
    pub date: &'a str,
}

fn resolve_feature_slug(project_dir: &Path, raw: &str) -> Result<String> {
    let validated = validate_slug("feature", raw)?;
    Ok(resolve_feature_folder(project_dir, &validated).unwrap_or(validated))
}

pub fn add_feature_update(
    project_dir: &Path,
    feature_slug: &str,
    title: &str,
    summary: &str,
    date: &str,
    lint_cfg: &LintConfig,
) -> Result<AppendEntryResult> {
    let feature = resolve_feature_slug(project_dir, feature_slug)?;
    let title = require_non_empty(title, "update add")?;
    let summary = require_non_empty(summary, "update add")?;

    let rel = format!("features/{feature}/{FEATURE_UPDATES_FILE}");
    let path = project_dir.join(&rel);
    if !path.is_file() {
        return Err(WriterError::NoteNotFound {
            target: format!("feature:{feature}/updates"),
            path,
        });
    }

    let existing = fs::read_to_string(&path).map_err(|source| WriterError::IoRead {
        path: path.clone(),
        source,
    })?;

    let heading = format!("{date} | {title}");
    let entry = format!("### {heading}\n\n{}", ensure_sentence_end(summary));
    let candidate = insert_dated_subsection_in_order(
        &existing,
        "Updates | Feature History",
        date,
        &entry,
        date,
        &path,
    )?;

    validate_before_save(&rel, &candidate, lint_cfg)?;
    fs::write(&path, &candidate).map_err(|source| WriterError::IoWrite {
        path: path.clone(),
        source,
    })?;

    Ok(AppendEntryResult {
        relative_path: rel,
        path,
        heading,
        date: date.to_string(),
    })
}

pub fn add_decision(
    project_dir: &Path,
    input: &DecisionInput<'_>,
    lint_cfg: &LintConfig,
) -> Result<AppendEntryResult> {
    let title = require_non_empty(input.title, "decision add")?;
    let context = require_non_empty(input.context, "decision add")?;
    let decision = require_non_empty(input.decision, "decision add")?;
    let tradeoffs = require_non_empty(input.tradeoffs, "decision add")?;

    let (rel, section_name) = match input.feature {
        Some(feat) => {
            let slug = resolve_feature_slug(project_dir, feat)?;
            (
                format!("features/{slug}/{FEATURE_IMPLEMENTATION_FILE}"),
                "Decisions | Choices & Open Questions",
            )
        }
        None => (
            PROJECT_DECISIONS_FILE.to_string(),
            "Decisions | Recorded Choices",
        ),
    };

    let path = project_dir.join(&rel);
    if !path.is_file() {
        return Err(WriterError::NoteNotFound {
            target: rel.clone(),
            path,
        });
    }

    let existing = fs::read_to_string(&path).map_err(|source| WriterError::IoRead {
        path: path.clone(),
        source,
    })?;

    let heading = format!("{} | {title}", input.date);
    let body = build_decision_body(context, decision, tradeoffs);
    let entry = format!("### {heading}\n\n{body}");

    let candidate = insert_dated_subsection_in_order(
        &existing,
        section_name,
        input.date,
        &entry,
        input.date,
        &path,
    )?;
    validate_before_save(&rel, &candidate, lint_cfg)?;
    fs::write(&path, &candidate).map_err(|source| WriterError::IoWrite {
        path: path.clone(),
        source,
    })?;

    Ok(AppendEntryResult {
        relative_path: rel,
        path,
        heading,
        date: input.date.to_string(),
    })
}

pub fn add_question(
    project_dir: &Path,
    input: &AddQuestionInput<'_>,
    lint_cfg: &LintConfig,
) -> Result<QuestionAddResult> {
    let question = require_non_empty(input.question, "question add")?;
    let reason = input
        .reason
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ensure_sentence_end);

    let (rel, section_name) = match input.feature {
        Some(feat) => {
            let slug = resolve_feature_slug(project_dir, feat)?;
            (
                format!("features/{slug}/{FEATURE_IMPLEMENTATION_FILE}"),
                "Decisions | Choices & Open Questions",
            )
        }
        None => (
            PROJECT_DECISIONS_FILE.to_string(),
            "Questions | Open Questions",
        ),
    };

    let path = project_dir.join(&rel);
    if !path.is_file() {
        return Err(WriterError::NoteNotFound {
            target: rel.clone(),
            path,
        });
    }

    let existing = fs::read_to_string(&path).map_err(|source| WriterError::IoRead {
        path: path.clone(),
        source,
    })?;

    let block = match &reason {
        Some(why) => format!(
            "<details>\n<summary>[ ] [{}] {question}</summary>\n\n**Why:** {why}\n\n</details>",
            input.priority.as_str()
        ),
        None => format!(
            "<details>\n<summary>[ ] [{}] {question}</summary>\n\n</details>",
            input.priority.as_str()
        ),
    };
    let (candidate, _) = append_section_body(&existing, section_name, &block, input.date, &path)?;
    validate_before_save(&rel, &candidate, lint_cfg)?;
    fs::write(&path, &candidate).map_err(|source| WriterError::IoWrite {
        path: path.clone(),
        source,
    })?;

    Ok(QuestionAddResult {
        relative_path: rel,
        path,
        question: question.to_string(),
        priority: input.priority,
        reason,
    })
}

pub fn resolve_question(
    project_dir: &Path,
    input: &ResolveQuestionInput<'_>,
    lint_cfg: &LintConfig,
) -> Result<QuestionResolveResult> {
    let query = require_non_empty(input.query, "question resolve")?;
    let answer = require_non_empty(input.answer, "question resolve")?;

    let rel = match input.feature {
        Some(feat) => {
            let slug = resolve_feature_slug(project_dir, feat)?;
            format!("features/{slug}/{FEATURE_IMPLEMENTATION_FILE}")
        }
        None => PROJECT_DECISIONS_FILE.to_string(),
    };

    let path = project_dir.join(&rel);
    if !path.is_file() {
        return Err(WriterError::NoteNotFound {
            target: rel.clone(),
            path,
        });
    }

    let existing = fs::read_to_string(&path).map_err(|source| WriterError::IoRead {
        path: path.clone(),
        source,
    })?;

    let open: Vec<_> = extract_questions(&existing, &rel, None)
        .into_iter()
        .filter(|q| !q.resolved)
        .collect();
    let query_lower = query.to_ascii_lowercase();
    let matches: Vec<_> = open
        .iter()
        .filter(|q| q.text.to_ascii_lowercase().contains(&query_lower))
        .collect();

    if matches.is_empty() {
        return Err(WriterError::QuestionNotFound {
            query: query.to_string(),
            path,
        });
    }
    if matches.len() > 1 {
        let rendered = matches
            .iter()
            .map(|q| format!("  - L{}: {}", q.line, q.text))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(WriterError::AmbiguousQuestion {
            query: query.to_string(),
            path,
            matches: rendered,
        });
    }

    let matched = matches[0];
    let mut lines: Vec<String> = existing.lines().map(ToOwned::to_owned).collect();
    let target_idx = matched.line - 1;
    if matched.is_details_block {
        lines[target_idx] = format!(
            "<summary>[x] [{}] {} (Resolved {})</summary>",
            matched.priority.as_str(),
            matched.text,
            input.date
        );
        let close_idx = matched.end_line - 1;
        let answer_line = format!(
            "**Answer ({}):** {}",
            input.date,
            ensure_sentence_end(answer)
        );
        let needs_leading_blank = close_idx > 0 && !lines[close_idx - 1].trim().is_empty();
        let mut insert_lines = Vec::with_capacity(3);
        if needs_leading_blank {
            insert_lines.push(String::new());
        }
        insert_lines.push(answer_line);
        insert_lines.push(String::new());
        lines.splice(close_idx..close_idx, insert_lines);
    } else {
        let prio_prefix = if matched.priority == QuestionPriority::High {
            "[high] "
        } else {
            ""
        };
        lines[target_idx] = format!(
            "- [x] {prio_prefix}{} — Resolved ({}): {}",
            matched.text, input.date, answer
        );
    }

    let mut candidate = lines.join("\n");
    candidate.push('\n');
    candidate = update_frontmatter_field(&candidate, "updated", input.date);

    let mut promoted_decision = None;
    if let Some(decision_title) = input.promote_decision_title {
        let decision_title = require_non_empty(decision_title, "question resolve")?;
        let tradeoffs = input
            .tradeoffs
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or(WriterError::EmptyInput {
                command: "question resolve --promote-decision --tradeoffs",
            })?;
        let heading = format!("{} | {decision_title}", input.date);
        let section_name = if input.feature.is_some() {
            "Decisions | Choices & Open Questions"
        } else {
            "Decisions | Recorded Choices"
        };
        let context = match &matched.reason {
            Some(why) => format!("Question raised: {} {why}", matched.text),
            None => format!("Question raised: {}", matched.text),
        };
        let body = build_decision_body(&context, answer, tradeoffs);
        let entry = format!("### {heading}\n\n{body}");

        let with_decision = insert_dated_subsection_in_order(
            &candidate,
            section_name,
            input.date,
            &entry,
            input.date,
            &path,
        )?;
        candidate = with_decision;
        promoted_decision = Some(AppendEntryResult {
            relative_path: rel.clone(),
            path: path.clone(),
            heading,
            date: input.date.to_string(),
        });
    }

    validate_before_save(&rel, &candidate, lint_cfg)?;
    fs::write(&path, &candidate).map_err(|source| WriterError::IoWrite {
        path: path.clone(),
        source,
    })?;

    Ok(QuestionResolveResult {
        relative_path: rel,
        path,
        resolved_question: matched.text.clone(),
        answer: answer.to_string(),
        promoted_decision,
    })
}

pub fn finish_feature(
    project_dir: &Path,
    project_slug: &str,
    feature_slug: &str,
    summary: &str,
    arch_changed: bool,
    date: &str,
    lint_cfg: &LintConfig,
) -> Result<FeatureFinishResult> {
    let feature = resolve_feature_slug(project_dir, feature_slug)?;
    let summary = require_non_empty(summary, "feature finish")?;

    let overview_path = project_dir.join(PROJECT_OVERVIEW_FILE);
    let changelog_path = project_dir.join(PROJECT_CHANGELOG_FILE);
    if !overview_path.is_file() || !changelog_path.is_file() {
        return Err(WriterError::ProjectNotFound {
            project: project_slug.to_string(),
            path: project_dir.to_path_buf(),
        });
    }

    let feat_dir = project_dir.join("features").join(&feature);
    let feat_overview_path = feat_dir.join(FEATURE_OVERVIEW_FILE);
    let feat_impl_path = feat_dir.join(FEATURE_IMPLEMENTATION_FILE);
    let feat_updates_path = feat_dir.join(FEATURE_UPDATES_FILE);

    for p in [&feat_overview_path, &feat_impl_path, &feat_updates_path] {
        if !p.is_file() {
            return Err(WriterError::NoteNotFound {
                target: format!("feature:{feature}"),
                path: p.clone(),
            });
        }
    }

    // Step 1: Check for unresolved open questions inside feature implementation.md
    let feat_impl_raw = fs::read_to_string(&feat_impl_path).map_err(|source| WriterError::IoRead {
        path: feat_impl_path.clone(),
        source,
    })?;
    let impl_rel = format!("features/{feature}/{FEATURE_IMPLEMENTATION_FILE}");
    let unresolved = extract_open_questions(&feat_impl_raw, &impl_rel);
    if !unresolved.is_empty() {
        let details = unresolved
            .iter()
            .map(|q| format!("  - {}:L{} {}", q.source, q.line, q.text))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(WriterError::UnresolvedOpenQuestions {
            feature,
            count: unresolved.len(),
            details,
        });
    }

    // Step 2: Prepare all candidate documents in memory before writing anything
    let feat_overview_raw =
        fs::read_to_string(&feat_overview_path).map_err(|source| WriterError::IoRead {
            path: feat_overview_path.clone(),
            source,
        })?;
    let feat_updates_raw =
        fs::read_to_string(&feat_updates_path).map_err(|source| WriterError::IoRead {
            path: feat_updates_path.clone(),
            source,
        })?;
    let proj_overview_raw =
        fs::read_to_string(&overview_path).map_err(|source| WriterError::IoRead {
            path: overview_path.clone(),
            source,
        })?;
    let changelog_raw =
        fs::read_to_string(&changelog_path).map_err(|source| WriterError::IoRead {
            path: changelog_path.clone(),
            source,
        })?;

    let new_feat_overview = update_frontmatter_field(
        &update_frontmatter_field(&feat_overview_raw, "status", DocStatus::Done.as_str()),
        "updated",
        date,
    );
    let new_feat_impl = update_frontmatter_field(
        &update_frontmatter_field(&feat_impl_raw, "status", DocStatus::Done.as_str()),
        "updated",
        date,
    );
    let new_feat_updates = update_frontmatter_field(
        &update_frontmatter_field(&feat_updates_raw, "status", DocStatus::Done.as_str()),
        "updated",
        date,
    );

    let new_proj_overview = update_overview_feature_status(
        &proj_overview_raw,
        &feature,
        DocStatus::Done,
        date,
    );

    let feature_title = humanize_slug(split_numeric_prefix(&feature).1);
    let changelog_heading = format!("{date} | Feature Completed — {feature_title}");
    let changelog_body = format!(
        "### {changelog_heading}\n\n{} Linked feature docs live at `features/{feature}/overview.md`.",
        ensure_sentence_end(summary)
    );
    let new_changelog = insert_dated_subsection_in_order(
        &changelog_raw,
        "Changelog | Release & Feature History",
        date,
        &changelog_body,
        date,
        &changelog_path,
    )?;

    // Step 3: Validate every mutated document BEFORE writing any file to disk
    let pending: Vec<(String, PathBuf, String)> = vec![
        (
            format!("features/{feature}/{FEATURE_OVERVIEW_FILE}"),
            feat_overview_path,
            new_feat_overview,
        ),
        (impl_rel, feat_impl_path, new_feat_impl),
        (
            format!("features/{feature}/{FEATURE_UPDATES_FILE}"),
            feat_updates_path,
            new_feat_updates,
        ),
        (
            PROJECT_OVERVIEW_FILE.to_string(),
            overview_path,
            new_proj_overview,
        ),
        (
            PROJECT_CHANGELOG_FILE.to_string(),
            changelog_path,
            new_changelog,
        ),
    ];

    let mut failed_reports = Vec::new();
    let mut total_errors = 0usize;
    let mut total_warnings = 0usize;
    for (rel, _, content) in &pending {
        let report = lint_markdown(rel, content, lint_cfg);
        if report.has_blocking_errors(false) {
            total_errors += report.error_count;
            total_warnings += report.warning_count;
            failed_reports.push(report);
        }
    }
    if !failed_reports.is_empty() {
        return Err(WriterError::LintFailed {
            reports: failed_reports,
            error_count: total_errors,
            warning_count: total_warnings,
        });
    }

    // Step 4: Persist all validated documents
    let mut updated_files = Vec::with_capacity(pending.len());
    for (rel, path, content) in pending {
        fs::write(&path, content).map_err(|source| WriterError::IoWrite { path, source })?;
        updated_files.push(rel);
    }

    let architecture_note = if arch_changed {
        Some(format!(
            "Architecture change flagged: review and update `{PROJECT_ARCHITECTURE_FILE}` to reflect `{feature}`."
        ))
    } else {
        None
    };

    Ok(FeatureFinishResult {
        project: project_slug.to_string(),
        feature,
        status: DocStatus::Done,
        date: date.to_string(),
        updated_files,
        changelog_entry: changelog_heading,
        architecture_review_required: arch_changed,
        architecture_note,
    })
}

fn update_overview_feature_status(
    overview_markdown: &str,
    feature_slug: &str,
    status: DocStatus,
    date: &str,
) -> String {
    let target_needle = format!("[[features/{feature_slug}/overview");
    let mut lines: Vec<String> = overview_markdown.lines().map(ToOwned::to_owned).collect();

    for line in &mut lines {
        if line.contains(&target_needle) {
            if let Some((prefix, _)) = line.split_once(" — `") {
                *line = format!("{prefix} — `{}`", status.as_str());
            } else {
                *line = format!("{} — `{}`", line.trim_end(), status.as_str());
            }
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    update_frontmatter_field(&out, "updated", date)
}

fn build_decision_body(context: &str, decision: &str, tradeoffs: &str) -> String {
    [
        format!("**Context:** {}", ensure_sentence_end(context)),
        format!("**Decision:** {}", ensure_sentence_end(decision)),
        format!("**Trade-offs:** {}", ensure_sentence_end(tradeoffs)),
    ]
    .join("\n\n")
}

fn insert_dated_subsection_in_order(
    markdown: &str,
    section_query: &str,
    entry_date: &str,
    entry_block: &str,
    updated_date: &str,
    path: &Path,
) -> Result<String> {
    let normalized = markdown.replace("\r\n", "\n");
    let extracted = extract_section(&normalized, section_query, path)?;
    let lines: Vec<String> = normalized.lines().map(ToOwned::to_owned).collect();

    let heading_idx = extracted.start_line - 1;
    let body_slice = &lines[heading_idx + 1..extracted.end_line];

    let mut active_fence: Option<(char, usize)> = None;
    let mut insert_pos: Option<usize> = None;

    for (idx, line) in body_slice.iter().enumerate() {
        let trimmed = line.trim_start();
        if let Some((fence_char, fence_len)) = active_fence {
            let count = trimmed.chars().take_while(|&c| c == fence_char).count();
            if count >= fence_len && trimmed[count..].trim().is_empty() {
                active_fence = None;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            let count = trimmed.chars().take_while(|&c| c == '`').count();
            active_fence = Some(('`', count));
            continue;
        }
        if trimmed.starts_with("~~~") {
            let count = trimmed.chars().take_while(|&c| c == '~').count();
            active_fence = Some(('~', count));
            continue;
        }

        if let Some(sub_date) = parse_dated_h3_prefix(trimmed)
            && sub_date > entry_date
        {
            insert_pos = Some(idx);
            break;
        }
    }

    let Some(pos) = insert_pos else {
        let (appended, _) =
            append_section_body(&normalized, section_query, entry_block, updated_date, path)?;
        return Ok(appended);
    };

    let mut before: Vec<String> = body_slice[..pos].to_vec();
    while before.last().is_some_and(|l| l.trim().is_empty()) {
        before.pop();
    }

    let entry_lines: Vec<String> = entry_block
        .trim_matches('\n')
        .lines()
        .map(ToOwned::to_owned)
        .collect();
    let after: Vec<String> = body_slice[pos..].to_vec();

    let mut rebuilt = Vec::with_capacity(lines.len() + entry_lines.len() + 3);
    rebuilt.extend_from_slice(&lines[..=heading_idx]);
    rebuilt.extend(before);
    rebuilt.push(String::new());
    rebuilt.extend(entry_lines);
    rebuilt.push(String::new());
    rebuilt.extend(after);
    rebuilt.extend_from_slice(&lines[extracted.end_line..]);

    let mut out = rebuilt.join("\n");
    out.push('\n');
    Ok(update_frontmatter_field(&out, "updated", updated_date))
}

fn parse_dated_h3_prefix(trimmed_line: &str) -> Option<&str> {
    let rest = trimmed_line.strip_prefix("### ")?;
    let (candidate, _) = rest.split_once(" | ")?;
    let date = candidate.trim();
    if date.len() == 10 && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok() {
        Some(date)
    } else {
        None
    }
}

fn ensure_sentence_end(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.ends_with('.') || trimmed.ends_with('!') || trimmed.ends_with('?') {
        trimmed.to_string()
    } else {
        format!("{trimmed}.")
    }
}

fn require_non_empty<'a>(val: &'a str, command: &'static str) -> Result<&'a str> {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Err(WriterError::EmptyInput { command });
    }
    Ok(trimmed)
}

fn validate_before_save(rel: &str, candidate: &str, lint_cfg: &LintConfig) -> Result<()> {
    let report = lint_markdown(rel, candidate, lint_cfg);
    if report.has_blocking_errors(false) {
        return Err(WriterError::LintFailed {
            error_count: report.error_count,
            warning_count: report.warning_count,
            reports: vec![report],
        });
    }
    Ok(())
}
