use crate::error::{Result, WriterError};
use crate::markdown::{
    Frontmatter, HeadingEntry, OpenQuestion, SectionSlice, extract_open_questions, extract_outline,
    extract_section, parse_frontmatter,
};
use crate::schema::{
    DocType, FEATURE_IMPLEMENTATION_FILE, FEATURE_OVERVIEW_FILE, FEATURE_UPDATES_FILE,
    PROJECT_ARCHITECTURE_FILE, PROJECT_CHANGELOG_FILE, PROJECT_DECISIONS_FILE,
    PROJECT_OVERVIEW_FILE,
};
use crate::target::resolve_note_target;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct FeatureSummary {
    pub slug: String,
    pub title: Option<String>,
    pub status: String,
    pub updated: Option<String>,
    pub open_questions: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixSummary {
    pub file: String,
    pub title: Option<String>,
    pub status: String,
    pub feature: Option<String>,
    pub created: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectStatus {
    pub project: String,
    pub project_dir: PathBuf,
    pub status: String,
    pub updated: Option<String>,
    pub base_files: Vec<String>,
    pub features: Vec<FeatureSummary>,
    pub fixes: Vec<FixSummary>,
    pub open_questions: Vec<OpenQuestion>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectIndexItem {
    pub slug: String,
    pub title: Option<String>,
    pub status: String,
    pub feature_count: usize,
    pub fix_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteView {
    pub relative_path: String,
    pub path: PathBuf,
    pub section: Option<SectionSlice>,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteOutline {
    pub relative_path: String,
    pub path: PathBuf,
    pub frontmatter: Frontmatter,
    pub headings: Vec<HeadingEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LintRuleSpec {
    pub id: &'static str,
    pub severity: &'static str,
    pub threshold: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocSchemaSpec {
    pub doc_type: &'static str,
    pub required_sections: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct RulesDocument {
    pub lint_rules: Vec<LintRuleSpec>,
    pub prose_guidance: Vec<&'static str>,
    pub doc_schemas: Vec<DocSchemaSpec>,
}

pub fn read_project_status(project_dir: &Path, project_slug: &str) -> Result<ProjectStatus> {
    let overview_path = project_dir.join(PROJECT_OVERVIEW_FILE);
    if !overview_path.is_file() {
        return Err(WriterError::ProjectNotFound {
            project: project_slug.to_string(),
            path: project_dir.to_path_buf(),
        });
    }

    let overview_raw = fs::read_to_string(&overview_path).map_err(|source| WriterError::IoRead {
        path: overview_path.clone(),
        source,
    })?;
    let overview_fm = parse_frontmatter(&overview_raw);

    let mut base_files = Vec::new();
    for file in [
        PROJECT_OVERVIEW_FILE,
        PROJECT_ARCHITECTURE_FILE,
        PROJECT_CHANGELOG_FILE,
        PROJECT_DECISIONS_FILE,
    ] {
        if project_dir.join(file).is_file() {
            base_files.push(file.to_string());
        }
    }

    let mut open_questions = Vec::new();
    let decisions_path = project_dir.join(PROJECT_DECISIONS_FILE);
    if decisions_path.is_file()
        && let Ok(decisions_raw) = fs::read_to_string(&decisions_path)
    {
        open_questions.extend(extract_open_questions(
            &decisions_raw,
            PROJECT_DECISIONS_FILE,
        ));
    }

    let mut features = Vec::new();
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
            let feat_overview = feat_dir.join(FEATURE_OVERVIEW_FILE);
            let feat_fm = if feat_overview.is_file() {
                fs::read_to_string(&feat_overview)
                    .map(|s| parse_frontmatter(&s))
                    .unwrap_or_default()
            } else {
                Frontmatter::default()
            };

            let feat_impl = feat_dir.join(FEATURE_IMPLEMENTATION_FILE);
            let feat_questions = if feat_impl.is_file() {
                fs::read_to_string(&feat_impl)
                    .map(|s| {
                        extract_open_questions(
                            &s,
                            &format!("features/{slug}/{FEATURE_IMPLEMENTATION_FILE}"),
                        )
                    })
                    .unwrap_or_default()
            } else {
                Vec::new()
            };

            let q_count = feat_questions.len();
            open_questions.extend(feat_questions);

            features.push(FeatureSummary {
                slug,
                title: feat_fm.title,
                status: feat_fm.status.unwrap_or_else(|| "unknown".to_string()),
                updated: feat_fm.updated,
                open_questions: q_count,
            });
        }
    }

    let mut fixes = Vec::new();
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
            .filter(|name| name.ends_with(".md"))
            .collect();
        fix_files.sort();

        for file in fix_files {
            let path = fixes_dir.join(&file);
            let fm = fs::read_to_string(&path)
                .map(|s| parse_frontmatter(&s))
                .unwrap_or_default();
            fixes.push(FixSummary {
                file: format!("fixes/{file}"),
                title: fm.title,
                status: fm.status.unwrap_or_else(|| "unknown".to_string()),
                feature: fm.feature,
                created: fm.created,
            });
        }
    }

    Ok(ProjectStatus {
        project: project_slug.to_string(),
        project_dir: project_dir.to_path_buf(),
        status: overview_fm.status.unwrap_or_else(|| "unknown".to_string()),
        updated: overview_fm.updated,
        base_files,
        features,
        fixes,
        open_questions,
    })
}

pub fn list_projects(projects_root: &Path) -> Result<Vec<ProjectIndexItem>> {
    if !projects_root.is_dir() {
        return Ok(Vec::new());
    }

    let mut slugs: Vec<String> = fs::read_dir(projects_root)
        .map_err(|source| WriterError::IoRead {
            path: projects_root.to_path_buf(),
            source,
        })?
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    slugs.sort();

    let mut items = Vec::new();
    for slug in slugs {
        let dir = projects_root.join(&slug);
        let overview = dir.join(PROJECT_OVERVIEW_FILE);
        if !overview.is_file() {
            continue;
        }
        let fm = fs::read_to_string(&overview)
            .map(|s| parse_frontmatter(&s))
            .unwrap_or_default();
        let feature_count = fs::read_dir(dir.join("features"))
            .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).count())
            .unwrap_or(0);
        let fix_count = fs::read_dir(dir.join("fixes"))
            .map(|rd| {
                rd.flatten()
                    .filter(|e| {
                        e.path().is_file()
                            && e.file_name()
                                .to_str()
                                .is_some_and(|n| n.ends_with(".md"))
                    })
                    .count()
            })
            .unwrap_or(0);

        items.push(ProjectIndexItem {
            slug,
            title: fm.title,
            status: fm.status.unwrap_or_else(|| "unknown".to_string()),
            feature_count,
            fix_count,
        });
    }

    Ok(items)
}

pub fn list_feature_files(project_dir: &Path, slug: &str) -> Vec<String> {
    let mut files = Vec::new();
    for name in [
        FEATURE_OVERVIEW_FILE,
        FEATURE_IMPLEMENTATION_FILE,
        FEATURE_UPDATES_FILE,
    ] {
        let rel = format!("features/{slug}/{name}");
        if project_dir.join(&rel).is_file() {
            files.push(rel);
        }
    }
    files
}

pub fn view_note(project_dir: &Path, target: &str, section: Option<&str>) -> Result<NoteView> {
    let resolved = resolve_note_target(project_dir, target)?;
    let raw = fs::read_to_string(&resolved.path).map_err(|source| WriterError::IoRead {
        path: resolved.path.clone(),
        source,
    })?;

    if let Some(section_query) = section {
        let slice = extract_section(&raw, section_query, &resolved.path)?;
        let content = slice.content.clone();
        Ok(NoteView {
            relative_path: resolved.relative_path,
            path: resolved.path,
            section: Some(slice),
            content,
        })
    } else {
        Ok(NoteView {
            relative_path: resolved.relative_path,
            path: resolved.path,
            section: None,
            content: raw,
        })
    }
}

pub fn outline_note(project_dir: &Path, target: &str) -> Result<NoteOutline> {
    let resolved = resolve_note_target(project_dir, target)?;
    let raw = fs::read_to_string(&resolved.path).map_err(|source| WriterError::IoRead {
        path: resolved.path.clone(),
        source,
    })?;

    let frontmatter = parse_frontmatter(&raw);
    let headings = extract_outline(&raw);

    Ok(NoteOutline {
        relative_path: resolved.relative_path,
        path: resolved.path,
        frontmatter,
        headings,
    })
}

pub fn active_rules() -> RulesDocument {
    let lint_rules = vec![
        LintRuleSpec {
            id: "frontmatter-schema",
            severity: "error",
            threshold: "All shared + doc-type YAML fields",
            description: "Requires title, type, project, status, created, updated, tags (plus feature on feature docs).",
        },
        LintRuleSpec {
            id: "required-sections",
            severity: "error",
            threshold: "Ordered H2 sections per doc type",
            description: "Requires every expected H2 heading for the note's doc type in the defined order.",
        },
        LintRuleSpec {
            id: "heading-format",
            severity: "error",
            threshold: "Category | Clear Title",
            description: "Every H2 and H3 heading must follow `Category | Clear Title` with non-empty text on both sides of `|`.",
        },
        LintRuleSpec {
            id: "callout-types",
            severity: "error",
            threshold: "[!tip], [!note], [!warning], [!important], [!example]",
            description: "Restricts Obsidian callouts to approved types and flags plain bold hacks like `**Warning:**` or `**Note:**`.",
        },
        LintRuleSpec {
            id: "prose-first",
            severity: "error",
            threshold: "Prose before bullets in narrative sections",
            description: "Narrative H2 sections must open with prose (an optional 1-sentence `>` lead-in quote is allowed), not a bullet list.",
        },
        LintRuleSpec {
            id: "require-examples",
            severity: "error",
            threshold: ">= 1 fenced code block or [!example] callout",
            description: "Concept/definition and usage sections must pair explanations with at least one concrete example.",
        },
        LintRuleSpec {
            id: "diagram-context",
            severity: "error",
            threshold: "Explanatory paragraph adjacent to diagrams",
            description: "Every diagram code block (e.g. mermaid) must have an explanatory paragraph immediately before or after it.",
        },
        LintRuleSpec {
            id: "bullet-hygiene",
            severity: "error",
            threshold: "Max 6 bullets/list, max 2 nesting levels, max 25 words/bullet",
            description: "Keeps bullet lists scannable and blocks mini-essay bullets or nested bullet floods.",
        },
        LintRuleSpec {
            id: "paragraph-length",
            severity: "warn",
            threshold: "2-5 sentences per paragraph",
            description: "Flags 1-sentence fragments and 6+ sentence walls of text.",
        },
        LintRuleSpec {
            id: "section-length",
            severity: "warn",
            threshold: "Max 400 words per H2 section",
            description: "Prevents AI info-dumps inside a single section.",
        },
    ];

    let prose_guidance = vec![
        "Explain one concept per paragraph and open with the subject being explained.",
        "Follow Context -> Explanation -> Outcome inside narrative paragraphs.",
        "Explain why something exists, not just what it does.",
        "Use simple, direct language and avoid repeating information that already exists elsewhere.",
        "Use bullet points to make lists scannable, never as a replacement for prose explanations.",
        "Use `[!important]` for concepts, invariants, or definitions you must not forget.",
    ];

    let doc_types = [
        DocType::ProjectOverview,
        DocType::Architecture,
        DocType::Changelog,
        DocType::Decisions,
        DocType::Fix,
        DocType::FeatureOverview,
        DocType::FeatureImplementation,
        DocType::FeatureUpdates,
    ];
    let doc_schemas = doc_types
        .into_iter()
        .map(|dt| DocSchemaSpec {
            doc_type: dt.as_str(),
            required_sections: dt.required_sections(),
        })
        .collect();

    RulesDocument {
        lint_rules,
        prose_guidance,
        doc_schemas,
    }
}
