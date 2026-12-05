use crate::config::{REPO_CONFIG_FILE, RepoConfig, validate_project_slug};
use crate::error::{Result, WriterError};
use crate::reader::{WRITER_GUIDELINES_END, WRITER_GUIDELINES_START, agent_instructions};
use crate::schema::{
    DocStatus, FEATURE_IMPLEMENTATION_FILE, FEATURE_OVERVIEW_FILE, FEATURE_UPDATES_FILE,
    FEATURES_SECTION_HEADING, NO_FEATURES_PLACEHOLDER, PROJECT_ARCHITECTURE_FILE,
    PROJECT_CHANGELOG_FILE, PROJECT_DECISIONS_FILE, PROJECT_OVERVIEW_FILE, humanize_slug,
    render_feature_implementation, render_feature_overview, render_feature_updates,
    render_fix_note, render_project_architecture, render_project_changelog,
    render_project_decisions, render_project_overview,
};
use crate::target::{find_feature_by_base_slug, next_feature_number, split_numeric_prefix};
use chrono::{Local, NaiveDate};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const AGENTS_FILE: &str = "AGENTS.md";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentsUpdateAction {
    Created,
    Appended,
    Updated,
}

impl AgentsUpdateAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Appended => "appended",
            Self::Updated => "updated",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentsUpdateResult {
    pub path: PathBuf,
    pub action: AgentsUpdateAction,
}

#[derive(Debug, Clone, Serialize)]
pub struct InitProjectResult {
    pub project: String,
    pub project_dir: PathBuf,
    pub adopted: bool,
    pub created_files: Vec<PathBuf>,
    pub repo_config_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents_update: Option<AgentsUpdateResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateFeatureResult {
    pub project: String,
    pub feature: String,
    pub status: DocStatus,
    pub feature_dir: PathBuf,
    pub created_files: Vec<PathBuf>,
    pub overview_updated: PathBuf,
    pub wikilink: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateFixResult {
    pub project: String,
    pub fix: String,
    pub date: String,
    pub status: DocStatus,
    pub feature: Option<String>,
    pub created_file: PathBuf,
}

pub fn resolve_date(override_date: Option<&str>) -> Result<String> {
    match override_date {
        Some(raw) => {
            let trimmed = raw.trim();
            NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").map_err(|_| WriterError::InvalidDate {
                value: trimmed.to_string(),
            })?;
            Ok(trimmed.to_string())
        }
        None => Ok(Local::now().format("%Y-%m-%d").to_string()),
    }
}

pub fn validate_slug(kind: &'static str, slug: &str) -> Result<String> {
    let trimmed = slug.trim();
    if trimmed.is_empty() {
        return Err(WriterError::InvalidSlug {
            kind,
            slug: slug.to_string(),
            reason: "slug cannot be empty".to_string(),
        });
    }
    if trimmed == "." || trimmed == ".." {
        return Err(WriterError::InvalidSlug {
            kind,
            slug: slug.to_string(),
            reason: "slug cannot be '.' or '..'".to_string(),
        });
    }
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(WriterError::InvalidSlug {
            kind,
            slug: slug.to_string(),
            reason: "slug cannot contain path separators or '..'".to_string(),
        });
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(WriterError::InvalidSlug {
            kind,
            slug: slug.to_string(),
            reason: "slug cannot contain whitespace or control characters".to_string(),
        });
    }
    Ok(trimmed.to_string())
}

pub fn apply_agents_guidelines(path: &Path) -> Result<AgentsUpdateResult> {
    let block = agent_instructions();
    let trimmed_block = block.trim_end_matches('\n');

    let (new_content, action) = if path.exists() {
        let existing = fs::read_to_string(path).map_err(|source| WriterError::IoRead {
            path: path.to_path_buf(),
            source,
        })?;
        let normalized = existing.replace("\r\n", "\n");
        if let (Some(start), Some(end)) = (
            normalized.find(WRITER_GUIDELINES_START),
            normalized.find(WRITER_GUIDELINES_END),
        ) && end >= start
        {
            let end_after = end + WRITER_GUIDELINES_END.len();
            let before = &normalized[..start];
            let after = &normalized[end_after..];
            let mut rebuilt = String::with_capacity(before.len() + trimmed_block.len() + after.len() + 1);
            rebuilt.push_str(before);
            rebuilt.push_str(trimmed_block);
            rebuilt.push_str(after);
            if !rebuilt.ends_with('\n') {
                rebuilt.push('\n');
            }
            (rebuilt, AgentsUpdateAction::Updated)
        } else if normalized.trim().is_empty() {
            (block.to_string(), AgentsUpdateAction::Created)
        } else {
            let trimmed_existing = normalized.trim_end_matches('\n');
            (
                format!("{trimmed_existing}\n\n{block}"),
                AgentsUpdateAction::Appended,
            )
        }
    } else {
        (block.to_string(), AgentsUpdateAction::Created)
    };

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| WriterError::IoWrite {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    fs::write(path, new_content).map_err(|source| WriterError::IoWrite {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(AgentsUpdateResult {
        path: path.to_path_buf(),
        action,
    })
}

pub struct InitProjectOptions<'a> {
    pub projects_root: &'a Path,
    pub project_slug: &'a str,
    pub title_override: Option<&'a str>,
    pub repo_projects_dir: Option<&'a str>,
    pub link_repo: bool,
    pub update_agents: bool,
    pub adopt: bool,
    pub cwd: &'a Path,
    pub date: &'a str,
}

pub fn init_project(opts: &InitProjectOptions<'_>) -> Result<InitProjectResult> {
    let slug = opts.project_slug.trim();
    validate_project_slug(slug)?;

    let project_dir = opts.projects_root.join(slug);
    let base_filenames = [
        PROJECT_OVERVIEW_FILE,
        PROJECT_ARCHITECTURE_FILE,
        PROJECT_CHANGELOG_FILE,
        PROJECT_DECISIONS_FILE,
    ];

    let existed = project_dir.exists();
    if existed {
        if !opts.adopt {
            return Err(WriterError::AlreadyExists {
                kind: "Project",
                path: project_dir,
            });
        }
        for name in base_filenames {
            let candidate = project_dir.join(name);
            if candidate.exists() {
                return Err(WriterError::AlreadyExists {
                    kind: "Project base file",
                    path: candidate,
                });
            }
        }
    }

    let repo_cfg_path = opts.cwd.join(REPO_CONFIG_FILE);
    if opts.link_repo && repo_cfg_path.exists() {
        return Err(WriterError::AlreadyExists {
            kind: "Repository config (.writer.toml)",
            path: repo_cfg_path,
        });
    }

    let display_title = opts
        .title_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| humanize_slug(slug));

    fs::create_dir_all(&project_dir).map_err(|source| WriterError::IoWrite {
        path: project_dir.clone(),
        source,
    })?;

    let files = [
        (
            PROJECT_OVERVIEW_FILE,
            render_project_overview(slug, &display_title, opts.date),
        ),
        (
            PROJECT_ARCHITECTURE_FILE,
            render_project_architecture(slug, &display_title, opts.date),
        ),
        (
            PROJECT_CHANGELOG_FILE,
            render_project_changelog(slug, &display_title, opts.date),
        ),
        (
            PROJECT_DECISIONS_FILE,
            render_project_decisions(slug, &display_title, opts.date),
        ),
    ];

    let mut created_files = Vec::with_capacity(files.len());
    for (name, content) in files {
        let path = project_dir.join(name);
        fs::write(&path, content).map_err(|source| WriterError::IoWrite {
            path: path.clone(),
            source,
        })?;
        created_files.push(path);
    }

    let repo_config_path = if opts.link_repo {
        let repo_cfg = RepoConfig {
            project: slug.to_string(),
            projects_dir: opts.repo_projects_dir.map(ToOwned::to_owned),
            rules: None,
        };
        let toml_text =
            toml::to_string_pretty(&repo_cfg).map_err(|err| WriterError::InvalidConfig {
                path: repo_cfg_path.clone(),
                message: err.to_string(),
            })?;
        fs::write(&repo_cfg_path, toml_text).map_err(|source| WriterError::IoWrite {
            path: repo_cfg_path.clone(),
            source,
        })?;
        Some(repo_cfg_path)
    } else {
        None
    };

    let agents_update = if opts.link_repo && opts.update_agents {
        Some(apply_agents_guidelines(&opts.cwd.join(AGENTS_FILE))?)
    } else {
        None
    };

    Ok(InitProjectResult {
        project: slug.to_string(),
        project_dir,
        adopted: existed && opts.adopt,
        created_files,
        repo_config_path,
        agents_update,
    })
}

pub fn create_feature(
    project_dir: &Path,
    project_slug: &str,
    feature_slug: &str,
    title_override: Option<&str>,
    date: &str,
) -> Result<CreateFeatureResult> {
    let validated_slug = validate_slug("feature", feature_slug)?;
    let overview_path = project_dir.join(PROJECT_OVERVIEW_FILE);
    if !overview_path.is_file() {
        return Err(WriterError::ProjectNotFound {
            project: project_slug.to_string(),
            path: project_dir.to_path_buf(),
        });
    }

    if let Some(existing) = find_feature_by_base_slug(project_dir, &validated_slug) {
        return Err(WriterError::AlreadyExists {
            kind: "Feature",
            path: existing,
        });
    }

    let (explicit_num, base_slug) = split_numeric_prefix(&validated_slug);
    let folder_name = if explicit_num.is_some() {
        validated_slug.clone()
    } else {
        let next_num = next_feature_number(project_dir);
        format!("{next_num:02}-{base_slug}")
    };

    let feature_dir = project_dir.join("features").join(&folder_name);

    let overview_raw = fs::read_to_string(&overview_path).map_err(|source| WriterError::IoRead {
        path: overview_path.clone(),
        source,
    })?;

    let display_title = title_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| humanize_slug(base_slug));

    let wikilink = format!("[[features/{folder_name}/overview|{display_title}]]");
    let updated_overview =
        insert_feature_wikilink(&overview_raw, &wikilink, DocStatus::InProgress, date, &overview_path)?;

    fs::create_dir_all(&feature_dir).map_err(|source| WriterError::IoWrite {
        path: feature_dir.clone(),
        source,
    })?;

    let files = [
        (
            FEATURE_OVERVIEW_FILE,
            render_feature_overview(project_slug, &folder_name, &display_title, date),
        ),
        (
            FEATURE_IMPLEMENTATION_FILE,
            render_feature_implementation(project_slug, &folder_name, &display_title, date),
        ),
        (
            FEATURE_UPDATES_FILE,
            render_feature_updates(project_slug, &folder_name, &display_title, date),
        ),
    ];

    let mut created_files = Vec::with_capacity(files.len());
    for (name, content) in files {
        let path = feature_dir.join(name);
        fs::write(&path, content).map_err(|source| WriterError::IoWrite {
            path: path.clone(),
            source,
        })?;
        created_files.push(path);
    }

    fs::write(&overview_path, updated_overview).map_err(|source| WriterError::IoWrite {
        path: overview_path.clone(),
        source,
    })?;

    Ok(CreateFeatureResult {
        project: project_slug.to_string(),
        feature: folder_name,
        status: DocStatus::InProgress,
        feature_dir,
        created_files,
        overview_updated: overview_path,
        wikilink,
    })
}

pub fn create_fix(
    project_dir: &Path,
    project_slug: &str,
    fix_slug: &str,
    title_override: Option<&str>,
    feature_override: Option<&str>,
    status: DocStatus,
    date: &str,
) -> Result<CreateFixResult> {
    let fix_slug = validate_slug("fix", fix_slug)?;
    let overview_path = project_dir.join(PROJECT_OVERVIEW_FILE);
    if !overview_path.is_file() {
        return Err(WriterError::ProjectNotFound {
            project: project_slug.to_string(),
            path: project_dir.to_path_buf(),
        });
    }

    let feature = match feature_override {
        Some(f) => Some(validate_slug("feature", f)?),
        None => None,
    };

    let fixes_dir = project_dir.join("fixes");
    let filename = format!("{date}-{fix_slug}.md");
    let fix_path = fixes_dir.join(filename);
    if fix_path.exists() {
        return Err(WriterError::AlreadyExists {
            kind: "Fix note",
            path: fix_path,
        });
    }

    let display_title = title_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| humanize_slug(&fix_slug));

    fs::create_dir_all(&fixes_dir).map_err(|source| WriterError::IoWrite {
        path: fixes_dir.clone(),
        source,
    })?;

    let content = render_fix_note(
        project_slug,
        &fix_slug,
        &display_title,
        feature.as_deref(),
        status,
        date,
    );
    fs::write(&fix_path, content).map_err(|source| WriterError::IoWrite {
        path: fix_path.clone(),
        source,
    })?;

    Ok(CreateFixResult {
        project: project_slug.to_string(),
        fix: fix_slug,
        date: date.to_string(),
        status,
        feature,
        created_file: fix_path,
    })
}

fn insert_feature_wikilink(
    overview_markdown: &str,
    wikilink: &str,
    status: DocStatus,
    date: &str,
    overview_path: &Path,
) -> Result<String> {
    let heading_marker = format!("## {FEATURES_SECTION_HEADING}");
    let mut lines: Vec<String> = overview_markdown.lines().map(ToOwned::to_owned).collect();

    // Update frontmatter `updated:` date if present in leading YAML block
    if lines.first().is_some_and(|l| l.trim() == "---") {
        for line in lines.iter_mut().skip(1) {
            if line.trim() == "---" {
                break;
            }
            if line.starts_with("updated:") {
                *line = format!("updated: {date}");
                break;
            }
        }
    }

    let heading_idx = lines
        .iter()
        .position(|l| l.trim() == heading_marker)
        .ok_or_else(|| WriterError::MissingSection {
            section: FEATURES_SECTION_HEADING.to_string(),
            path: overview_path.to_path_buf(),
        })?;

    let section_end = lines
        .iter()
        .enumerate()
        .skip(heading_idx + 1)
        .find(|(_, l)| l.starts_with("## "))
        .map(|(i, _)| i)
        .unwrap_or(lines.len());

    // Remove the empty-state placeholder line inside the Features section if present
    let mut section_body: Vec<String> = lines[heading_idx + 1..section_end]
        .iter()
        .filter(|l| l.trim() != NO_FEATURES_PLACEHOLDER)
        .cloned()
        .collect();

    while section_body.last().is_some_and(|l| l.trim().is_empty()) {
        section_body.pop();
    }

    let entry = format!("- {wikilink} — `{}`", status.as_str());
    let has_bullet = section_body.iter().any(|l| l.trim_start().starts_with("- "));
    if !has_bullet && !section_body.is_empty() {
        section_body.push(String::new());
    }
    section_body.push(entry);

    if section_end < lines.len() {
        section_body.push(String::new());
    }

    let mut rebuilt = Vec::with_capacity(lines.len() + 2);
    rebuilt.extend_from_slice(&lines[..=heading_idx]);
    rebuilt.extend(section_body);
    rebuilt.extend_from_slice(&lines[section_end..]);

    let mut out = rebuilt.join("\n");
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn init_feature_and_fix_scaffold_expected_structure() {
        let tmp = TempDir::new().unwrap();
        let projects_root = tmp.path().join("vault").join("project");
        let repo_dir = tmp.path().join("repo");
        fs::create_dir_all(&repo_dir).unwrap();

        let init = init_project(&InitProjectOptions {
            projects_root: &projects_root,
            project_slug: "my-app",
            title_override: None,
            repo_projects_dir: None,
            link_repo: true,
            update_agents: true,
            adopt: false,
            cwd: &repo_dir,
            date: "2026-12-05",
        })
        .unwrap();
        assert_eq!(init.created_files.len(), 4);
        assert!(init.project_dir.join(PROJECT_OVERVIEW_FILE).is_file());
        assert!(init.project_dir.join(PROJECT_ARCHITECTURE_FILE).is_file());
        assert!(init.project_dir.join(PROJECT_CHANGELOG_FILE).is_file());
        assert!(init.project_dir.join(PROJECT_DECISIONS_FILE).is_file());
        assert!(repo_dir.join(REPO_CONFIG_FILE).is_file());
        assert!(repo_dir.join(AGENTS_FILE).is_file());
        assert_eq!(
            init.agents_update.as_ref().map(|a| a.action),
            Some(AgentsUpdateAction::Created)
        );

        // Duplicate init fails cleanly
        let dup_init = init_project(&InitProjectOptions {
            projects_root: &projects_root,
            project_slug: "my-app",
            title_override: None,
            repo_projects_dir: None,
            link_repo: false,
            update_agents: false,
            adopt: false,
            cwd: &repo_dir,
            date: "2026-12-05",
        });
        assert_eq!(dup_init.unwrap_err().code(), "ALREADY_EXISTS");

        // Create feature
        let feat = create_feature(
            &init.project_dir,
            "my-app",
            "auth-flow",
            None,
            "2026-12-06",
        )
        .unwrap();
        assert_eq!(feat.created_files.len(), 3);
        assert_eq!(feat.status, DocStatus::InProgress);
        assert!(feat.feature_dir.join(FEATURE_OVERVIEW_FILE).is_file());
        assert!(feat.feature_dir.join(FEATURE_IMPLEMENTATION_FILE).is_file());
        assert!(feat.feature_dir.join(FEATURE_UPDATES_FILE).is_file());

        let overview = fs::read_to_string(init.project_dir.join(PROJECT_OVERVIEW_FILE)).unwrap();
        assert!(overview.contains("[[features/01-auth-flow/overview|Auth Flow]] — `in-progress`"));
        assert!(overview.contains("updated: 2026-12-06"));
        assert!(!overview.contains(NO_FEATURES_PLACEHOLDER));

        // Second feature auto-increments to 02-
        let feat2 = create_feature(
            &init.project_dir,
            "my-app",
            "billing",
            None,
            "2026-12-06",
        )
        .unwrap();
        assert_eq!(feat2.feature, "02-billing");
        assert!(feat2.feature_dir.ends_with("02-billing"));

        // Explicit prefix is preserved and shifts next auto-number
        let feat10 = create_feature(
            &init.project_dir,
            "my-app",
            "10-audit-log",
            None,
            "2026-12-06",
        )
        .unwrap();
        assert_eq!(feat10.feature, "10-audit-log");
        let feat11 = create_feature(
            &init.project_dir,
            "my-app",
            "webhooks",
            None,
            "2026-12-06",
        )
        .unwrap();
        assert_eq!(feat11.feature, "11-webhooks");

        // Duplicate feature fails cleanly without touching existing files
        let marker_path = feat.feature_dir.join(FEATURE_OVERVIEW_FILE);
        fs::write(&marker_path, "sentinel").unwrap();
        let dup_feat = create_feature(
            &init.project_dir,
            "my-app",
            "auth-flow",
            None,
            "2026-12-06",
        );
        assert_eq!(dup_feat.unwrap_err().code(), "ALREADY_EXISTS");
        assert_eq!(fs::read_to_string(&marker_path).unwrap(), "sentinel");

        // Create fix
        let fix = create_fix(
            &init.project_dir,
            "my-app",
            "token-expiry",
            None,
            Some("auth-flow"),
            DocStatus::Done,
            "2026-12-07",
        )
        .unwrap();
        assert_eq!(
            fix.created_file,
            init.project_dir.join("fixes").join("2026-12-07-token-expiry.md")
        );
        let fix_text = fs::read_to_string(&fix.created_file).unwrap();
        assert!(fix_text.contains("type: fix"));
        assert!(fix_text.contains("feature: auth-flow"));
        assert!(fix_text.contains("## Problem | What Broke"));
        assert!(fix_text.contains("## Prevention | Guardrails Added"));
    }

    #[test]
    fn apply_agents_guidelines_creates_appends_and_updates_idempotently() {
        let tmp = TempDir::new().unwrap();
        let agents_path = tmp.path().join("AGENTS.md");

        // 1. Existing file with Backlog.md block -> appends without losing Backlog content
        let backlog_block = "\
<!-- BACKLOG.MD GUIDELINES START -->
## Backlog.md Workflow
Use backlog for tasks.
<!-- BACKLOG.MD GUIDELINES END -->
";
        fs::write(&agents_path, backlog_block).unwrap();

        let appended = apply_agents_guidelines(&agents_path).unwrap();
        assert_eq!(appended.action, AgentsUpdateAction::Appended);
        let after_append = fs::read_to_string(&agents_path).unwrap();
        assert!(after_append.contains("<!-- BACKLOG.MD GUIDELINES START -->"));
        assert!(after_append.contains("<!-- WRITER.MD GUIDELINES START -->"));
        assert!(after_append.contains("do not use `backlog.md`'s document section"));

        // 2. Re-running updates in place without duplicating the fenced block
        let updated = apply_agents_guidelines(&agents_path).unwrap();
        assert_eq!(updated.action, AgentsUpdateAction::Updated);
        let after_update = fs::read_to_string(&agents_path).unwrap();
        assert_eq!(
            after_update.matches(WRITER_GUIDELINES_START).count(),
            1
        );
        assert!(after_update.contains("<!-- BACKLOG.MD GUIDELINES START -->"));

        // 3. New file -> Created
        let fresh_path = tmp.path().join("NEW_AGENTS.md");
        let created = apply_agents_guidelines(&fresh_path).unwrap();
        assert_eq!(created.action, AgentsUpdateAction::Created);
        assert!(
            fs::read_to_string(&fresh_path)
                .unwrap()
                .contains(WRITER_GUIDELINES_START)
        );
    }
}
