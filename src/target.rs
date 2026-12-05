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

/// Split an optional leading numeric prefix like `"01-auth-flow"` into `(Some(1), "auth-flow")`.
/// Returns `(None, name)` when there is no `<digits>-<non-empty>` prefix.
pub fn split_numeric_prefix(name: &str) -> (Option<u32>, &str) {
    if let Some((digits, rest)) = name.split_once('-')
        && !digits.is_empty()
        && !rest.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && let Ok(num) = digits.parse::<u32>()
    {
        return (Some(num), rest);
    }
    (None, name)
}

/// Determine the next sequential feature number inside `project_dir/features/`.
pub fn next_feature_number(project_dir: &Path) -> u32 {
    let features_dir = project_dir.join("features");
    let mut max_num: u32 = 0;
    if let Ok(entries) = fs::read_dir(&features_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir()
                && let Some(name) = entry.file_name().to_str()
                && let (Some(num), _) = split_numeric_prefix(name)
            {
                max_num = max_num.max(num);
            }
        }
    }
    max_num + 1
}

/// Resolve a feature folder name from an exact name (`01-auth-flow` or legacy `auth-flow`)
/// or an unnumbered shorthand slug (`auth-flow` -> `01-auth-flow`).
pub fn resolve_feature_folder(project_dir: &Path, slug: &str) -> Option<String> {
    let trimmed = slug.trim().trim_matches('/');
    if trimmed.is_empty() {
        return None;
    }

    let features_dir = project_dir.join("features");
    if features_dir.join(trimmed).is_dir() {
        return Some(trimmed.to_string());
    }

    // Only perform suffix lookup when the caller omitted a numeric prefix
    if split_numeric_prefix(trimmed).0.is_none()
        && let Ok(entries) = fs::read_dir(&features_dir)
    {
        let mut matches = Vec::new();
        for entry in entries.flatten() {
            if entry.path().is_dir()
                && let Some(name) = entry.file_name().to_str()
                && split_numeric_prefix(name).1 == trimmed
            {
                matches.push(name.to_string());
            }
        }
        matches.sort();
        if matches.len() == 1 {
            return Some(matches.remove(0));
        }
    }

    None
}

/// Find any existing feature directory matching either the exact folder name or the same base slug
/// (ignoring numeric prefixes), used to block duplicate feature creation.
pub fn find_feature_by_base_slug(project_dir: &Path, slug: &str) -> Option<PathBuf> {
    let trimmed = slug.trim().trim_matches('/');
    let (_, target_base) = split_numeric_prefix(trimmed);
    let features_dir = project_dir.join("features");

    let exact = features_dir.join(trimmed);
    if exact.exists() {
        return Some(exact);
    }

    if let Ok(entries) = fs::read_dir(&features_dir) {
        let mut matches: Vec<PathBuf> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if path.is_dir()
                    && let Some(name) = entry.file_name().to_str()
                    && split_numeric_prefix(name).1 == target_base
                {
                    Some(path)
                } else {
                    None
                }
            })
            .collect();
        matches.sort();
        if let Some(first) = matches.into_iter().next() {
            return Some(first);
        }
    }

    None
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
                resolve_feature_shorthand(project_dir, rest, target)?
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

fn resolve_feature_shorthand(project_dir: &Path, rest: &str, original: &str) -> Result<String> {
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
        let folder = resolve_feature_folder(project_dir, slug).unwrap_or_else(|| slug.to_string());
        Ok(format!("features/{folder}/{file}"))
    } else {
        let folder =
            resolve_feature_folder(project_dir, trimmed).unwrap_or_else(|| trimmed.to_string());
        Ok(format!("features/{folder}/{FEATURE_OVERVIEW_FILE}"))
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
