use crate::config::{
    DEFAULT_PROJECTS_DIR, GlobalConfig, ProjectSource, load_global_config, resolve_context,
    resolve_effective_lint_config, resolve_global_config_path, save_global_config,
};
use crate::editor::{
    SectionEditMode, SectionEditRequest, check_notes, edit_section_validated, write_validated_note,
};
use crate::error::{Result, WriterError};
use crate::lifecycle::{
    AddQuestionInput, DecisionInput, ResolveQuestionInput, add_decision, add_feature_update,
    add_question, finish_feature, resolve_question, sync_questions_index,
};
use crate::linter::LintReport;
use crate::markdown::QuestionPriority;
use crate::reader::{
    QuestionFilter, active_rules, agent_instructions, list_feature_files, list_projects,
    list_questions, outline_note, read_project_status, view_note,
};
use crate::scaffold::{
    AGENTS_FILE, InitProjectOptions, apply_agents_guidelines, create_feature, create_fix,
    init_project, resolve_date,
};
use crate::schema::DocStatus;
use clap::{Parser, Subcommand};
use serde::Serialize;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Debug, Parser)]
#[command(
    name = "writer",
    version,
    about = "writer.md — Agent-first CLI for standardized Markdown project and feature docs (Obsidian, VS Code, Logseq, GitHub, MkDocs, or any Markdown tool)",
    long_about = None
)]
pub struct Cli {
    /// Target project slug (overrides .writer.toml auto-detection)
    #[arg(short, long, global = true)]
    pub project: Option<String>,

    /// Vault-relative projects directory (e.g. "work/projects/Network Automation"; overrides .writer.toml and global projects_dir)
    #[arg(short = 'd', long = "dir", global = true)]
    pub dir: Option<String>,

    /// Path to global config.toml (overrides WRITER_MD_CONFIG and OS default)
    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    /// Emit machine-readable JSON output
    #[arg(long, global = true)]
    pub json: bool,

    /// Emit compact plain-text output (agent-friendly)
    #[arg(long, global = true)]
    pub plain: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// View or update global knowledge base configuration and inspect project resolution
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Initialize a new project in your Markdown knowledge base (and optionally .writer.toml)
    Init {
        /// Project slug (falls back to --project if omitted)
        slug: Option<String>,

        /// Optional human-readable display title (defaults to humanized slug)
        #[arg(long)]
        title: Option<String>,

        /// Write a .writer.toml pointer file in the current repository (also creates/updates AGENTS.md unless --no-agents is passed)
        #[arg(long)]
        link: bool,

        /// Skip creating or updating AGENTS.md when using --link
        #[arg(long)]
        no_agents: bool,

        /// Adopt an existing project directory that does not yet contain standard base files
        #[arg(long)]
        adopt: bool,

        /// Override creation date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Show project status, feature statuses, and unresolved open questions
    Status,
    /// List projects, features, fixes, or notes
    List {
        /// List all projects in the Obsidian vault projects root
        #[arg(long)]
        projects: bool,

        /// List only features in the active project
        #[arg(long)]
        features: bool,

        /// List only fix notes in the active project
        #[arg(long)]
        fixes: bool,
    },
    /// View a note or a single targeted heading section
    View {
        /// Note target (e.g. overview, architecture, feature:<slug>, feature:<slug>/implementation, fix:<slug>, or relative path)
        target: String,

        /// Print only a single heading section (full heading text or Category prefix)
        #[arg(long)]
        section: Option<String>,
    },
    /// Show heading hierarchy and line ranges for a note without printing body content
    Outline {
        /// Note target (shorthand or project-relative path)
        target: String,
    },
    /// Print active writing rules, lint thresholds, prose guidance, and doc schemas for agents
    Rules,
    /// Manage feature folders and status lifecycle transitions
    Feature {
        #[command(subcommand)]
        action: FeatureAction,
    },
    /// Create or list dated bug/issue fix notes
    Fix {
        #[command(subcommand)]
        action: FixAction,
    },
    /// Write a full note after passing Markdown AST lint checks
    Write {
        /// Note target (shorthand or project-relative path)
        target: String,

        /// Read markdown content from a file (defaults to stdin when omitted)
        #[arg(long)]
        file: Option<PathBuf>,

        /// Pass markdown content directly on the command line
        #[arg(long, allow_hyphen_values = true)]
        content: Option<String>,

        /// Treat lint warnings as blocking errors
        #[arg(long)]
        strict: bool,

        /// Override updated date in frontmatter (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Set or append a targeted heading section after passing lint checks
    Section {
        #[command(subcommand)]
        action: SectionAction,
    },
    /// Run the Markdown AST linter against a note, feature, or entire project
    Check {
        /// Optional target (note shorthand, `feature:<slug>`, or omitted for the whole project)
        target: Option<String>,

        /// Treat lint warnings as errors
        #[arg(long)]
        strict: bool,
    },
    /// Append a structured dated entry to feature updates.md
    Update {
        #[command(subcommand)]
        action: UpdateAction,
    },
    /// Record a structured decision in 03-decisions.md or feature implementation.md
    Decision {
        #[command(subcommand)]
        action: DecisionAction,
    },
    /// Add or resolve open questions (with optional promotion to a decision)
    Question {
        #[command(subcommand)]
        action: QuestionAction,
    },
    /// Print or apply the fenced agent workflow guide for AGENTS.md or skills
    Instructions {
        /// Create or idempotently update the fenced WRITER.MD GUIDELINES block in AGENTS.md
        #[arg(long)]
        apply: bool,

        /// Target markdown file when --apply is used
        #[arg(long, default_value = AGENTS_FILE)]
        file: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Print the global config file path
    Path,
    /// Set global Markdown knowledge base / vault path and projects directory
    Set {
        /// Absolute or tilde path to your Markdown knowledge base root (alias: --kb, --root)
        #[arg(long, alias = "kb", alias = "root")]
        vault: String,

        /// Knowledge-base-relative directory where project folders live
        #[arg(long, default_value = DEFAULT_PROJECTS_DIR)]
        projects_dir: String,
    },
    /// Resolve and display active vault and project targeting
    Show,
}

#[derive(Debug, Subcommand)]
pub enum FeatureAction {
    /// Scaffold a new feature folder under features/<slug>/ and link it in 00-overview.md
    New {
        /// Feature slug (e.g. auth-flow)
        slug: String,

        /// Optional human-readable feature title
        #[arg(long)]
        title: Option<String>,

        /// Override creation date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Mark a feature complete and append a summary to 02-changelog.md
    Finish {
        /// Feature slug to mark done
        slug: String,

        /// Changelog summary describing what shipped
        #[arg(long)]
        summary: String,

        /// Flag that 01-architecture.md should be reviewed due to system shape changes
        #[arg(long)]
        arch_changed: bool,

        /// Override completion date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum UpdateAction {
    /// Append a dated update entry to features/<feature>/updates.md
    Add {
        /// Feature slug
        feature: String,

        /// Short title for the update heading
        #[arg(long)]
        title: String,

        /// Summary prose explaining what changed and why
        #[arg(long)]
        summary: String,

        /// Override date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum DecisionAction {
    /// Record a structured decision in 03-decisions.md (or feature implementation.md with --feature)
    Add {
        /// Short title for the decision
        #[arg(long)]
        title: String,

        /// Context / problem behind the decision
        #[arg(long)]
        context: String,

        /// Chosen decision and rationale
        #[arg(long)]
        decision: String,

        /// Trade-offs, risks, or revisit triggers
        #[arg(long)]
        tradeoffs: String,

        /// Target a specific feature's implementation.md instead of project 03-decisions.md
        #[arg(long)]
        feature: Option<String>,

        /// Override date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum QuestionAction {
    /// List open (or resolved/all) questions across the project or for a single feature
    List {
        /// Filter to a single feature's implementation.md (supports unnumbered shorthands)
        #[arg(long, conflicts_with = "project_only")]
        feature: Option<String>,

        /// Show only project-wide questions from 03-decisions.md
        #[arg(long, conflicts_with = "feature")]
        project_only: bool,

        /// Include both open and resolved questions
        #[arg(long, conflicts_with = "resolved")]
        all: bool,

        /// Show only resolved questions (`[x]`)
        #[arg(long, conflicts_with = "all")]
        resolved: bool,

        /// Filter by priority level (`high` or `low`)
        #[arg(long, value_enum)]
        priority: Option<QuestionPriority>,

        /// Compact plain-text output for AI agents and scripts
        #[arg(long)]
        plain: bool,
    },
    /// Add a collapsible open question to 03-decisions.md (or feature implementation.md with --feature)
    Add {
        /// Question text
        text: String,

        /// Urgency level (`high` or `low`; defaults to `low`)
        #[arg(long, value_enum, default_value_t = QuestionPriority::Low)]
        priority: QuestionPriority,

        /// Reason or context explaining why this question matters
        #[arg(long)]
        reason: String,

        /// Target a specific feature's implementation.md instead of project 03-decisions.md
        #[arg(long)]
        feature: Option<String>,

        /// Override date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Mark an open question resolved and optionally promote it to a decision record
    Resolve {
        /// Substring or exact text identifying the open question
        query: String,

        /// Resolution answer
        #[arg(long)]
        answer: String,

        /// Target a specific feature's implementation.md instead of project 03-decisions.md
        #[arg(long)]
        feature: Option<String>,

        /// Optional decision title to also record under Decisions (requires --tradeoffs)
        #[arg(long, requires = "tradeoffs")]
        promote_decision: Option<String>,

        /// Trade-offs, risks, or revisit triggers (required with --promote-decision)
        #[arg(long)]
        tradeoffs: Option<String>,

        /// Override date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Sync all feature questions into the fenced rollup index inside 03-decisions.md
    Sync {
        /// Override date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Compact plain-text output for AI agents and scripts
        #[arg(long)]
        plain: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum FixAction {
    /// Create a dated bug/issue fix note under fixes/YYYY-MM-DD-<slug>.md
    New {
        /// Fix slug (e.g. token-refresh-race)
        slug: String,

        /// Optional human-readable fix title
        #[arg(long)]
        title: Option<String>,

        /// Optional related feature slug
        #[arg(long)]
        feature: Option<String>,

        /// Initial fix status (draft, in-progress, done, archived)
        #[arg(long, default_value = "done")]
        status: String,

        /// Override date prefix (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum SectionAction {
    /// Replace the body of a single heading section while preserving the rest of the note
    Set {
        /// Note target (shorthand or project-relative path)
        target: String,

        /// Heading text or Category prefix to replace
        #[arg(long)]
        section: String,

        /// Read replacement section content from a file (defaults to stdin when omitted)
        #[arg(long)]
        file: Option<PathBuf>,

        /// Pass replacement section content inline
        #[arg(long, allow_hyphen_values = true)]
        content: Option<String>,

        /// Treat lint warnings as blocking errors
        #[arg(long)]
        strict: bool,

        /// Override updated date in frontmatter (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Append markdown to a single heading section while preserving existing content
    Append {
        /// Note target (shorthand or project-relative path)
        target: String,

        /// Heading text or Category prefix to append to
        #[arg(long)]
        section: String,

        /// Read appended content from a file (defaults to stdin when omitted)
        #[arg(long)]
        file: Option<PathBuf>,

        /// Pass appended content inline
        #[arg(long, allow_hyphen_values = true)]
        content: Option<String>,

        /// Treat lint warnings as blocking errors
        #[arg(long)]
        strict: bool,

        /// Override updated date in frontmatter (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Debug, Serialize)]
struct ConfigPathOutput {
    config_path: PathBuf,
    exists: bool,
}

#[derive(Debug, Serialize)]
struct ConfigSetOutput {
    config_path: PathBuf,
    vault_path: String,
    projects_dir: String,
}

#[derive(Debug, Serialize)]
struct ProjectListOutput {
    projects_root: PathBuf,
    projects: Vec<crate::reader::ProjectIndexItem>,
}

#[derive(Debug, Serialize)]
struct NoteListOutput {
    project: String,
    base_files: Vec<String>,
    features: Vec<FeatureListEntry>,
    fixes: Vec<crate::reader::FixSummary>,
}

#[derive(Debug, Serialize)]
struct FeatureListEntry {
    slug: String,
    status: String,
    files: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
struct RunOpts<'a> {
    config: Option<&'a Path>,
    project: Option<&'a str>,
    dir: Option<&'a str>,
    json: bool,
    plain: bool,
}

pub fn run(cli: Cli) -> Result<()> {
    let opts = RunOpts {
        config: cli.config.as_deref(),
        project: cli.project.as_deref(),
        dir: cli.dir.as_deref(),
        json: cli.json,
        plain: cli.plain,
    };

    match cli.command {
        Commands::Config { action } => run_config(action, opts),
        Commands::Init {
            slug,
            title,
            link,
            no_agents,
            adopt,
            date,
        } => run_init(slug, title, link, !no_agents, adopt, date, opts),
        Commands::Status => run_status(opts),
        Commands::List {
            projects,
            features,
            fixes,
        } => run_list(projects, features, fixes, opts),
        Commands::View { target, section } => run_view(&target, section.as_deref(), opts),
        Commands::Outline { target } => run_outline(&target, opts),
        Commands::Rules => run_rules(opts.config, opts.json, opts.plain),
        Commands::Instructions { apply, file } => run_instructions(apply, &file, opts.json),
        Commands::Feature { action } => run_feature(action, opts),
        Commands::Fix { action } => run_fix(action, opts),
        Commands::Write {
            target,
            file,
            content,
            strict,
            date,
        } => run_write(
            &target,
            file.as_deref(),
            content.as_deref(),
            strict,
            date.as_deref(),
            opts,
        ),
        Commands::Section { action } => run_section(action, opts),
        Commands::Check { target, strict } => run_check(target.as_deref(), strict, opts),
        Commands::Update { action } => run_update(action, opts),
        Commands::Decision { action } => run_decision(action, opts),
        Commands::Question { action } => run_question(action, opts),
    }
}

fn current_dir() -> Result<PathBuf> {
    std::env::current_dir().map_err(|source| WriterError::IoRead {
        path: PathBuf::from("."),
        source,
    })
}

fn read_input_text(
    command: &'static str,
    file: Option<&Path>,
    content: Option<&str>,
) -> Result<String> {
    let raw = if let Some(text) = content {
        text.to_string()
    } else if let Some(path) = file {
        fs::read_to_string(path).map_err(|source| WriterError::IoRead {
            path: path.to_path_buf(),
            source,
        })?
    } else {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|source| WriterError::IoRead {
                path: PathBuf::from("<stdin>"),
                source,
            })?;
        buf
    };

    if raw.trim().is_empty() {
        return Err(WriterError::EmptyInput { command });
    }
    Ok(raw)
}

fn print_report_warnings(report: &LintReport) {
    for diag in &report.diagnostics {
        eprintln!(
            "  {}:{} [{}] ({}) {}",
            diag.file,
            diag.line,
            diag.severity.as_str(),
            diag.rule,
            diag.message
        );
        eprintln!("    hint: {}", diag.hint);
    }
}

fn run_config(action: ConfigAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    match action {
        ConfigAction::Path => {
            let path = resolve_global_config_path(opts.config)?;
            if as_json {
                let payload = ConfigPathOutput {
                    exists: path.exists(),
                    config_path: path,
                };
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
            } else {
                println!("{}", path.display());
            }
            Ok(())
        }
        ConfigAction::Set {
            vault,
            projects_dir,
        } => {
            let path = resolve_global_config_path(opts.config)?;
            let existing_rules = if path.is_file() {
                load_global_config(&path).ok().and_then(|c| c.rules)
            } else {
                None
            };
            let cfg = GlobalConfig {
                vault_path: vault.trim().to_string(),
                projects_dir: projects_dir.trim().to_string(),
                rules: existing_rules,
            };
            save_global_config(&path, &cfg)?;
            if as_json {
                let payload = ConfigSetOutput {
                    config_path: path,
                    vault_path: cfg.vault_path,
                    projects_dir: cfg.projects_dir,
                };
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
            } else {
                println!("Saved config to {}", path.display());
                println!("  vault_path:   {}", cfg.vault_path);
                println!("  projects_dir: {}", cfg.projects_dir);
            }
            Ok(())
        }
        ConfigAction::Show => {
            let cwd = current_dir()?;
            let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&ctx).unwrap());
            } else {
                println!("Config:        {}", ctx.config_path.display());
                println!("Vault:         {}", ctx.vault_path.display());
                println!("Projects dir:  {}", ctx.projects_dir);
                println!("Projects root: {}", ctx.projects_root.display());
                match &ctx.project {
                    Some(slug) => {
                        let source = match &ctx.project_source {
                            ProjectSource::CliFlag => "cli flag (--project)".to_string(),
                            ProjectSource::RepoConfig { path } => {
                                format!(".writer.toml ({})", path.display())
                            }
                            ProjectSource::None => "none".to_string(),
                        };
                        println!("Project:       {slug} [{source}]");
                        if let Some(dir) = &ctx.project_dir {
                            println!("Project dir:   {}", dir.display());
                        }
                    }
                    None => {
                        println!("Project:       (none resolved; pass --project or add .writer.toml)");
                    }
                }
            }
            Ok(())
        }
    }
}

fn run_init(
    slug_arg: Option<String>,
    title: Option<String>,
    link: bool,
    update_agents: bool,
    adopt: bool,
    date_override: Option<String>,
    opts: RunOpts<'_>,
) -> Result<()> {
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let slug = slug_arg
        .or_else(|| opts.project.map(ToOwned::to_owned))
        .ok_or(WriterError::ProjectNotResolved)?;
    let date = resolve_date(date_override.as_deref())?;
    let repo_projects_dir = opts.dir.map(|_| ctx.projects_dir.as_str());

    let result = init_project(&InitProjectOptions {
        projects_root: &ctx.projects_root,
        project_slug: &slug,
        title_override: title.as_deref(),
        repo_projects_dir,
        link_repo: link,
        update_agents,
        adopt,
        cwd: &cwd,
        date: &date,
    })?;

    if opts.json {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        let action = if result.adopted {
            "Adopted"
        } else {
            "Initialized"
        };
        println!(
            "{action} project '{}' at {}",
            result.project,
            result.project_dir.display()
        );
        println!("Created:");
        for file in &result.created_files {
            let short = file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            println!("  - {short}");
        }
        if result.repo_config_path.is_some() {
            println!("Linked: .writer.toml");
        }
        if let Some(agents) = &result.agents_update {
            let file_name = agents
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(AGENTS_FILE);
            println!("Agents: {file_name} ({})", agents.action.as_str());
        }
    }
    Ok(())
}

fn run_status(opts: RunOpts<'_>) -> Result<()> {
    let (as_json, plain) = (opts.json, opts.plain);
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (project_slug, project_dir) = ctx.require_project()?;
    let status = read_project_status(project_dir, project_slug)?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&status).unwrap());
        return Ok(());
    }

    if plain {
        println!("project: {}", status.project);
        println!("status: {}", status.status);
        if let Some(updated) = &status.updated {
            println!("updated: {updated}");
        }
        println!("features: {}", status.features.len());
        for f in &status.features {
            println!(
                "  feature {} [{}] open_questions={}",
                f.slug, f.status, f.open_questions
            );
        }
        println!("fixes: {}", status.fixes.len());
        println!("open_questions: {}", status.open_questions.len());
        for q in &status.open_questions {
            println!(
                "  question {} {}:L{} {}",
                q.priority.as_str(),
                q.source,
                q.line,
                q.text
            );
        }
        return Ok(());
    }

    println!("Project: {} ({})", status.project, status.status);
    if let Some(updated) = &status.updated {
        println!("Updated: {updated}");
    }
    println!("Path:    {}", status.project_dir.display());
    println!("\nFeatures ({}):", status.features.len());
    if status.features.is_empty() {
        println!("  (none)");
    } else {
        for f in &status.features {
            let q_note = if f.open_questions > 0 {
                format!(" ({} open question(s))", f.open_questions)
            } else {
                String::new()
            };
            println!("  - {} [{}]{}", f.slug, f.status, q_note);
        }
    }
    println!("\nFixes ({}):", status.fixes.len());
    if status.fixes.is_empty() {
        println!("  (none)");
    } else {
        for fx in &status.fixes {
            println!("  - {} [{}]", fx.file, fx.status);
        }
    }
    println!("\nOpen Questions ({}):", status.open_questions.len());
    if status.open_questions.is_empty() {
        println!("  (none)");
    } else {
        for q in &status.open_questions {
            println!(
                "  - [{}] [{}:L{}] {}",
                q.priority.as_str(),
                q.source,
                q.line,
                q.text
            );
        }
    }

    Ok(())
}

fn run_list(
    only_projects: bool,
    only_features: bool,
    only_fixes: bool,
    opts: RunOpts<'_>,
) -> Result<()> {
    let (as_json, plain) = (opts.json, opts.plain);
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;

    if only_projects || ctx.project.is_none() {
        let projects = list_projects(&ctx.projects_root)?;
        if as_json {
            let payload = ProjectListOutput {
                projects_root: ctx.projects_root,
                projects,
            };
            println!("{}", serde_json::to_string_pretty(&payload).unwrap());
            return Ok(());
        }
        if projects.is_empty() {
            println!("No projects found under {}", ctx.projects_root.display());
            return Ok(());
        }
        for p in projects {
            if plain {
                println!(
                    "{}\t{}\tfeatures={}\tfixes={}",
                    p.slug, p.status, p.feature_count, p.fix_count
                );
            } else {
                println!(
                    "- {} [{}] ({} feature(s), {} fix(es))",
                    p.slug, p.status, p.feature_count, p.fix_count
                );
            }
        }
        return Ok(());
    }

    let (project_slug, project_dir) = ctx.require_project()?;
    let status = read_project_status(project_dir, project_slug)?;

    let show_base = !only_features && !only_fixes;
    let show_features = !only_fixes || only_features;
    let show_fixes = !only_features || only_fixes;

    let feature_entries: Vec<FeatureListEntry> = if show_features {
        status
            .features
            .iter()
            .map(|f| FeatureListEntry {
                slug: f.slug.clone(),
                status: f.status.clone(),
                files: list_feature_files(project_dir, &f.slug),
            })
            .collect()
    } else {
        Vec::new()
    };

    let fix_entries = if show_fixes { status.fixes } else { Vec::new() };
    let base_entries = if show_base {
        status.base_files
    } else {
        Vec::new()
    };

    if as_json {
        let payload = NoteListOutput {
            project: status.project,
            base_files: base_entries,
            features: feature_entries,
            fixes: fix_entries,
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap());
        return Ok(());
    }

    if plain {
        for f in &base_entries {
            println!("base\t{f}");
        }
        for feat in &feature_entries {
            println!("feature\t{}\t{}", feat.slug, feat.status);
            for file in &feat.files {
                println!("note\t{file}");
            }
        }
        for fx in &fix_entries {
            println!("fix\t{}\t{}", fx.file, fx.status);
        }
        return Ok(());
    }

    println!("Project: {}", status.project);
    if show_base {
        println!("\nBase Notes:");
        for f in &base_entries {
            println!("  - {f}");
        }
    }
    if show_features {
        println!("\nFeatures:");
        if feature_entries.is_empty() {
            println!("  (none)");
        } else {
            for feat in &feature_entries {
                println!("  - {} [{}]", feat.slug, feat.status);
                for file in &feat.files {
                    println!("      {file}");
                }
            }
        }
    }
    if show_fixes {
        println!("\nFixes:");
        if fix_entries.is_empty() {
            println!("  (none)");
        } else {
            for fx in &fix_entries {
                println!("  - {} [{}]", fx.file, fx.status);
            }
        }
    }

    Ok(())
}

fn run_view(target: &str, section: Option<&str>, opts: RunOpts<'_>) -> Result<()> {
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (_, project_dir) = ctx.require_project()?;
    let note = view_note(project_dir, target, section)?;

    if opts.json {
        println!("{}", serde_json::to_string_pretty(&note).unwrap());
    } else {
        print!("{}", note.content);
    }
    Ok(())
}

fn run_outline(target: &str, opts: RunOpts<'_>) -> Result<()> {
    let (as_json, plain) = (opts.json, opts.plain);
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (_, project_dir) = ctx.require_project()?;
    let outline = outline_note(project_dir, target)?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&outline).unwrap());
        return Ok(());
    }

    if plain {
        println!("path: {}", outline.relative_path);
        if let Some(t) = &outline.frontmatter.doc_type {
            println!("type: {t}");
        }
        if let Some(s) = &outline.frontmatter.status {
            println!("status: {s}");
        }
        for h in &outline.headings {
            println!("H{}\tL{}-L{}\t{}", h.level, h.start_line, h.end_line, h.text);
        }
        return Ok(());
    }

    println!(
        "{} (type: {}, status: {})",
        outline.relative_path,
        outline.frontmatter.doc_type.as_deref().unwrap_or("unknown"),
        outline.frontmatter.status.as_deref().unwrap_or("unknown"),
    );
    for h in &outline.headings {
        let indent = "  ".repeat(h.level.saturating_sub(1) as usize);
        println!(
            "{indent}{} {} [L{}-L{}]",
            "#".repeat(h.level as usize),
            h.text,
            h.start_line,
            h.end_line
        );
    }
    Ok(())
}

fn run_rules(config_override: Option<&Path>, as_json: bool, plain: bool) -> Result<()> {
    let cwd = current_dir()?;
    let lint_cfg = resolve_effective_lint_config(config_override, &cwd)?;
    let rules = active_rules(&lint_cfg);
    if as_json {
        println!("{}", serde_json::to_string_pretty(&rules).unwrap());
        return Ok(());
    }

    if plain {
        println!("[LINT_RULES]");
        for r in &rules.lint_rules {
            println!("{}\t{}\t{}\t{}", r.id, r.severity, r.threshold, r.description);
        }
        println!("[PROSE_GUIDANCE]");
        for g in &rules.prose_guidance {
            println!("- {g}");
        }
        println!("[DOC_SCHEMAS]");
        for s in &rules.doc_schemas {
            println!("{}\t{}", s.doc_type, s.required_sections.join(" -> "));
        }
        return Ok(());
    }

    println!("writer.md Active Writing Contract");
    println!("\nHard AST Lint Rules:");
    for r in &rules.lint_rules {
        println!("  [{}] {} — {} ({})", r.severity, r.id, r.threshold, r.description);
    }
    println!("\nProse Guidance:");
    for g in &rules.prose_guidance {
        println!("  - {g}");
    }
    println!("\nRequired H2 Sections by Doc Type:");
    for s in &rules.doc_schemas {
        println!("  - {}: {}", s.doc_type, s.required_sections.join(" -> "));
    }
    Ok(())
}

#[derive(Debug, Serialize)]
struct InstructionsOutput {
    instructions: &'static str,
}

fn run_instructions(apply: bool, file: &Path, as_json: bool) -> Result<()> {
    if apply {
        let target = if file.is_absolute() {
            file.to_path_buf()
        } else {
            current_dir()?.join(file)
        };
        let result = apply_agents_guidelines(&target)?;
        if as_json {
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        } else {
            let display_name = file.display();
            println!(
                "Updated agent instructions in {display_name} ({})",
                result.action.as_str()
            );
        }
        return Ok(());
    }

    let text = agent_instructions();
    if as_json {
        let payload = InstructionsOutput { instructions: text };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    } else {
        print!("{text}");
    }
    Ok(())
}

fn run_feature(action: FeatureAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    match action {
        FeatureAction::New { slug, title, date } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
            let (project_slug, project_dir) = ctx.require_project()?;
            let resolved_date = resolve_date(date.as_deref())?;

            let result = create_feature(
                project_dir,
                project_slug,
                &slug,
                title.as_deref(),
                &resolved_date,
            )?;

            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!(
                    "Created feature '{}' in project '{}' ({})",
                    result.feature,
                    result.project,
                    result.status.as_str()
                );
                println!("Path: {}", result.feature_dir.display());
                println!("Created:");
                for file in &result.created_files {
                    let short = file
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or_default();
                    println!("  - {short}");
                }
                let overview_name = result
                    .overview_updated
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("00-overview.md");
                println!("Linked: {overview_name} -> {}", result.wikilink);
            }
            Ok(())
        }
        FeatureAction::Finish {
            slug,
            summary,
            arch_changed,
            date,
        } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
            let (project_slug, project_dir) = ctx.require_project()?;
            let resolved_date = resolve_date(date.as_deref())?;

            let result = finish_feature(
                project_dir,
                project_slug,
                &slug,
                &summary,
                arch_changed,
                &resolved_date,
                &ctx.lint_config,
            )?;

            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!(
                    "Finished feature '{}' in project '{}' -> status: {}",
                    result.feature,
                    result.project,
                    result.status.as_str()
                );
                println!("  changelog: {}", result.changelog_entry);
                for f in &result.updated_files {
                    println!("  updated:   {f}");
                }
                if let Some(note) = &result.architecture_note {
                    println!("  WARNING:   {note}");
                }
            }
            Ok(())
        }
    }
}

fn run_update(action: UpdateAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    match action {
        UpdateAction::Add {
            feature,
            title,
            summary,
            date,
        } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
            let (_, project_dir) = ctx.require_project()?;
            let resolved_date = resolve_date(date.as_deref())?;

            let result = add_feature_update(
                project_dir,
                &feature,
                &title,
                &summary,
                &resolved_date,
                &ctx.lint_config,
            )?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!("Appended update '{}' to {}", result.heading, result.relative_path);
            }
            Ok(())
        }
    }
}

fn run_decision(action: DecisionAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    match action {
        DecisionAction::Add {
            title,
            context,
            decision,
            tradeoffs,
            feature,
            date,
        } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
            let (_, project_dir) = ctx.require_project()?;
            let resolved_date = resolve_date(date.as_deref())?;

            let result = add_decision(
                project_dir,
                &DecisionInput {
                    title: &title,
                    context: &context,
                    decision: &decision,
                    tradeoffs: &tradeoffs,
                    feature: feature.as_deref(),
                    date: &resolved_date,
                },
                &ctx.lint_config,
            )?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!(
                    "Recorded decision '{}' in {}",
                    result.heading, result.relative_path
                );
            }
            Ok(())
        }
    }
}

fn run_question(action: QuestionAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (project_slug, project_dir) = ctx.require_project()?;

    match action {
        QuestionAction::List {
            feature,
            project_only,
            all,
            resolved,
            priority,
            plain,
        } => {
            let filter = if all {
                QuestionFilter::All
            } else if resolved {
                QuestionFilter::Resolved
            } else {
                QuestionFilter::Open
            };
            let report = list_questions(
                project_dir,
                project_slug,
                feature.as_deref(),
                project_only,
                filter,
                priority,
            )?;

            if as_json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
                return Ok(());
            }

            if plain {
                if report.questions.is_empty() {
                    println!("questions: 0");
                } else {
                    for q in &report.questions {
                        let state = if q.resolved { "resolved" } else { "open" };
                        println!(
                            "{state} {} {}:L{} {}",
                            q.priority.as_str(),
                            q.source,
                            q.line,
                            q.text
                        );
                    }
                }
                return Ok(());
            }

            let heading = match filter {
                QuestionFilter::Open => format!(
                    "Open Questions ({}: {} high, {} low):",
                    report.open_count, report.high_count, report.low_count
                ),
                QuestionFilter::Resolved => {
                    format!("Resolved Questions ({}):", report.resolved_count)
                }
                QuestionFilter::All => format!(
                    "Questions ({} total: {} open, {} resolved; {} high, {} low):",
                    report.questions.len(),
                    report.open_count,
                    report.resolved_count,
                    report.high_count,
                    report.low_count
                ),
            };
            println!("{heading}");

            if report.questions.is_empty() {
                println!("  (none)");
                return Ok(());
            }

            let mut current_source: Option<&str> = None;
            for q in &report.questions {
                if current_source != Some(q.source.as_str()) {
                    println!("\n{}:", q.source);
                    current_source = Some(q.source.as_str());
                }
                let marker = if q.resolved { "x" } else { " " };
                println!(
                    "  - [{marker}] [{}] [L{}] {}",
                    q.priority.as_str(),
                    q.line,
                    q.text
                );
                if let Some(why) = &q.reason {
                    println!("        Why: {why}");
                }
                if let Some(ans) = &q.answer {
                    println!("        Answer: {ans}");
                }
            }
            Ok(())
        }
        QuestionAction::Add {
            text,
            priority,
            reason,
            feature,
            date,
        } => {
            let resolved_date = resolve_date(date.as_deref())?;
            let result = add_question(
                project_dir,
                &AddQuestionInput {
                    question: &text,
                    priority,
                    reason: &reason,
                    feature: feature.as_deref(),
                    date: &resolved_date,
                },
                &ctx.lint_config,
            )?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!(
                    "Added [{}] open question to {}: {}",
                    result.priority.as_str(),
                    result.relative_path,
                    result.question
                );
                if result.index_synced {
                    println!("  synced: 03-decisions.md");
                }
                if let Some(warn) = &result.index_sync_warning {
                    eprintln!("Warning: {warn}");
                }
            }
            Ok(())
        }
        QuestionAction::Resolve {
            query,
            answer,
            feature,
            promote_decision,
            tradeoffs,
            date,
        } => {
            let resolved_date = resolve_date(date.as_deref())?;
            let result = resolve_question(
                project_dir,
                &ResolveQuestionInput {
                    query: &query,
                    answer: &answer,
                    feature: feature.as_deref(),
                    promote_decision_title: promote_decision.as_deref(),
                    tradeoffs: tradeoffs.as_deref(),
                    date: &resolved_date,
                },
                &ctx.lint_config,
            )?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!(
                    "Resolved question in {}: {}",
                    result.relative_path, result.resolved_question
                );
                if let Some(promoted) = &result.promoted_decision {
                    println!("  promoted decision: {}", promoted.heading);
                }
                if result.index_synced {
                    println!("  synced: 03-decisions.md");
                }
                if let Some(warn) = &result.index_sync_warning {
                    eprintln!("Warning: {warn}");
                }
            }
            Ok(())
        }
        QuestionAction::Sync { date, plain } => {
            let resolved_date = resolve_date(date.as_deref())?;
            let result = sync_questions_index(project_dir, &resolved_date, &ctx.lint_config)?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else if plain {
                println!(
                    "synced={} total={} open={} resolved={} high={}",
                    result.relative_path,
                    result.feature_question_count,
                    result.open_count,
                    result.resolved_count,
                    result.high_count
                );
            } else if result.changed {
                println!(
                    "Synced {} feature question(s) ({} open, {} resolved; {} high) into {}",
                    result.feature_question_count,
                    result.open_count,
                    result.resolved_count,
                    result.high_count,
                    result.relative_path
                );
            } else {
                println!(
                    "{} is already up to date ({} feature question(s)).",
                    result.relative_path, result.feature_question_count
                );
            }
            Ok(())
        }
    }
}

fn run_fix(action: FixAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    match action {
        FixAction::New {
            slug,
            title,
            feature,
            status,
            date,
        } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
            let (project_slug, project_dir) = ctx.require_project()?;
            let parsed_status = DocStatus::from_str(&status)?;
            let resolved_date = resolve_date(date.as_deref())?;

            let result = create_fix(
                project_dir,
                project_slug,
                &slug,
                title.as_deref(),
                feature.as_deref(),
                parsed_status,
                &resolved_date,
            )?;

            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            } else {
                println!(
                    "Created fix note '{}' at {}",
                    result.fix,
                    result.created_file.display()
                );
            }
            Ok(())
        }
    }
}

fn run_write(
    target: &str,
    file: Option<&Path>,
    content: Option<&str>,
    strict: bool,
    date_override: Option<&str>,
    opts: RunOpts<'_>,
) -> Result<()> {
    let as_json = opts.json;
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (_, project_dir) = ctx.require_project()?;
    let date = resolve_date(date_override)?;
    let markdown = read_input_text("write", file, content)?;

    let result = write_validated_note(project_dir, target, &markdown, &date, &ctx.lint_config, strict)?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        println!(
            "Wrote {} ({} warning(s))",
            result.relative_path, result.report.warning_count
        );
        if result.report.warning_count > 0 {
            print_report_warnings(&result.report);
        }
    }
    Ok(())
}

fn run_section(action: SectionAction, opts: RunOpts<'_>) -> Result<()> {
    let as_json = opts.json;
    let (mode, target, section, file, content, strict, date_override, cmd_name) = match action {
        SectionAction::Set {
            target,
            section,
            file,
            content,
            strict,
            date,
        } => (
            SectionEditMode::Set,
            target,
            section,
            file,
            content,
            strict,
            date,
            "section set",
        ),
        SectionAction::Append {
            target,
            section,
            file,
            content,
            strict,
            date,
        } => (
            SectionEditMode::Append,
            target,
            section,
            file,
            content,
            strict,
            date,
            "section append",
        ),
    };

    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (_, project_dir) = ctx.require_project()?;
    let resolved_date = resolve_date(date_override.as_deref())?;
    let body = read_input_text(cmd_name, file.as_deref(), content.as_deref())?;

    let result = edit_section_validated(&SectionEditRequest {
        project_dir,
        target: &target,
        section_query: &section,
        body_input: &body,
        mode,
        date: &resolved_date,
        lint_cfg: &ctx.lint_config,
        strict,
    })?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        let verb = match mode {
            SectionEditMode::Set => "Updated",
            SectionEditMode::Append => "Appended to",
        };
        println!(
            "{verb} section '{}' in {} ({} warning(s))",
            result.section.as_deref().unwrap_or(&section),
            result.relative_path,
            result.report.warning_count
        );
        if result.report.warning_count > 0 {
            print_report_warnings(&result.report);
        }
    }
    Ok(())
}

fn run_check(target: Option<&str>, strict: bool, opts: RunOpts<'_>) -> Result<()> {
    let (as_json, plain) = (opts.json, opts.plain);
    let cwd = current_dir()?;
    let ctx = resolve_context(opts.config, opts.project, opts.dir, &cwd)?;
    let (project_slug, project_dir) = ctx.require_project()?;

    let check = check_notes(project_dir, project_slug, target, &ctx.lint_config, strict)?;

    if !check.passed {
        return Err(WriterError::LintFailed {
            reports: check.reports,
            error_count: check.total_errors,
            warning_count: check.total_warnings,
        });
    }

    if as_json {
        println!("{}", serde_json::to_string_pretty(&check).unwrap());
    } else if plain {
        println!(
            "ok\tfiles={}\terrors={}\twarnings={}",
            check.total_files, check.total_errors, check.total_warnings
        );
        for report in &check.reports {
            for diag in &report.diagnostics {
                println!(
                    "{}\tL{}\t{}\t{}\t{}",
                    diag.file,
                    diag.line,
                    diag.severity.as_str(),
                    diag.rule,
                    diag.message
                );
            }
        }
    } else {
        println!(
            "Checked {} file(s): {} error(s), {} warning(s)",
            check.total_files, check.total_errors, check.total_warnings
        );
        for report in &check.reports {
            if !report.diagnostics.is_empty() {
                print_report_warnings(report);
            }
        }
    }

    Ok(())
}
