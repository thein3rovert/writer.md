use crate::error::{Result, WriterError};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

pub const PROJECT_OVERVIEW_FILE: &str = "00-overview.md";
pub const PROJECT_ARCHITECTURE_FILE: &str = "01-architecture.md";
pub const PROJECT_CHANGELOG_FILE: &str = "02-changelog.md";
pub const PROJECT_DECISIONS_FILE: &str = "03-decisions.md";

pub const FEATURE_OVERVIEW_FILE: &str = "overview.md";
pub const FEATURE_IMPLEMENTATION_FILE: &str = "implementation.md";
pub const FEATURE_UPDATES_FILE: &str = "updates.md";

pub const FEATURES_SECTION_HEADING: &str = "Features | Active & Planned";
pub const NO_FEATURES_PLACEHOLDER: &str =
    "No features have been scaffolded yet. Run `writer feature new <slug>` when starting the first feature.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DocType {
    ProjectOverview,
    Architecture,
    Changelog,
    Decisions,
    Fix,
    FeatureOverview,
    FeatureImplementation,
    FeatureUpdates,
}

impl DocType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProjectOverview => "project-overview",
            Self::Architecture => "architecture",
            Self::Changelog => "changelog",
            Self::Decisions => "decisions",
            Self::Fix => "fix",
            Self::FeatureOverview => "feature-overview",
            Self::FeatureImplementation => "feature-implementation",
            Self::FeatureUpdates => "feature-updates",
        }
    }

    pub fn required_sections(&self) -> &'static [&'static str] {
        match self {
            Self::ProjectOverview => &[
                "Overview | What This Project Does",
                "Stack | Core Technologies",
                FEATURES_SECTION_HEADING,
            ],
            Self::Architecture => &[
                "Overview | System Shape",
                "Components | Core Modules",
                "Flow | End-to-End Execution",
                "Boundaries | External Dependencies",
            ],
            Self::Changelog => &["Changelog | Release & Feature History"],
            Self::Decisions => &[
                "Questions | Open Questions",
                "Decisions | Recorded Choices",
            ],
            Self::Fix => &[
                "Problem | What Broke",
                "Cause | Root Cause",
                "Fix | What Changed",
                "Prevention | Guardrails Added",
            ],
            Self::FeatureOverview => &[
                "Overview | Purpose & Scope",
                "Concepts | Key Terms & Examples",
                "Usage | How It Works",
            ],
            Self::FeatureImplementation => &[
                "Walkthrough | End-to-End Flow",
                "Details | Key Files & Edge Cases",
                "Decisions | Choices & Open Questions",
            ],
            Self::FeatureUpdates => &["Updates | Feature History"],
        }
    }

    pub fn is_feature_doc(&self) -> bool {
        matches!(
            self,
            Self::FeatureOverview | Self::FeatureImplementation | Self::FeatureUpdates
        )
    }
}

impl FromStr for DocType {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "project-overview" => Ok(Self::ProjectOverview),
            "architecture" => Ok(Self::Architecture),
            "changelog" => Ok(Self::Changelog),
            "decisions" => Ok(Self::Decisions),
            "fix" => Ok(Self::Fix),
            "feature-overview" => Ok(Self::FeatureOverview),
            "feature-implementation" => Ok(Self::FeatureImplementation),
            "feature-updates" => Ok(Self::FeatureUpdates),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DocStatus {
    Draft,
    InProgress,
    Done,
    Archived,
}

impl DocStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::InProgress => "in-progress",
            Self::Done => "done",
            Self::Archived => "archived",
        }
    }
}

impl FromStr for DocStatus {
    type Err = WriterError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "draft" => Ok(Self::Draft),
            "in-progress" => Ok(Self::InProgress),
            "done" => Ok(Self::Done),
            "archived" => Ok(Self::Archived),
            other => Err(WriterError::InvalidStatus {
                value: other.to_string(),
            }),
        }
    }
}

pub fn humanize_slug(slug: &str) -> String {
    let mut words = Vec::new();
    for part in slug.split(['-', '_']).filter(|s| !s.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            let mut word = String::new();
            for c in first.to_uppercase() {
                word.push(c);
            }
            word.push_str(chars.as_str());
            words.push(word);
        }
    }
    if words.is_empty() {
        slug.to_string()
    } else {
        words.join(" ")
    }
}

fn yaml_escape(value: &str) -> String {
    if value.contains(':')
        || value.contains('#')
        || value.contains('"')
        || value.contains('\'')
        || value.starts_with(' ')
        || value.ends_with(' ')
    {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

fn render_frontmatter(
    title: &str,
    doc_type: DocType,
    project: &str,
    feature: Option<&str>,
    status: DocStatus,
    date: &str,
    tags: &[&str],
) -> String {
    let mut fm = String::new();
    fm.push_str("---\n");
    fm.push_str(&format!("title: {}\n", yaml_escape(title)));
    fm.push_str(&format!("type: {}\n", doc_type.as_str()));
    fm.push_str(&format!("project: {}\n", yaml_escape(project)));
    if let Some(feat) = feature {
        fm.push_str(&format!("feature: {}\n", yaml_escape(feat)));
    }
    fm.push_str(&format!("status: {}\n", status.as_str()));
    fm.push_str(&format!("created: {date}\n"));
    fm.push_str(&format!("updated: {date}\n"));
    fm.push_str("tags:\n");
    for tag in tags {
        fm.push_str(&format!("  - {}\n", yaml_escape(tag)));
    }
    fm.push_str("---\n\n");
    fm
}

pub fn render_project_overview(project: &str, display_title: &str, date: &str) -> String {
    let title = format!("{display_title} — Overview");
    let fm = render_frontmatter(
        &title,
        DocType::ProjectOverview,
        project,
        None,
        DocStatus::InProgress,
        date,
        &["project", "overview", project],
    );
    format!(
        "{fm}# {title}\n\n\
## Overview | What This Project Does\n\n\
> High-level summary of {display_title} and the problem it solves.\n\n\
{display_title} exists to solve a clear engineering need inside your workflow. Replace this placeholder with two to five clear sentences explaining the context, core purpose, and expected outcome.\n\n\
## Stack | Core Technologies\n\n\
> Core languages, frameworks, and tools powering {display_title}.\n\n\
Describe the primary runtime, libraries, and storage choices used in this project. Explain why each major technology was chosen rather than listing tools without context.\n\n\
## {FEATURES_SECTION_HEADING}\n\n\
> Index of scaffolded features and their current lifecycle status.\n\n\
{NO_FEATURES_PLACEHOLDER}\n"
    )
}

pub fn render_project_architecture(project: &str, display_title: &str, date: &str) -> String {
    let title = format!("{display_title} — Architecture");
    let fm = render_frontmatter(
        &title,
        DocType::Architecture,
        project,
        None,
        DocStatus::Draft,
        date,
        &["project", "architecture", project],
    );
    format!(
        "{fm}# {title}\n\n\
## Overview | System Shape\n\n\
> End-to-end architectural summary of {display_title}.\n\n\
Summarize the high-level architecture of {display_title} in plain language. Explain how major subsystems fit together and what constraints shaped this design.\n\n\
## Components | Core Modules\n\n\
> Responsibilities of each major component or crate.\n\n\
Document each core component, why it exists as a separate boundary, and how it interacts with neighboring modules. Keep descriptions focused on one module per paragraph.\n\n\
## Flow | End-to-End Execution\n\n\
> How requests, commands, or data move through the system.\n\n\
Walk through a typical end-to-end execution path from entry point to persistence or output. If you add a Mermaid diagram here, keep an explanatory paragraph directly before or after it.\n\n\
## Boundaries | External Dependencies\n\n\
> External services, filesystems, APIs, and contracts this system relies on.\n\n\
Capture external integrations, configuration files, and failure boundaries. Highlight operational risks using `[!warning]` or `[!important]` callouts where helpful.\n"
    )
}

pub fn render_project_changelog(project: &str, display_title: &str, date: &str) -> String {
    let title = format!("{display_title} — Changelog");
    let fm = render_frontmatter(
        &title,
        DocType::Changelog,
        project,
        None,
        DocStatus::InProgress,
        date,
        &["project", "changelog", project],
    );
    format!(
        "{fm}# {title}\n\n\
## Changelog | Release & Feature History\n\n\
> Chronological record of completed features, releases, and notable fixes.\n\n\
### {date} | Project Initialized\n\n\
Initialized the {display_title} documentation folder with standard project base files. Future completed features will append summary entries here automatically.\n"
    )
}

pub fn render_project_decisions(project: &str, display_title: &str, date: &str) -> String {
    let title = format!("{display_title} — Decisions & Questions");
    let fm = render_frontmatter(
        &title,
        DocType::Decisions,
        project,
        None,
        DocStatus::InProgress,
        date,
        &["project", "decisions", project],
    );
    format!(
        "{fm}# {title}\n\n\
## Questions | Open Questions\n\n\
> Active unresolved design or technical questions for {display_title}.\n\n\
Track unresolved project-wide questions here until answered. Promote resolved architectural questions into the Decisions section below so future contributors understand the trade-offs.\n\n\
## Decisions | Recorded Choices\n\n\
> Durable architectural and product decisions with context, rationale, and trade-offs.\n\n\
Record every dated `### YYYY-MM-DD | <Title>` decision using three separate paragraphs in order: `**Context:**`, `**Decision:**`, and `**Trade-offs:**`. Note rejected options in the decision and revisit triggers in the trade-offs so future contributors understand why the system works this way.\n"
    )
}

pub fn render_feature_overview(
    project: &str,
    feature_slug: &str,
    feature_title: &str,
    date: &str,
) -> String {
    let title = format!("{feature_title} — Overview");
    let fm = render_frontmatter(
        &title,
        DocType::FeatureOverview,
        project,
        Some(feature_slug),
        DocStatus::InProgress,
        date,
        &["feature", "overview", project, feature_slug],
    );
    format!(
        "{fm}# {title}\n\n\
## Overview | Purpose & Scope\n\n\
> What {feature_title} enables and why it exists.\n\n\
Explain the problem {feature_title} solves and the outcome it delivers for users or agents. Keep this opening focused on purpose and scope rather than low-level implementation details.\n\n\
## Concepts | Key Terms & Examples\n\n\
> Core concepts and concrete examples needed to understand {feature_title}.\n\n\
Define each domain concept in plain language and explain why it matters. Pair every definition with a concrete example so the concept is immediately clear.\n\n\
> [!example]- Starter Example\n\
> Replace this collapsible callout or add a fenced code block demonstrating the primary concept in action.\n\n\
## Usage | How It Works\n\n\
> Practical walkthrough of using {feature_title}.\n\n\
Describe the typical workflow for invoking or configuring {feature_title} from start to finish. Include a concrete command, payload, or snippet showing expected input and output.\n\n\
```text\n\
# Replace with a concrete usage example for {feature_slug}\n\
```\n"
    )
}

pub fn render_feature_implementation(
    project: &str,
    feature_slug: &str,
    feature_title: &str,
    date: &str,
) -> String {
    let title = format!("{feature_title} — Implementation");
    let fm = render_frontmatter(
        &title,
        DocType::FeatureImplementation,
        project,
        Some(feature_slug),
        DocStatus::InProgress,
        date,
        &["feature", "implementation", project, feature_slug],
    );
    format!(
        "{fm}# {title}\n\n\
## Walkthrough | End-to-End Flow\n\n\
> How {feature_title} executes from entry point to completion.\n\n\
Walk through the runtime path for {feature_title} step by step in clear prose. Explain how data enters, transforms, validates, and persists across modules.\n\n\
## Details | Key Files & Edge Cases\n\n\
> Primary source files, invariants, and edge cases to watch.\n\n\
Identify the key source files responsible for {feature_title} and document non-obvious edge cases. Call out subtle invariants or failure modes with `[!warning]` or `[!important]` callouts.\n\n\
## Decisions | Choices & Open Questions\n\n\
> Feature-level decisions (`**Context:**`, `**Decision:**`, `**Trade-offs:**`) and unresolved questions.\n\n\
Record dated `### YYYY-MM-DD | <Title>` decisions specific to {feature_title} with separate `**Context:**`, `**Decision:**`, and `**Trade-offs:**` paragraphs, alongside any open questions that must be resolved before finishing. Promote project-wide decisions to `03-decisions.md`.\n"
    )
}

pub fn render_feature_updates(
    project: &str,
    feature_slug: &str,
    feature_title: &str,
    date: &str,
) -> String {
    let title = format!("{feature_title} — Updates");
    let fm = render_frontmatter(
        &title,
        DocType::FeatureUpdates,
        project,
        Some(feature_slug),
        DocStatus::InProgress,
        date,
        &["feature", "updates", project, feature_slug],
    );
    format!(
        "{fm}# {title}\n\n\
## Updates | Feature History\n\n\
> Chronological log of extensions, adjustments, and minor fixes for {feature_title}.\n\n\
### {date} | Feature Started\n\n\
Scaffolded initial documentation for {feature_title} with status `in-progress`. Append dated updates here as the feature evolves.\n"
    )
}

pub fn render_fix_note(
    project: &str,
    fix_slug: &str,
    fix_title: &str,
    feature: Option<&str>,
    status: DocStatus,
    date: &str,
) -> String {
    let title = format!("Fix — {fix_title}");
    let mut tags = vec!["fix", project];
    if let Some(feat) = feature {
        tags.push(feat);
    }
    let fm = render_frontmatter(
        &title,
        DocType::Fix,
        project,
        feature,
        status,
        date,
        &tags,
    );
    format!(
        "{fm}# {title}\n\n\
## Problem | What Broke\n\n\
> User-visible symptom and impact for `{fix_slug}`.\n\n\
Describe what failed, how it manifested, and what conditions triggered the bug. Include the exact error message or unexpected behavior observed.\n\n\
## Cause | Root Cause\n\n\
> Underlying technical reason the bug occurred.\n\n\
Explain why the bug happened at the code or data level rather than restating the symptom. Clarify any incorrect assumption or missed edge case that led to the failure.\n\n\
## Fix | What Changed\n\n\
> Concrete change that resolved the issue.\n\n\
Summarize the code or configuration change that fixed the root cause and why this approach was chosen. Reference the relevant modules or files updated.\n\n\
## Prevention | Guardrails Added\n\n\
> Tests, lint rules, or safeguards preventing regression.\n\n\
Document the automated test, validation check, or structural guardrail added to ensure this issue cannot silently return. Note any follow-up work if further hardening is needed.\n"
    )
}
