use directories::{BaseDirs, ProjectDirs};
use lombok_macros::{Getter, Setter};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{Manager, Runtime};
use tauri_plugin_fs::FsExt;

#[derive(lombok_macros::Getter)]
pub struct AppDirectories {
    config_file: Option<PathBuf>,
}

impl AppDirectories {
    pub fn new() -> Self {
        let project_dirs = ProjectDirs::from("com", "", "animelist-studio");

        match project_dirs {
            Some(dirs) => Self {
                config_file: Some(dirs.config_dir().join("config.toml")),
            },
            None => Self { config_file: None },
        }
    }
}

pub fn app_directories() -> &'static AppDirectories {
    static CONFIG: std::sync::OnceLock<AppDirectories> = std::sync::OnceLock::new();
    CONFIG.get_or_init(AppDirectories::new)
}

fn expand_home(path: &Path) -> PathBuf {
    match (path.strip_prefix("~"), BaseDirs::new()) {
        (Ok(rest), Some(dirs)) => dirs.home_dir().join(rest),
        _ => path.to_path_buf(),
    }
}

fn contract_home(path: &Path) -> PathBuf {
    match BaseDirs::new().map(|dirs| path.strip_prefix(dirs.home_dir())) {
        Some(Ok(rest)) => Path::new("~").join(rest),
        _ => path.to_path_buf(),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Git,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VcsConfig {
    pub enabled: bool,
    pub provider: Provider,
}

impl Default for VcsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            provider: Provider::default(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Getter, Setter)]
pub struct Config {
    store_path: Option<PathBuf>,
    store_schema_path: Option<PathBuf>,
    #[serde(default)]
    vcs: VcsConfig,
}

impl Config {
    pub fn new(app_dirs: &AppDirectories) -> anyhow::Result<Self> {
        let config_file = app_dirs
            .config_file
            .clone()
            .ok_or_else(|| anyhow::anyhow!("could not determine config file path"))?;

        let config_directory = config_file
            .parent()
            .ok_or_else(|| anyhow::anyhow!("config file has no parent directory"))?;
        std::fs::create_dir_all(config_directory)?;

        let mut config = config_file
            .exists()
            .then(|| {
                std::fs::read_to_string(&config_file)
                    .map_err(anyhow::Error::from)
                    .and_then(|content| {
                        toml::from_str::<Config>(&content).map_err(anyhow::Error::from)
                    })
            })
            .transpose()?
            .unwrap_or(Self {
                store_path: None,
                store_schema_path: None,
                vcs: VcsConfig::default(),
            });

        config.store_path = config.store_path.as_deref().map(expand_home);
        config.store_schema_path = config.store_schema_path.as_deref().map(expand_home);

        if let Some(schema_directory) = config
            .store_schema_path
            .as_deref()
            .and_then(|path| path.parent())
        {
            std::fs::create_dir_all(schema_directory)?;
        }

        Ok(config)
    }

    pub fn vcs_settings(&self) -> &VcsConfig {
        &self.vcs
    }

    /// Directory containing the store file, used to locate its repository.
    pub fn store_directory(&self) -> Option<PathBuf> {
        let parent = self.store_path.as_deref()?.parent()?;
        if parent.as_os_str().is_empty() {
            return Some(PathBuf::from("."));
        }

        Some(parent.to_path_buf())
    }

    pub fn allow_in_fs_scope<R: Runtime>(&self, app: &impl Manager<R>) -> anyhow::Result<()> {
        let scope = app.fs_scope();

        for path in [&self.store_path, &self.store_schema_path]
            .into_iter()
            .flatten()
        {
            scope.allow_file(path)?;
        }

        Ok(())
    }

    pub fn save(&self, app_dirs: &AppDirectories) -> anyhow::Result<()> {
        let config_file = app_dirs
            .config_file
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("could not determine config file path"))?;
        let stored = Self {
            store_path: self.store_path.as_deref().map(contract_home),
            store_schema_path: self.store_schema_path.as_deref().map(contract_home),
            vcs: self.vcs.clone(),
        };
        let content = toml::to_string_pretty(&stored)?;
        std::fs::write(config_file, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_without_vcs_section_loads_with_defaults() {
        let config: Config = toml::from_str("store_path = \"/tmp/AnimeList.yaml\"").unwrap();

        assert!(config.vcs.enabled);
        assert_eq!(config.vcs.provider, Provider::Git);
    }

    #[test]
    fn vcs_can_be_disabled() {
        let config: Config = toml::from_str("[vcs]\nenabled = false").unwrap();

        assert!(!config.vcs.enabled);
    }

    #[test]
    fn vcs_section_with_only_enabled_defaults_provider() {
        let config: Config = toml::from_str("[vcs]\nenabled = true").unwrap();

        assert!(config.vcs.enabled);
        assert_eq!(config.vcs.provider, Provider::Git);
    }

    #[test]
    fn unknown_provider_error_names_the_value() {
        let error = toml::from_str::<Config>("[vcs]\nprovider = \"svn\"")
            .err()
            .expect("unknown provider must fail")
            .to_string();

        assert!(error.contains("svn"), "{error}");
    }

    #[test]
    fn vcs_round_trips_through_toml_and_json() {
        let config: Config = toml::from_str("[vcs]\nenabled = true\nprovider = \"git\"").unwrap();

        let toml_back: Config = toml::from_str(&toml::to_string_pretty(&config).unwrap()).unwrap();
        assert_eq!(toml_back.vcs, config.vcs);

        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["vcs"]["enabled"], true);
        assert_eq!(json["vcs"]["provider"], "git");

        let json_back: Config = serde_json::from_value(json).unwrap();
        assert_eq!(json_back.vcs, config.vcs);
    }
}
