use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WriterError {
    #[error(
        "Global config not found at {path}.\nRun `writer config set --vault <vault-path>` or set `WRITER_MD_CONFIG` to an existing config file."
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

    #[error(
        "No target project resolved. Pass `--project <slug>` or create a `.writer.toml` file containing `project = \"<slug>\"` in this repository."
    )]
    ProjectNotResolved,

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
            Self::ProjectNotResolved => "PROJECT_NOT_RESOLVED",
            Self::NotImplemented { .. } => "NOT_IMPLEMENTED",
        }
    }
}

pub type Result<T> = std::result::Result<T, WriterError>;
