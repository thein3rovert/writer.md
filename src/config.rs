use crate::error::{Result, WriterError};
use crate::linter::{LintConfig, LintRuleOverrides};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_ENV_VAR: &str = "WRITER_MD_CONFIG";
pub const REPO_CONFIG_FILE: &str = ".writer.toml";
pub const GLOBAL_RULES_FILE: &str = "rules.toml";
pub const DEFAULT_PROJECTS_DIR: &str = "project";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GlobalConfig {
    #[serde(alias = "kb_path", alias = "root_path")]
    pub vault_path: String,
    #[serde(default = "default_projects_dir")]
    pub projects_dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<LintRuleOverrides>,
}

fn default_projects_dir() -> String {
    DEFAULT_PROJECTS_DIR.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RepoConfig {
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "dir")]
    pub projects_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<LintRuleOverrides>,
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
    #[serde(skip_serializing)]
    pub lint_config: LintConfig,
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

pub fn load_rules_file(rules_path: &Path) -> Result<LintRuleOverrides> {
    let raw = fs::read_to_string(rules_path).map_err(|source| WriterError::IoRead {
        path: rules_path.to_path_buf(),
        source,
    })?;

    toml::from_str(&raw).map_err(|err| WriterError::InvalidToml {
        path: rules_path.to_path_buf(),
        message: err.message().to_string(),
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
    if let Some(ref raw_dir) = cfg.projects_dir {
        cfg.projects_dir = Some(validate_projects_dir(raw_dir, repo_config_path)?);
    }
    Ok(cfg)
}

/// Resolve effective LintConfig without failing when global config does not yet exist
/// (used by `writer rules` so it works anywhere while still respecting active overrides).
pub fn resolve_effective_lint_config(config_override: Option<&Path>, cwd: &Path) -> Result<LintConfig> {
    let mut lint_cfg = LintConfig::default();

    if let Ok(config_path) = resolve_global_config_path(config_override)
        && config_path.is_file()
    {
        let global = load_global_config(&config_path)?;
        apply_global_rules(&mut lint_cfg, &config_path, &global)?;
    }

    if let Some(repo_path) = find_repo_config(cwd) {
        let repo_cfg = load_repo_config(&repo_path)?;
        apply_repo_rules(&mut lint_cfg, &repo_path, &repo_cfg)?;
    }

    Ok(lint_cfg)
}

pub fn resolve_context(
    config_override: Option<&Path>,
    project_override: Option<&str>,
    dir_override: Option<&str>,
    cwd: &Path,
) -> Result<ResolvedContext> {
    let config_path = resolve_global_config_path(config_override)?;
    let global = load_global_config(&config_path)?;

    let mut lint_config = LintConfig::default();
    apply_global_rules(&mut lint_config, &config_path, &global)?;

    let vault_path = expand_vault_path(&global.vault_path);
    let mut effective_projects_dir = global.projects_dir;

    let (project, project_source) = if let Some(cli_project) = project_override {
        let trimmed = cli_project.trim();
        validate_project_slug(trimmed)?;
        // Still apply repo-level `[rules]` and `projects_dir` if the current repo matches the targeted project
        if let Some(repo_path) = find_repo_config(cwd)
            && let Ok(repo_cfg) = load_repo_config(&repo_path)
            && repo_cfg.project == trimmed
        {
            apply_repo_rules(&mut lint_config, &repo_path, &repo_cfg)?;
            if let Some(repo_dir) = repo_cfg.projects_dir {
                effective_projects_dir = repo_dir;
            }
        }
        (Some(trimmed.to_string()), ProjectSource::CliFlag)
    } else if let Some(repo_path) = find_repo_config(cwd) {
        let repo_cfg = load_repo_config(&repo_path)?;
        apply_repo_rules(&mut lint_config, &repo_path, &repo_cfg)?;
        if let Some(repo_dir) = repo_cfg.projects_dir {
            effective_projects_dir = repo_dir;
        }
        (
            Some(repo_cfg.project),
            ProjectSource::RepoConfig { path: repo_path },
        )
    } else {
        (None, ProjectSource::None)
    };

    if let Some(cli_dir) = dir_override {
        effective_projects_dir = validate_projects_dir(cli_dir, &config_path)?;
    }

    let projects_root = join_cross_platform(&vault_path, &effective_projects_dir);

    let project_dir = project
        .as_deref()
        .map(|slug| join_cross_platform(&projects_root, slug));

    Ok(ResolvedContext {
        config_path,
        vault_path,
        projects_dir: effective_projects_dir,
        projects_root,
        project,
        project_dir,
        project_source,
        lint_config,
    })
}

fn apply_global_rules(
    lint_cfg: &mut LintConfig,
    config_path: &Path,
    global: &GlobalConfig,
) -> Result<()> {
    if let Some(ref rules) = global.rules {
        lint_cfg.apply_overrides(rules);
        lint_cfg.validate().map_err(|message| WriterError::InvalidConfig {
            path: config_path.to_path_buf(),
            message,
        })?;
    }

    if let Some(parent) = config_path.parent() {
        let sibling_rules = parent.join(GLOBAL_RULES_FILE);
        if sibling_rules.is_file() {
            let overrides = load_rules_file(&sibling_rules)?;
            lint_cfg.apply_overrides(&overrides);
            lint_cfg.validate().map_err(|message| WriterError::InvalidConfig {
                path: sibling_rules,
                message,
            })?;
        }
    }

    Ok(())
}

fn apply_repo_rules(
    lint_cfg: &mut LintConfig,
    repo_path: &Path,
    repo_cfg: &RepoConfig,
) -> Result<()> {
    if let Some(ref rules) = repo_cfg.rules {
        lint_cfg.apply_overrides(rules);
        lint_cfg.validate().map_err(|message| WriterError::InvalidConfig {
            path: repo_path.to_path_buf(),
            message,
        })?;
    }
    Ok(())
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

pub fn validate_projects_dir(raw: &str, source_path: &Path) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('/') || trimmed.starts_with('\\') || is_windows_style_path(trimmed) {
        return Err(WriterError::InvalidConfig {
            path: source_path.to_path_buf(),
            message: "`projects_dir` must be relative to the knowledge base root (cannot be an absolute path)".to_string(),
        });
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(WriterError::InvalidConfig {
            path: source_path.to_path_buf(),
            message: "`projects_dir` cannot contain control characters".to_string(),
        });
    }
    if trimmed.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(WriterError::InvalidConfig {
            path: source_path.to_path_buf(),
            message: "`projects_dir` must not contain parent traversal ('..')".to_string(),
        });
    }

    let cleaned = trimmed.trim_end_matches(['/', '\\']);
    if cleaned == "." {
        Ok(String::new())
    } else {
        Ok(cleaned.to_string())
    }
}

fn validate_global_config(cfg: &GlobalConfig, config_path: &Path) -> Result<()> {
    if cfg.vault_path.trim().is_empty() {
        return Err(WriterError::InvalidConfig {
            path: config_path.to_path_buf(),
            message: "`vault_path` must not be empty".to_string(),
        });
    }

    validate_projects_dir(&cfg.projects_dir, config_path)?;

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
    use crate::linter::Severity;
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
                rules: None,
            },
        )
        .unwrap();

        let repo_root = tmp.path().join("my-repo");
        let nested = repo_root.join("src").join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(repo_root.join(REPO_CONFIG_FILE), "project = \"writer.md\"\n").unwrap();

        let ctx = resolve_context(Some(&cfg_path), None, None, &nested).unwrap();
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
                rules: None,
            },
        )
        .unwrap();

        let repo_root = tmp.path().join("repo");
        fs::create_dir_all(&repo_root).unwrap();
        fs::write(repo_root.join(REPO_CONFIG_FILE), "project = \"from-repo\"\n").unwrap();

        let ctx = resolve_context(Some(&cfg_path), Some("override-app"), None, &repo_root).unwrap();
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

    #[test]
    fn layers_default_global_and_project_rule_overrides() {
        let tmp = TempDir::new().unwrap();
        let cfg_path = tmp.path().join("config.toml");
        fs::write(
            &cfg_path,
            "\
vault_path = \"/vault\"
projects_dir = \"project\"

[rules]
paragraph_length = \"error\"
max_bullets_per_list = 8
",
        )
        .unwrap();

        // Global sibling rules.toml overrides global config.toml [rules]
        fs::write(
            tmp.path().join(GLOBAL_RULES_FILE),
            "max_section_words = 500\n",
        )
        .unwrap();

        let repo = tmp.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        fs::write(
            repo.join(REPO_CONFIG_FILE),
            "\
project = \"my-app\"

[rules]
max_bullets_per_list = 4
section_length = \"off\"
",
        )
        .unwrap();

        let ctx = resolve_context(Some(&cfg_path), None, None, &repo).unwrap();
        // Inherited from global config.toml
        assert_eq!(ctx.lint_config.paragraph_length, Severity::Error);
        // Inherited from sibling rules.toml
        assert_eq!(ctx.lint_config.max_section_words, 500);
        // Overridden by repo .writer.toml
        assert_eq!(ctx.lint_config.max_bullets_per_list, 4);
        assert_eq!(ctx.lint_config.section_length, Severity::Off);
        // Untouched default fallback
        assert_eq!(ctx.lint_config.max_words_per_bullet, 25);
    }

    #[test]
    fn resolves_per_repo_projects_dir_and_cli_dir_override_safely() {
        let tmp = TempDir::new().unwrap();
        let cfg_path = tmp.path().join("config.toml");
        save_global_config(
            &cfg_path,
            &GlobalConfig {
                vault_path: "/vault".to_string(),
                projects_dir: "project".to_string(),
                rules: None,
            },
        )
        .unwrap();

        let repo = tmp.path().join("ztp-repo");
        fs::create_dir_all(&repo).unwrap();
        fs::write(
            repo.join(REPO_CONFIG_FILE),
            "project = \"ztp\"\nprojects_dir = \"work/projects/Network Automation/\"\n",
        )
        .unwrap();

        // Repo `.writer.toml` overrides global `projects_dir` cleanly (including spaces & nested path)
        let ctx = resolve_context(Some(&cfg_path), None, None, &repo).unwrap();
        assert_eq!(ctx.projects_dir, "work/projects/Network Automation");
        assert_eq!(
            ctx.project_dir,
            Some(PathBuf::from("/vault/work/projects/Network Automation/ztp"))
        );

        // CLI `--dir` overrides `.writer.toml`
        let cli_ctx = resolve_context(Some(&cfg_path), None, Some("custom/team"), &repo).unwrap();
        assert_eq!(cli_ctx.projects_dir, "custom/team");
        assert_eq!(
            cli_ctx.project_dir,
            Some(PathBuf::from("/vault/custom/team/ztp"))
        );

        // Unsafe absolute or traversal paths are rejected
        assert!(validate_projects_dir("../escape", &cfg_path).is_err());
        assert!(validate_projects_dir("/etc/passwd", &cfg_path).is_err());
        assert!(validate_projects_dir(r"C:\outside", &cfg_path).is_err());
    }
}
