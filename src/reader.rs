use crate::error::{Result, WriterError};
use crate::linter::LintConfig;
use crate::markdown::{
    Frontmatter, HeadingEntry, OpenQuestion, QuestionItem, QuestionPriority, SectionSlice,
    extract_open_questions, extract_outline, extract_questions, extract_section, parse_frontmatter,
};
use crate::scaffold::validate_slug;
use crate::schema::{
    DocType, FEATURE_IMPLEMENTATION_FILE, FEATURE_OVERVIEW_FILE, FEATURE_UPDATES_FILE,
    PROJECT_ARCHITECTURE_FILE, PROJECT_CHANGELOG_FILE, PROJECT_DECISIONS_FILE,
    PROJECT_OVERVIEW_FILE,
};
use crate::target::{resolve_feature_folder, resolve_note_target};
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

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionFilter {
    Open,
    Resolved,
    All,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestionListReport {
    pub project: String,
    pub filter: QuestionFilter,
    pub priority: Option<QuestionPriority>,
    pub feature: Option<String>,
    pub project_only: bool,
    pub open_count: usize,
    pub resolved_count: usize,
    pub high_count: usize,
    pub low_count: usize,
    pub questions: Vec<QuestionItem>,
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
    pub severity: String,
    pub threshold: String,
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

pub fn list_questions(
    project_dir: &Path,
    project_slug: &str,
    feature: Option<&str>,
    project_only: bool,
    filter: QuestionFilter,
    priority: Option<QuestionPriority>,
) -> Result<QuestionListReport> {
    let mut collected = Vec::new();
    let mut resolved_feature = None;

    if let Some(raw_feature) = feature {
        let validated = validate_slug("feature", raw_feature)?;
        let slug = resolve_feature_folder(project_dir, &validated).unwrap_or(validated);
        let rel = format!("features/{slug}/{FEATURE_IMPLEMENTATION_FILE}");
        let path = project_dir.join(&rel);
        if !path.is_file() {
            return Err(WriterError::NoteNotFound {
                target: format!("feature:{slug}/implementation"),
                path,
            });
        }
        let raw = fs::read_to_string(&path).map_err(|source| WriterError::IoRead {
            path,
            source,
        })?;
        collected.extend(extract_questions(&raw, &rel, Some(&slug)));
        resolved_feature = Some(slug);
    } else {
        let decisions_path = project_dir.join(PROJECT_DECISIONS_FILE);
        if decisions_path.is_file() {
            let decisions_raw =
                fs::read_to_string(&decisions_path).map_err(|source| WriterError::IoRead {
                    path: decisions_path,
                    source,
                })?;
            collected.extend(extract_questions(
                &decisions_raw,
                PROJECT_DECISIONS_FILE,
                None,
            ));
        }

        if !project_only {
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
                    let rel = format!("features/{slug}/{FEATURE_IMPLEMENTATION_FILE}");
                    let feat_impl = project_dir.join(&rel);
                    if feat_impl.is_file()
                        && let Ok(raw) = fs::read_to_string(&feat_impl)
                    {
                        collected.extend(extract_questions(&raw, &rel, Some(&slug)));
                    }
                }
            }
        }
    }

    let mut questions: Vec<QuestionItem> = collected
        .into_iter()
        .filter(|q| match filter {
            QuestionFilter::Open => !q.resolved,
            QuestionFilter::Resolved => q.resolved,
            QuestionFilter::All => true,
        })
        .filter(|q| priority.is_none_or(|p| q.priority == p))
        .collect();

    // Keep source grouping intact while floating high-priority questions to the top of each group
    questions.sort_by(|a, b| {
        a.source
            .cmp(&b.source)
            .then_with(|| a.priority.cmp(&b.priority))
            .then_with(|| a.line.cmp(&b.line))
    });

    let open_count = questions.iter().filter(|q| !q.resolved).count();
    let resolved_count = questions.len() - open_count;
    let high_count = questions
        .iter()
        .filter(|q| q.priority == QuestionPriority::High)
        .count();
    let low_count = questions.len() - high_count;

    Ok(QuestionListReport {
        project: project_slug.to_string(),
        filter,
        priority,
        feature: resolved_feature,
        project_only,
        open_count,
        resolved_count,
        high_count,
        low_count,
        questions,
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

pub fn active_rules(cfg: &LintConfig) -> RulesDocument {
    let callouts = cfg
        .approved_callouts
        .iter()
        .map(|c| format!("[!{c}]"))
        .collect::<Vec<_>>()
        .join(", ");

    let lint_rules = vec![
        LintRuleSpec {
            id: "frontmatter-schema",
            severity: cfg.frontmatter_schema.as_str().to_string(),
            threshold: "All shared + doc-type YAML fields".to_string(),
            description: "Requires title, type, project, status, created, updated, tags (plus feature on feature docs).",
        },
        LintRuleSpec {
            id: "required-sections",
            severity: cfg.required_sections.as_str().to_string(),
            threshold: "Ordered H2 sections per doc type".to_string(),
            description: "Requires every expected H2 heading for the note's doc type in the defined order.",
        },
        LintRuleSpec {
            id: "heading-format",
            severity: cfg.heading_format.as_str().to_string(),
            threshold: "Category | Clear Title".to_string(),
            description: "Every H2 and H3 heading must follow `Category | Clear Title` with non-empty text on both sides of `|`.",
        },
        LintRuleSpec {
            id: "callout-types",
            severity: cfg.callout_types.as_str().to_string(),
            threshold: callouts,
            description: "Restricts callouts to approved types and flags plain bold hacks like `**Warning:**` or `**Note:**`.",
        },
        LintRuleSpec {
            id: "collapsible-examples",
            severity: cfg.collapsible_examples.as_str().to_string(),
            threshold: format!(
                "Example callouts use collapsible syntax (mode: {})",
                cfg.example_collapse_mode.as_str()
            ),
            description: "Requires `[!example]` callouts to be collapsible (`> [!example]- <Title>` collapsed by default) so notes stay scannable.",
        },
        LintRuleSpec {
            id: "prose-first",
            severity: cfg.prose_first.as_str().to_string(),
            threshold: "Prose before bullets in narrative sections".to_string(),
            description: "Narrative H2 sections must open with prose (an optional 1-sentence `>` lead-in quote is allowed), not a bullet list.",
        },
        LintRuleSpec {
            id: "require-examples",
            severity: cfg.require_examples.as_str().to_string(),
            threshold: format!(
                ">= 1 fenced code block, collapsible [!example]- callout, or <details> block (style: {})",
                cfg.example_style.as_str()
            ),
            description: "Concept/definition and usage sections must pair explanations with at least one concrete example.",
        },
        LintRuleSpec {
            id: "diagram-context",
            severity: cfg.diagram_context.as_str().to_string(),
            threshold: "Explanatory paragraph adjacent to diagrams".to_string(),
            description: "Every diagram code block (e.g. mermaid) must have an explanatory paragraph immediately before or after it.",
        },
        LintRuleSpec {
            id: "bullet-hygiene",
            severity: cfg.bullet_hygiene.as_str().to_string(),
            threshold: format!(
                "Max {} bullets/list (exempt: checklists/questions), max {} nesting levels, max {} words/bullet",
                cfg.max_bullets_per_list, cfg.max_bullet_nesting, cfg.max_words_per_bullet
            ),
            description: "Keeps narrative bullet lists scannable while allowing longer task/open-question checklists.",
        },
        LintRuleSpec {
            id: "raw-angle-placeholders",
            severity: cfg.raw_angle_placeholders.as_str().to_string(),
            threshold: "Wrap `<placeholder>` tokens in backticks outside code".to_string(),
            description: "Flags bare angle-bracket placeholders like `ztp-<serial>` outside code that Markdown parsers treat as unclosed HTML tags.",
        },
        LintRuleSpec {
            id: "decision-structure",
            severity: cfg.decision_structure.as_str().to_string(),
            threshold: "Require `**Context:**`, `**Decision:**`, and `**Trade-offs:**` in order on dated decision entries".to_string(),
            description: "Enforces three separate labelled paragraphs (`**Context:**`, `**Decision:**`, `**Trade-offs:**`) under every dated `### YYYY-MM-DD | ...` entry inside `Decisions` sections.",
        },
        LintRuleSpec {
            id: "question-structure",
            severity: cfg.question_structure.as_str().to_string(),
            threshold: "Require collapsible `> [!question]-` callout (or `<details>`) and `**Why:**` reason on every question".to_string(),
            description: "Ensures every recorded question uses a collapsible `> [!question]-` callout (or `<details><summary>`) and explains why it matters via `**Why:**`.",
        },
        LintRuleSpec {
            id: "questions-index-sync",
            severity: cfg.questions_index_sync.as_str().to_string(),
            threshold: "Every feature question must be synced into `03-decisions.md`".to_string(),
            description: "Flags feature questions in `features/*/implementation.md` that are missing or out of sync with the Feature Questions index in `03-decisions.md`.",
        },
        LintRuleSpec {
            id: "paragraph-length",
            severity: cfg.paragraph_length.as_str().to_string(),
            threshold: format!(
                "{}-{} sentences per paragraph",
                cfg.min_paragraph_sentences, cfg.max_paragraph_sentences
            ),
            description: "Flags 1-sentence fragments and walls of text outside sentence bounds.",
        },
        LintRuleSpec {
            id: "section-length",
            severity: cfg.section_length.as_str().to_string(),
            threshold: format!("Max {} words per H2 section (or per H3 entry)", cfg.max_section_words),
            description: "Prevents AI info-dumps inside a single section or individual log/decision entry.",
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

pub const WRITER_GUIDELINES_START: &str = "<!-- WRITER.MD GUIDELINES START -->";
pub const WRITER_GUIDELINES_END: &str = "<!-- WRITER.MD GUIDELINES END -->";

pub fn agent_instructions() -> &'static str {
    concat!(
        "<!-- WRITER.MD GUIDELINES START -->\n",
        "<!-- writer.md-instructions-version: ",
        env!("CARGO_PKG_VERSION"),
        " -->\n",
        "<CRITICAL_INSTRUCTION>\n\n",
        "## Project Documentation (`writer` CLI)\n\n",
        "This repository manages its Markdown knowledge base documentation through the `writer` CLI (`writer.md`), compatible with Obsidian, VS Code, Logseq, Foam, GitHub, MkDocs, and any Markdown tool.\n\n",
        "**Always use the `writer` CLI to read, search, and update project, feature, architecture, decision, and fix documentation.**\n",
        "- Do not edit knowledge base documentation files directly; use `writer` commands so structure, frontmatter, links, and writing standards stay enforced.\n",
        "- If this repository also uses `backlog.md`, use `backlog` strictly for tasks and planning — **do not use `backlog.md`'s document section (`backlog doc` / `backlog/docs/`) for project documentation.** Always check existing docs and record updates via `writer`.\n\n",
        "### Orient Before Writing\n",
        "- `writer status --plain` — check project status, active features, and unresolved open questions.\n",
        "- `writer question list --plain` — list open questions (filter with `--feature <slug>`, `--project-only`, `--priority high|low`, `--all`, or `--resolved`).\n",
        "- `writer list --plain` — list base docs, features, and fix notes.\n",
        "- `writer outline <target> --plain` — inspect headings and line ranges before reading or editing.\n",
        "- `writer view <target> --section <Category>` — read only the section you need.\n",
        "- `writer rules --plain` — inspect active AST lint rules, thresholds, and prose guidance.\n\n",
        "### Update Lifecycle\n",
        "- **Start a feature:** `writer feature new <slug> --title \"<Title>\"`\n",
        "- **Edit narrative docs safely:** prefer `writer section set <target> --section <Category>` or `writer section append` over full-file `writer write` so existing context is preserved.\n",
        "- **Log progress & decisions:** use `writer update add <feature>`, `writer decision add` (requires `--context`, `--decision`, and `--tradeoffs`), and `writer question add|resolve|sync` (`--priority high|low`, `--reason`, auto-synced into `03-decisions.md`, and `--promote-decision` + `--tradeoffs` when an answer becomes a durable choice).\n",
        "- **Document non-trivial fixes:** `writer fix new <slug> --feature <feature>`\n",
        "- **Finish a feature:** resolve all feature open questions, then run `writer feature finish <slug> --summary \"<what shipped>\"` (add `--arch-changed` if `01-architecture.md` needs review).\n\n",
        "### Writing Standards & Lint Recovery\n",
        "- Every `##` and `###` heading must follow `Category | Clear Title`.\n",
        "- Open narrative sections with prose (2–5 sentences following Context -> Explanation -> Outcome), not bullet lists.\n",
        "- Keep bullets scannable (<= 6 items, <= 2 nesting levels, <= 25 words each); pair concept/usage sections with a code block, collapsible `> [!example]- <Title>` callout, or `<details><summary>...</summary></details>` block; add prose next to diagrams; wrap `<placeholder>` tokens in backticks; use structured callouts (`[!tip]`, `[!note]`, `[!warning]`, `[!important]`, `[!example]-`) instead of `**Warning:**`.\n",
        "- Format every dated `### YYYY-MM-DD | <Title>` decision inside `Decisions` sections with three separate paragraphs in order: `**Context:**`, `**Decision:**`, and `**Trade-offs:**`.\n",
        "- Record every question via `writer question add \"<question>\" --reason \"<why>\"` (collapsible `> [!question]-` callout + `**Why:**` required; feature questions auto-sync into `03-decisions.md`, or run `writer question sync`).\n",
        "- If a command exits with `LINT_FAILED`, no file was modified—fix every reported line/rule using its `hint` and retry, or run `writer check` to verify the whole project.\n\n",
        "</CRITICAL_INSTRUCTION>\n",
        "<!-- WRITER.MD GUIDELINES END -->\n"
    )
}
