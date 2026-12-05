use crate::error::{Result, WriterError};
use crate::schema::{
    FEATURE_IMPLEMENTATION_FILE, FEATURE_OVERVIEW_FILE, FEATURE_UPDATES_FILE,
    PROJECT_ARCHITECTURE_FILE, PROJECT_CHANGELOG_FILE, PROJECT_DECISIONS_FILE,
    PROJECT_OVERVIEW_FILE,
};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ResolvedNote {
    pub relative_path: String,
    pub path: PathBuf,
}

/// Resolve a shorthand or project-relative target to a markdown file inside `project_dir`.
///
/// Supported shorthand formats:
/// - `overview` -> `00-overview.md`
/// - `architecture` | `arch` -> `01-architecture.md`
/// - `changelog` -> `02-changelog.md`
/// - `decisions` -> `03-decisions.md`
/// - `feature:<slug>` -> `features/<slug>/overview.md`
/// - `feature:<slug>/<doc>` -> `features/<slug>/<doc>.md`
/// - `fix:<name-or-slug>` -> `fixes/<name>.md`
/// - Any clean project-relative path (e.g. `00-overview.md`, `features/auth/implementation.md`)
pub fn resolve_note_target(project_dir: &Path, target: &str) -> Result<ResolvedNote> {
    let raw = target.trim();
    if raw.is_empty() {
        return Err(WriterError::InvalidTarget {
            target: target.to_string(),
            reason: "target cannot be empty".to_string(),
        });
    }

    if raw.starts_with('/') || raw.starts_with('\\') || raw.contains("..") {
        return Err(WriterError::InvalidTarget {
            target: target.to_string(),
            reason: "target must be a shorthand or clean project-relative path without '..'"
                .to_string(),
        });
    }

    let relative = match raw.to_ascii_lowercase().as_str() {
        "overview" | "00-overview" | "00-overview.md" => PROJECT_OVERVIEW_FILE.to_string(),
        "architecture" | "arch" | "01-architecture" | "01-architecture.md" => {
            PROJECT_ARCHITECTURE_FILE.to_string()
        }
        "changelog" | "02-changelog" | "02-changelog.md" => PROJECT_CHANGELOG_FILE.to_string(),
        "decisions" | "03-decisions" | "03-decisions.md" => PROJECT_DECISIONS_FILE.to_string(),
        _ => {
            if let Some(rest) = raw.strip_prefix("feature:") {
                resolve_feature_shorthand(rest, target)?
            } else if let Some(rest) = raw.strip_prefix("fix:") {
                resolve_fix_shorthand(project_dir, rest, target)?
            } else {
                let normalized = raw.replace('\\', "/");
                if normalized.ends_with(".md") {
                    normalized
                } else {
                    format!("{normalized}.md")
                }
            }
        }
    };

    let mut path = project_dir.to_path_buf();
    for seg in relative.split('/').filter(|s| !s.is_empty()) {
        if seg == "." || seg == ".." {
            return Err(WriterError::InvalidTarget {
                target: target.to_string(),
                reason: "target contains invalid path segments".to_string(),
            });
        }
        path.push(seg);
    }

    if !path.is_file() {
        return Err(WriterError::NoteNotFound {
            target: target.to_string(),
            path,
        });
    }

    Ok(ResolvedNote {
        relative_path: relative,
        path,
    })
}

fn resolve_feature_shorthand(rest: &str, original: &str) -> Result<String> {
    let trimmed = rest.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Err(WriterError::InvalidTarget {
            target: original.to_string(),
            reason: "expected `feature:<slug>` or `feature:<slug>/<overview|implementation|updates>`"
                .to_string(),
        });
    }

    if let Some((slug, doc)) = trimmed.split_once('/') {
        let file = match doc.trim().trim_end_matches(".md") {
            "overview" => FEATURE_OVERVIEW_FILE,
            "implementation" | "impl" => FEATURE_IMPLEMENTATION_FILE,
            "updates" => FEATURE_UPDATES_FILE,
            other => {
                return Err(WriterError::InvalidTarget {
                    target: original.to_string(),
                    reason: format!(
                        "unknown feature doc '{other}'; expected overview, implementation, or updates"
                    ),
                });
            }
        };
        Ok(format!("features/{slug}/{file}"))
    } else {
        Ok(format!("features/{trimmed}/{FEATURE_OVERVIEW_FILE}"))
    }
}

fn resolve_fix_shorthand(project_dir: &Path, rest: &str, original: &str) -> Result<String> {
    let trimmed = rest.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Err(WriterError::InvalidTarget {
            target: original.to_string(),
            reason: "expected `fix:<YYYY-MM-DD-slug>` or `fix:<slug>`".to_string(),
        });
    }

    let exact_name = if trimmed.ends_with(".md") {
        trimmed.to_string()
    } else {
        format!("{trimmed}.md")
    };
    let exact_rel = format!("fixes/{exact_name}");
    if project_dir.join(&exact_rel).is_file() {
        return Ok(exact_rel);
    }

    // Convenience: allow matching by fix slug suffix `-<slug>.md` when unambiguous
    let fixes_dir = project_dir.join("fixes");
    if fixes_dir.is_dir() {
        let suffix = format!("-{exact_name}");
        let mut matches = Vec::new();
        if let Ok(entries) = fs::read_dir(&fixes_dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str()
                    && name.ends_with(&suffix)
                {
                    matches.push(format!("fixes/{name}"));
                }
            }
        }
        matches.sort();
        if matches.len() == 1 {
            return Ok(matches.remove(0));
        }
    }

    Ok(exact_rel)
}
