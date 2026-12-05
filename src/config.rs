use crate::error::{Result, WriterError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_ENV_VAR: &str = "WRITER_MD_CONFIG";
pub const REPO_CONFIG_FILE: &str = ".writer.toml";
pub const DEFAULT_PROJECTS_DIR: &str = "project";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GlobalConfig {
    pub vault_path: String,
    #[serde(default = "default_projects_dir")]
    pub projects_dir: String,
}

fn default_projects_dir() -> String {
    DEFAULT_PROJECTS_DIR.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RepoConfig {
    pub project: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ProjectSource {
    CliFlag,
    RepoConfig { path: PathBuf },
    None,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResolvedContext {
    pub config_path: PathBuf,
    pub vault_path: PathBuf,
    pub projects_dir: String,
    pub projects_root: PathBuf,
    pub project: Option<String>,
    pub project_dir: Option<PathBuf>,
    pub project_source: ProjectSource,
}

impl ResolvedContext {
    pub fn require_project(&self) -> Result<(&str, &Path)> {
        match (self.project.as_deref(), self.project_dir.as_deref()) {
            (Some(slug), Some(dir)) => Ok((slug, dir)),
            _ => Err(WriterError::ProjectNotResolved),
        }
    }
}

pub fn resolve_global_config_path(cli_override: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = cli_override {
        return Ok(expand_tilde(path));
    }

    if let Ok(env_path) = std::env::var(CONFIG_ENV_VAR) {
        let trimmed = env_path.trim();
        if !trimmed.is_empty() {
            return Ok(expand_tilde(Path::new(trimmed)));
        }
    }

    let base = dirs::config_dir().ok_or(WriterError::MissingConfigDir)?;
    Ok(base.join("writer-md").join("config.toml"))
}

pub fn load_global_config(config_path: &Path) -> Result<GlobalConfig> {
    if !config_path.exists() {
        return Err(WriterError::MissingGlobalConfig {
            path: config_path.to_path_buf(),
        });
    }

    let raw = fs::read_to_string(config_path).map_err(|source| WriterError::IoRead {
        path: config_path.to_path_buf(),
        source,
    })?;

    let mut cfg: GlobalConfig =
        toml::from_str(&raw).map_err(|err| WriterError::InvalidToml {
            path: config_path.to_path_buf(),
            message: err.message().to_string(),
        })?;

    cfg.vault_path = cfg.vault_path.trim().to_string();
    cfg.projects_dir = cfg.projects_dir.trim().to_string();

    validate_global_config(&cfg, config_path)?;
    Ok(cfg)
}

pub fn save_global_config(config_path: &Path, cfg: &GlobalConfig) -> Result<()> {
    validate_global_config(cfg, config_path)?;

    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| WriterError::IoWrite {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let serialized = toml::to_string_pretty(cfg).map_err(|err| WriterError::InvalidConfig {
        path: config_path.to_path_buf(),
        message: err.to_string(),
    })?;

    fs::write(config_path, serialized).map_err(|source| WriterError::IoWrite {
        path: config_path.to_path_buf(),
        source,
    })
}

pub fn find_repo_config(start_dir: &Path) -> Option<PathBuf> {
    let mut current = Some(start_dir);
    while let Some(dir) = current {
        let candidate = dir.join(REPO_CONFIG_FILE);
        if candidate.is_file() {
            return Some(candidate);
        }
        current = dir.parent();
    }
    None
}

pub fn load_repo_config(repo_config_path: &Path) -> Result<RepoConfig> {
    let raw = fs::read_to_string(repo_config_path).map_err(|source| WriterError::IoRead {
        path: repo_config_path.to_path_buf(),
        source,
    })?;

    let mut cfg: RepoConfig =
        toml::from_str(&raw).map_err(|err| WriterError::InvalidToml {
            path: repo_config_path.to_path_buf(),
            message: err.message().to_string(),
        })?;

    cfg.project = cfg.project.trim().to_string();
    validate_project_slug(&cfg.project)?;
    Ok(cfg)
}

pub fn resolve_context(
    config_override: Option<&Path>,
    project_override: Option<&str>,
    cwd: &Path,
) -> Result<ResolvedContext> {
    let config_path = resolve_global_config_path(config_override)?;
    let global = load_global_config(&config_path)?;

    let vault_path = expand_vault_path(&global.vault_path);
    let projects_root = join_cross_platform(&vault_path, &global.projects_dir);

    let (project, project_source) = if let Some(cli_project) = project_override {
        let trimmed = cli_project.trim();
        validate_project_slug(trimmed)?;
        (Some(trimmed.to_string()), ProjectSource::CliFlag)
    } else if let Some(repo_path) = find_repo_config(cwd) {
        let repo_cfg = load_repo_config(&repo_path)?;
        (
            Some(repo_cfg.project),
            ProjectSource::RepoConfig { path: repo_path },
        )
    } else {
        (None, ProjectSource::None)
    };

    let project_dir = project
        .as_deref()
        .map(|slug| join_cross_platform(&projects_root, slug));

    Ok(ResolvedContext {
        config_path,
        vault_path,
        projects_dir: global.projects_dir,
        projects_root,
        project,
        project_dir,
        project_source,
    })
}

pub fn validate_project_slug(slug: &str) -> Result<()> {
    if slug.is_empty() {
        return Err(WriterError::InvalidProjectSlug {
            slug: slug.to_string(),
            reason: "project slug cannot be empty".to_string(),
        });
    }

    if slug == "." || slug == ".." {
        return Err(WriterError::InvalidProjectSlug {
            slug: slug.to_string(),
            reason: "project slug cannot be '.' or '..'".to_string(),
        });
    }

    if slug.contains('/') || slug.contains('\\') || slug.contains("..") {
        return Err(WriterError::InvalidProjectSlug {
            slug: slug.to_string(),
            reason: "project slug cannot contain path separators or '..'".to_string(),
        });
    }

    if slug.chars().any(|c| c.is_control()) {
        return Err(WriterError::InvalidProjectSlug {
            slug: slug.to_string(),
            reason: "project slug cannot contain control characters".to_string(),
        });
    }

    Ok(())
}

fn validate_global_config(cfg: &GlobalConfig, config_path: &Path) -> Result<()> {
    if cfg.vault_path.trim().is_empty() {
        return Err(WriterError::InvalidConfig {
            path: config_path.to_path_buf(),
            message: "`vault_path` must not be empty".to_string(),
        });
    }

    let projects_dir = cfg.projects_dir.trim();
    if projects_dir.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(WriterError::InvalidConfig {
            path: config_path.to_path_buf(),
            message: "`projects_dir` must not contain parent traversal ('..')".to_string(),
        });
    }

    Ok(())
}

fn expand_tilde(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    expand_tilde_str(&raw)
}

fn expand_vault_path(raw: &str) -> PathBuf {
    if is_windows_style_path(raw) {
        return PathBuf::from(raw);
    }
    expand_tilde_str(raw)
}

fn expand_tilde_str(raw: &str) -> PathBuf {
    if raw == "~"
        && let Some(home) = dirs::home_dir()
    {
        return home;
    }

    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\"))
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }

    PathBuf::from(raw)
}

fn is_windows_style_path(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    let has_drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/');
    let is_unc = raw.starts_with("\\\\");
    has_drive || is_unc
}

pub fn join_cross_platform(base: &Path, sub: &str) -> PathBuf {
    let trimmed = sub.trim().trim_matches(['/', '\\']);
    if trimmed.is_empty() {
        return base.to_path_buf();
    }

    let base_str = base.to_string_lossy();
    if is_windows_style_path(&base_str) && base_str.contains('\\') {
        let normalized_base = base_str.trim_end_matches(['\\', '/']);
        let normalized_sub = trimmed
            .split(['/', '\\'])
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\\");
        return PathBuf::from(format!("{normalized_base}\\{normalized_sub}"));
    }

    let mut out = base.to_path_buf();
    for segment in trimmed.split(['/', '\\']).filter(|s| !s.is_empty()) {
        out.push(segment);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn joins_linux_and_windows_paths_cleanly() {
        let linux_root = join_cross_platform(
            Path::new("/home/user/obsidian_vault"),
            "03-Resources/project",
        );
        assert_eq!(
            linux_root,
            PathBuf::from("/home/user/obsidian_vault/03-Resources/project")
        );

        let win_root = join_cross_platform(
            Path::new(r"C:\Users\02719269\Documents\03-Resources\work_Elanco"),
            "project",
        );
        assert_eq!(
            win_root,
            PathBuf::from(r"C:\Users\02719269\Documents\03-Resources\work_Elanco\project")
        );

        let win_proj = join_cross_platform(&win_root, "writer.md");
        assert_eq!(
            win_proj,
            PathBuf::from(
                r"C:\Users\02719269\Documents\03-Resources\work_Elanco\project\writer.md"
            )
        );
    }

    #[test]
    fn resolves_repo_pointer_from_nested_subdirectory() {
        let tmp = TempDir::new().unwrap();
        let cfg_path = tmp.path().join("config.toml");
        save_global_config(
            &cfg_path,
            &GlobalConfig {
                vault_path: "/vault".to_string(),
                projects_dir: "project".to_string(),
            },
        )
        .unwrap();

        let repo_root = tmp.path().join("my-repo");
        let nested = repo_root.join("src").join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(repo_root.join(REPO_CONFIG_FILE), "project = \"writer.md\"\n").unwrap();

        let ctx = resolve_context(Some(&cfg_path), None, &nested).unwrap();
        assert_eq!(ctx.project.as_deref(), Some("writer.md"));
        assert_eq!(ctx.project_dir, Some(PathBuf::from("/vault/project/writer.md")));
        assert_eq!(
            ctx.project_source,
            ProjectSource::RepoConfig {
                path: repo_root.join(REPO_CONFIG_FILE)
            }
        );
    }

    #[test]
    fn cli_project_flag_overrides_repo_pointer() {
        let tmp = TempDir::new().unwrap();
        let cfg_path = tmp.path().join("config.toml");
        save_global_config(
            &cfg_path,
            &GlobalConfig {
                vault_path: "/vault".to_string(),
                projects_dir: "project".to_string(),
            },
        )
        .unwrap();

        let repo_root = tmp.path().join("repo");
        fs::create_dir_all(&repo_root).unwrap();
        fs::write(repo_root.join(REPO_CONFIG_FILE), "project = \"from-repo\"\n").unwrap();

        let ctx = resolve_context(Some(&cfg_path), Some("override-app"), &repo_root).unwrap();
        assert_eq!(ctx.project.as_deref(), Some("override-app"));
        assert_eq!(
            ctx.project_dir,
            Some(PathBuf::from("/vault/project/override-app"))
        );
        assert_eq!(ctx.project_source, ProjectSource::CliFlag);
    }

    #[test]
    fn rejects_invalid_slugs_and_empty_vault() {
        assert!(validate_project_slug("").is_err());
        assert!(validate_project_slug("..").is_err());
        assert!(validate_project_slug("../escape").is_err());
        assert!(validate_project_slug("a/b").is_err());
        assert!(validate_project_slug(r"a\b").is_err());
        assert!(validate_project_slug("writer.md").is_ok());

        let tmp = TempDir::new().unwrap();
        let cfg_path = tmp.path().join("config.toml");
        fs::write(&cfg_path, "vault_path = \"   \"\n").unwrap();
        let err = load_global_config(&cfg_path).unwrap_err();
        assert_eq!(err.code(), "INVALID_CONFIG");
    }
}
