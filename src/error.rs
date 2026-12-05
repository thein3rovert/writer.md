use crate::linter::LintReport;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WriterError {
    #[error(
        "Global config not found at {path}.\nRun `writer config set --vault <path>` (or `--kb <path>`) or set `WRITER_MD_CONFIG` to an existing config file."
    )]
    MissingGlobalConfig { path: PathBuf },

    #[error("Could not determine the OS config directory. Set `WRITER_MD_CONFIG` or pass `--config <path>`.")]
    MissingConfigDir,

    #[error("Failed to read {path}: {source}")]
    IoRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to write {path}: {source}")]
    IoWrite {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Invalid TOML in {path}: {message}")]
    InvalidToml { path: PathBuf, message: String },

    #[error("Invalid configuration in {path}: {message}")]
    InvalidConfig { path: PathBuf, message: String },

    #[error("Invalid project slug '{slug}': {reason}")]
    InvalidProjectSlug { slug: String, reason: String },

    #[error("Invalid {kind} slug '{slug}': {reason}")]
    InvalidSlug {
        kind: &'static str,
        slug: String,
        reason: String,
    },

    #[error("Invalid target '{target}': {reason}")]
    InvalidTarget { target: String, reason: String },

    #[error("Invalid date '{value}': expected YYYY-MM-DD format.")]
    InvalidDate { value: String },

    #[error("Invalid status '{value}': expected one of draft, in-progress, done, archived.")]
    InvalidStatus { value: String },

    #[error(
        "No target project resolved. Pass `--project <slug>` or create a `.writer.toml` file containing `project = \"<slug>\"` in this repository."
    )]
    ProjectNotResolved,

    #[error(
        "Project '{project}' does not exist at {path}. Run `writer init {project}` first."
    )]
    ProjectNotFound { project: String, path: PathBuf },

    #[error("Note '{target}' not found at {path}.")]
    NoteNotFound { target: String, path: PathBuf },

    #[error("{kind} already exists at {path}; refusing to overwrite existing files.")]
    AlreadyExists { kind: &'static str, path: PathBuf },

    #[error("Expected section `## {section}` was not found in {path}.")]
    MissingSection { section: String, path: PathBuf },

    #[error("Section query '{query}' matched multiple headings in {path}: {matches}. Use the full heading text.")]
    AmbiguousSection {
        query: String,
        path: PathBuf,
        matches: String,
    },

    #[error("Lint validation failed with {error_count} error(s) and {warning_count} warning(s); no files were modified.")]
    LintFailed {
        reports: Vec<LintReport>,
        error_count: usize,
        warning_count: usize,
    },

    #[error("Empty input provided for `{command}`. Pass `--content`, `--file`, or pipe markdown on stdin.")]
    EmptyInput { command: &'static str },

    #[error("Cannot finish feature '{feature}': {count} unresolved open question(s) remain:\n{details}")]
    UnresolvedOpenQuestions {
        feature: String,
        count: usize,
        details: String,
    },

    #[error("No open question matching '{query}' was found in {path}.")]
    QuestionNotFound { query: String, path: PathBuf },

    #[error("Query '{query}' matched multiple open questions in {path}:\n{matches}")]
    AmbiguousQuestion {
        query: String,
        path: PathBuf,
        matches: String,
    },

    #[error("Command `{command}` is planned for an upcoming task and is not implemented yet.")]
    NotImplemented { command: &'static str },
}

impl WriterError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingGlobalConfig { .. } => "MISSING_GLOBAL_CONFIG",
            Self::MissingConfigDir => "MISSING_CONFIG_DIR",
            Self::IoRead { .. } => "IO_READ_ERROR",
            Self::IoWrite { .. } => "IO_WRITE_ERROR",
            Self::InvalidToml { .. } => "INVALID_TOML",
            Self::InvalidConfig { .. } => "INVALID_CONFIG",
            Self::InvalidProjectSlug { .. } => "INVALID_PROJECT_SLUG",
            Self::InvalidSlug { .. } => "INVALID_SLUG",
            Self::InvalidTarget { .. } => "INVALID_TARGET",
            Self::InvalidDate { .. } => "INVALID_DATE",
            Self::InvalidStatus { .. } => "INVALID_STATUS",
            Self::ProjectNotResolved => "PROJECT_NOT_RESOLVED",
            Self::ProjectNotFound { .. } => "PROJECT_NOT_FOUND",
            Self::NoteNotFound { .. } => "NOTE_NOT_FOUND",
            Self::AlreadyExists { .. } => "ALREADY_EXISTS",
            Self::MissingSection { .. } => "MISSING_SECTION",
            Self::AmbiguousSection { .. } => "AMBIGUOUS_SECTION",
            Self::LintFailed { .. } => "LINT_FAILED",
            Self::EmptyInput { .. } => "EMPTY_INPUT",
            Self::UnresolvedOpenQuestions { .. } => "UNRESOLVED_OPEN_QUESTIONS",
            Self::QuestionNotFound { .. } => "QUESTION_NOT_FOUND",
            Self::AmbiguousQuestion { .. } => "AMBIGUOUS_QUESTION",
            Self::NotImplemented { .. } => "NOT_IMPLEMENTED",
        }
    }
}

pub type Result<T> = std::result::Result<T, WriterError>;
