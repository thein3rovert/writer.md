use crate::error::{Result, WriterError};
use crate::lifecycle::format_synced_question_summary;
use crate::linter::{Diagnostic, LintConfig, LintReport, Severity, lint_markdown};
use crate::markdown::{
    QUESTIONS_INDEX_END, QUESTIONS_INDEX_START, extract_questions, extract_section,
    update_frontmatter_field,
};
use crate::schema::{
    FEATURE_IMPLEMENTATION_FILE, FEATURE_OVERVIEW_FILE, FEATURE_UPDATES_FILE,
    PROJECT_ARCHITECTURE_FILE, PROJECT_CHANGELOG_FILE, PROJECT_DECISIONS_FILE,
    PROJECT_OVERVIEW_FILE,
};
use crate::target::{ResolvedNote, resolve_feature_folder, resolve_note_target};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionEditMode {
    Set,
    Append,
}

#[derive(Debug, Clone, Serialize)]
pub struct WriteNoteResult {
    pub relative_path: String,
    pub path: PathBuf,
    pub section: Option<String>,
    pub report: LintReport,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub total_files: usize,
    pub total_errors: usize,
    pub total_warnings: usize,
    pub passed: bool,
    pub reports: Vec<LintReport>,
}

pub fn write_validated_note(
    project_dir: &Path,
    target: &str,
    new_markdown: &str,
    date: &str,
    lint_cfg: &LintConfig,
    strict: bool,
) -> Result<WriteNoteResult> {
    let resolved = resolve_note_target(project_dir, target)?;
    let normalized = normalize_trailing_newline(new_markdown);
    let candidate = update_frontmatter_field(&normalized, "updated", date);

    let report = lint_markdown(&resolved.relative_path, &candidate, lint_cfg);
    if report.has_blocking_errors(strict) {
        return Err(WriterError::LintFailed {
            error_count: report.error_count,
            warning_count: report.warning_count,
            reports: vec![report],
        });
    }

    fs::write(&resolved.path, &candidate).map_err(|source| WriterError::IoWrite {
        path: resolved.path.clone(),
        source,
    })?;

    Ok(WriteNoteResult {
        relative_path: resolved.relative_path,
        path: resolved.path,
        section: None,
        report,
    })
}

pub struct SectionEditRequest<'a> {
    pub project_dir: &'a Path,
    pub target: &'a str,
    pub section_query: &'a str,
    pub body_input: &'a str,
    pub mode: SectionEditMode,
    pub date: &'a str,
    pub lint_cfg: &'a LintConfig,
    pub strict: bool,
}

pub fn edit_section_validated(req: &SectionEditRequest<'_>) -> Result<WriteNoteResult> {
    let resolved = resolve_note_target(req.project_dir, req.target)?;
    let existing = fs::read_to_string(&resolved.path).map_err(|source| WriterError::IoRead {
        path: resolved.path.clone(),
        source,
    })?;

    let (candidate, matched_heading) = match req.mode {
        SectionEditMode::Set => replace_section_body(
            &existing,
            req.section_query,
            req.body_input,
            req.date,
            &resolved.path,
        )?,
        SectionEditMode::Append => append_section_body(
            &existing,
            req.section_query,
            req.body_input,
            req.date,
            &resolved.path,
        )?,
    };

    let report = lint_markdown(&resolved.relative_path, &candidate, req.lint_cfg);
    if report.has_blocking_errors(req.strict) {
        return Err(WriterError::LintFailed {
            error_count: report.error_count,
            warning_count: report.warning_count,
            reports: vec![report],
        });
    }

    fs::write(&resolved.path, &candidate).map_err(|source| WriterError::IoWrite {
        path: resolved.path.clone(),
        source,
    })?;

    Ok(WriteNoteResult {
        relative_path: resolved.relative_path,
        path: resolved.path,
        section: Some(matched_heading),
        report,
    })
}

pub fn replace_section_body(
    markdown: &str,
    section_query: &str,
    new_body: &str,
    date: &str,
    path: &Path,
) -> Result<(String, String)> {
    let slice = extract_section(markdown, section_query, path)?;
    let lines: Vec<&str> = markdown.lines().collect();

    let heading_idx = slice.start_line - 1;
    let heading_line = lines[heading_idx];
    let after_idx = slice.end_line;

    // Strip redundant leading heading if caller included it in new_body
    let mut body_lines: Vec<&str> = new_body.trim().lines().collect();
    if let Some(first) = body_lines.first()
        && first.trim() == heading_line.trim()
    {
        body_lines.remove(0);
        while body_lines.first().is_some_and(|l| l.trim().is_empty()) {
            body_lines.remove(0);
        }
    }

    let mut rebuilt: Vec<String> = Vec::with_capacity(lines.len() + body_lines.len());
    for line in &lines[..=heading_idx] {
        rebuilt.push((*line).to_string());
    }
    if !body_lines.is_empty() {
        rebuilt.push(String::new());
        for line in body_lines {
            rebuilt.push(line.to_string());
        }
    }
    if after_idx < lines.len() {
        rebuilt.push(String::new());
        for line in &lines[after_idx..] {
            rebuilt.push((*line).to_string());
        }
    }

    let mut out = rebuilt.join("\n");
    out.push('\n');
    let updated = update_frontmatter_field(&out, "updated", date);
    Ok((updated, slice.heading))
}

pub fn append_section_body(
    markdown: &str,
    section_query: &str,
    addition: &str,
    date: &str,
    path: &Path,
) -> Result<(String, String)> {
    let slice = extract_section(markdown, section_query, path)?;
    let lines: Vec<&str> = markdown.lines().collect();

    let heading_idx = slice.start_line - 1;
    let after_idx = slice.end_line;

    let mut existing_section: Vec<String> = lines[heading_idx..after_idx]
        .iter()
        .map(|l| (*l).to_string())
        .collect();
    while existing_section.last().is_some_and(|l| l.trim().is_empty()) {
        existing_section.pop();
    }

    let trimmed_add = addition.trim();
    if !trimmed_add.is_empty() {
        existing_section.push(String::new());
        for line in trimmed_add.lines() {
            existing_section.push(line.to_string());
        }
    }

    let mut rebuilt: Vec<String> = Vec::with_capacity(lines.len() + 4);
    for line in &lines[..heading_idx] {
        rebuilt.push((*line).to_string());
    }
    rebuilt.extend(existing_section);
    if after_idx < lines.len() {
        rebuilt.push(String::new());
        for line in &lines[after_idx..] {
            rebuilt.push((*line).to_string());
        }
    }

    let mut out = rebuilt.join("\n");
    out.push('\n');
    let updated = update_frontmatter_field(&out, "updated", date);
    Ok((updated, slice.heading))
}

pub fn check_notes(
    project_dir: &Path,
    project_slug: &str,
    target_opt: Option<&str>,
    lint_cfg: &LintConfig,
    strict: bool,
) -> Result<CheckResult> {
    let notes = collect_check_targets(project_dir, project_slug, target_opt)?;
    let mut reports = Vec::with_capacity(notes.len());
    let mut total_errors = 0usize;
    let mut total_warnings = 0usize;

    let synced_index_block = if lint_cfg.questions_index_sync != Severity::Off {
        read_synced_questions_index_block(project_dir)
    } else {
        None
    };

    for note in notes {
        let content = fs::read_to_string(&note.path).map_err(|source| WriterError::IoRead {
            path: note.path.clone(),
            source,
        })?;
        let mut report = lint_markdown(&note.relative_path, &content, lint_cfg);
        if lint_cfg.questions_index_sync != Severity::Off
            && let Some(slug) = feature_slug_from_impl_rel(&note.relative_path)
        {
            check_feature_questions_synced(
                &note.relative_path,
                slug,
                &content,
                synced_index_block.as_deref(),
                lint_cfg.questions_index_sync,
                &mut report,
            );
        }
        total_errors += report.error_count;
        total_warnings += report.warning_count;
        reports.push(report);
    }

    let passed = total_errors == 0 && (!strict || total_warnings == 0);
    Ok(CheckResult {
        total_files: reports.len(),
        total_errors,
        total_warnings,
        passed,
        reports,
    })
}

fn read_synced_questions_index_block(project_dir: &Path) -> Option<String> {
    let decisions_path = project_dir.join(PROJECT_DECISIONS_FILE);
    let raw = fs::read_to_string(decisions_path).ok()?;
    let start = raw.find(QUESTIONS_INDEX_START)?;
    let end_rel = raw[start..].find(QUESTIONS_INDEX_END)?;
    Some(raw[start..start + end_rel + QUESTIONS_INDEX_END.len()].to_string())
}

fn feature_slug_from_impl_rel(rel: &str) -> Option<&str> {
    let rest = rel.strip_prefix("features/")?;
    let suffix = format!("/{FEATURE_IMPLEMENTATION_FILE}");
    let slug = rest.strip_suffix(&suffix)?;
    if !slug.is_empty() && !slug.contains('/') {
        Some(slug)
    } else {
        None
    }
}

fn check_feature_questions_synced(
    rel: &str,
    slug: &str,
    content: &str,
    synced_index_block: Option<&str>,
    severity: Severity,
    report: &mut LintReport,
) {
    let questions = extract_questions(content, rel, Some(slug));
    if questions.is_empty() {
        return;
    }

    let mut added = false;
    for q in questions {
        let expected_summary = format_synced_question_summary(&q);
        let is_present = synced_index_block.is_some_and(|blk| blk.contains(&expected_summary));
        if !is_present {
            report.diagnostics.push(Diagnostic {
                file: rel.to_string(),
                line: q.line,
                rule: "questions-index-sync".to_string(),
                severity,
                message: format!(
                    "Feature question `{}` is missing or out of sync in `03-decisions.md`.",
                    q.text
                ),
                hint: "Run `writer question sync` to update the Feature Questions index in `03-decisions.md`."
                    .to_string(),
            });
            added = true;
        }
    }

    if added {
        report
            .diagnostics
            .sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.rule.cmp(&b.rule)));
        report.error_count = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        report.warning_count = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warn)
            .count();
    }
}

fn collect_check_targets(
    project_dir: &Path,
    project_slug: &str,
    target_opt: Option<&str>,
) -> Result<Vec<ResolvedNote>> {
    if !project_dir.join(PROJECT_OVERVIEW_FILE).is_file() {
        return Err(WriterError::ProjectNotFound {
            project: project_slug.to_string(),
            path: project_dir.to_path_buf(),
        });
    }

    if let Some(target) = target_opt {
        let trimmed = target.trim();
        // `feature:<slug>` without `/<file>` checks the whole feature folder
        if let Some(rest) = trimmed.strip_prefix("feature:")
            && !rest.contains('/')
        {
            let slug = rest.trim();
            let folder =
                resolve_feature_folder(project_dir, slug).unwrap_or_else(|| slug.to_string());
            let feat_dir = project_dir.join("features").join(&folder);
            if !feat_dir.is_dir() {
                return Err(WriterError::NoteNotFound {
                    target: target.to_string(),
                    path: feat_dir,
                });
            }
            let mut files = Vec::new();
            for name in [
                FEATURE_OVERVIEW_FILE,
                FEATURE_IMPLEMENTATION_FILE,
                FEATURE_UPDATES_FILE,
            ] {
                let p = feat_dir.join(name);
                if p.is_file() {
                    files.push(ResolvedNote {
                        relative_path: format!("features/{folder}/{name}"),
                        path: p,
                    });
                }
            }
            return Ok(files);
        }

        let single = resolve_note_target(project_dir, trimmed)?;
        return Ok(vec![single]);
    }

    // Whole project scan
    let mut notes = Vec::new();
    for base in [
        PROJECT_OVERVIEW_FILE,
        PROJECT_ARCHITECTURE_FILE,
        PROJECT_CHANGELOG_FILE,
        PROJECT_DECISIONS_FILE,
    ] {
        let p = project_dir.join(base);
        if p.is_file() {
            notes.push(ResolvedNote {
                relative_path: base.to_string(),
                path: p,
            });
        }
    }

    let features_dir = project_dir.join("features");
    if features_dir.is_dir() {
        let mut slugs: Vec<String> = fs::read_dir(&features_dir)
            .map_err(|source| WriterError::IoRead {
                path: features_dir.clone(),
                source,
            })?
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        slugs.sort();

        for slug in slugs {
            let feat_dir = features_dir.join(&slug);
            for name in [
                FEATURE_OVERVIEW_FILE,
                FEATURE_IMPLEMENTATION_FILE,
                FEATURE_UPDATES_FILE,
            ] {
                let p = feat_dir.join(name);
                if p.is_file() {
                    notes.push(ResolvedNote {
                        relative_path: format!("features/{slug}/{name}"),
                        path: p,
                    });
                }
            }
        }
    }

    let fixes_dir = project_dir.join("fixes");
    if fixes_dir.is_dir() {
        let mut fix_files: Vec<String> = fs::read_dir(&fixes_dir)
            .map_err(|source| WriterError::IoRead {
                path: fixes_dir.clone(),
                source,
            })?
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.ends_with(".md"))
            .collect();
        fix_files.sort();

        for name in fix_files {
            notes.push(ResolvedNote {
                relative_path: format!("fixes/{name}"),
                path: fixes_dir.join(&name),
            });
        }
    }

    Ok(notes)
}

fn normalize_trailing_newline(s: &str) -> String {
    if s.ends_with('\n') {
        s.to_string()
    } else {
        format!("{s}\n")
    }
}
