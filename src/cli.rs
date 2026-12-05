use crate::config::{
    DEFAULT_PROJECTS_DIR, GlobalConfig, ProjectSource, resolve_context, resolve_global_config_path,
    save_global_config,
};
use crate::error::{Result, WriterError};
use crate::scaffold::{create_feature, create_fix, init_project, resolve_date};
use crate::schema::DocStatus;
use clap::{Parser, Subcommand};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Debug, Parser)]
#[command(
    name = "writer",
    version,
    about = "writer.md — Agent-first CLI for standardized project and feature docs in Obsidian",
    long_about = None
)]
pub struct Cli {
    /// Target project slug (overrides .writer.toml auto-detection)
    #[arg(short, long, global = true)]
    pub project: Option<String>,

    /// Path to global config.toml (overrides WRITER_MD_CONFIG and OS default)
    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    /// Emit machine-readable JSON output
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// View or update global vault configuration and inspect project resolution
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Initialize a new project in the Obsidian vault (and optionally .writer.toml)
    Init {
        /// Project slug (falls back to --project if omitted)
        slug: Option<String>,

        /// Optional human-readable display title (defaults to humanized slug)
        #[arg(long)]
        title: Option<String>,

        /// Write a .writer.toml pointer file in the current repository
        #[arg(long)]
        link: bool,

        /// Override creation date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Show project status, feature statuses, and open questions
    Status,
    /// List projects, features, or notes
    List,
    /// View a note or specific section
    View,
    /// Show heading outline and line ranges for a note
    Outline,
    /// Print active writing rules and prose guidance for agents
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
    Write,
    /// Set or append a targeted heading section after passing lint checks
    Section,
    /// Run the Markdown AST linter against notes without modifying files
    Check,
    /// Append a structured entry to feature updates.md
    Update,
    /// Record a decision in 03-decisions.md or feature implementation.md
    Decision,
    /// Add or resolve open questions
    Question,
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Print the global config file path
    Path,
    /// Set global Obsidian vault path and projects directory
    Set {
        /// Absolute or tilde path to your Obsidian vault
        #[arg(long)]
        vault: String,

        /// Vault-relative directory where project folders live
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
    Finish,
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

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Config { action } => {
            run_config(action, cli.config.as_deref(), cli.project.as_deref(), cli.json)
        }
        Commands::Init {
            slug,
            title,
            link,
            date,
        } => run_init(
            slug,
            title,
            link,
            date,
            cli.config.as_deref(),
            cli.project.as_deref(),
            cli.json,
        ),
        Commands::Feature { action } => {
            run_feature(action, cli.config.as_deref(), cli.project.as_deref(), cli.json)
        }
        Commands::Fix { action } => {
            run_fix(action, cli.config.as_deref(), cli.project.as_deref(), cli.json)
        }
        Commands::Status => Err(WriterError::NotImplemented { command: "status" }),
        Commands::List => Err(WriterError::NotImplemented { command: "list" }),
        Commands::View => Err(WriterError::NotImplemented { command: "view" }),
        Commands::Outline => Err(WriterError::NotImplemented { command: "outline" }),
        Commands::Rules => Err(WriterError::NotImplemented { command: "rules" }),
        Commands::Write => Err(WriterError::NotImplemented { command: "write" }),
        Commands::Section => Err(WriterError::NotImplemented { command: "section" }),
        Commands::Check => Err(WriterError::NotImplemented { command: "check" }),
        Commands::Update => Err(WriterError::NotImplemented { command: "update" }),
        Commands::Decision => Err(WriterError::NotImplemented { command: "decision" }),
        Commands::Question => Err(WriterError::NotImplemented { command: "question" }),
    }
}

fn current_dir() -> Result<PathBuf> {
    std::env::current_dir().map_err(|source| WriterError::IoRead {
        path: PathBuf::from("."),
        source,
    })
}

fn run_config(
    action: ConfigAction,
    config_override: Option<&Path>,
    project_override: Option<&str>,
    as_json: bool,
) -> Result<()> {
    match action {
        ConfigAction::Path => {
            let path = resolve_global_config_path(config_override)?;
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
            let path = resolve_global_config_path(config_override)?;
            let cfg = GlobalConfig {
                vault_path: vault.trim().to_string(),
                projects_dir: projects_dir.trim().to_string(),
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
            let ctx = resolve_context(config_override, project_override, &cwd)?;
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
    date_override: Option<String>,
    config_override: Option<&Path>,
    project_override: Option<&str>,
    as_json: bool,
) -> Result<()> {
    let cwd = current_dir()?;
    let ctx = resolve_context(config_override, project_override, &cwd)?;
    let slug = slug_arg
        .or_else(|| project_override.map(ToOwned::to_owned))
        .ok_or(WriterError::ProjectNotResolved)?;
    let date = resolve_date(date_override.as_deref())?;

    let result = init_project(
        &ctx.projects_root,
        &slug,
        title.as_deref(),
        link,
        &cwd,
        &date,
    )?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        println!("Initialized project '{}' at {}", result.project, result.project_dir.display());
        for file in &result.created_files {
            println!("  created: {}", file.display());
        }
        if let Some(repo_cfg) = &result.repo_config_path {
            println!("  linked:  {}", repo_cfg.display());
        }
    }
    Ok(())
}

fn run_feature(
    action: FeatureAction,
    config_override: Option<&Path>,
    project_override: Option<&str>,
    as_json: bool,
) -> Result<()> {
    match action {
        FeatureAction::New { slug, title, date } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(config_override, project_override, &cwd)?;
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
                for file in &result.created_files {
                    println!("  created: {}", file.display());
                }
                println!("  linked:  {} -> {}", result.overview_updated.display(), result.wikilink);
            }
            Ok(())
        }
        FeatureAction::Finish => Err(WriterError::NotImplemented {
            command: "feature finish",
        }),
    }
}

fn run_fix(
    action: FixAction,
    config_override: Option<&Path>,
    project_override: Option<&str>,
    as_json: bool,
) -> Result<()> {
    match action {
        FixAction::New {
            slug,
            title,
            feature,
            status,
            date,
        } => {
            let cwd = current_dir()?;
            let ctx = resolve_context(config_override, project_override, &cwd)?;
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
