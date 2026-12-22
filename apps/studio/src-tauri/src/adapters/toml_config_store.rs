use crate::{domain::config::Config, ports::config::ConfigStore};
use directories::{BaseDirs, ProjectDirs};
use std::path::{Path, PathBuf};

/// Stores the config as TOML in the user's config directory.
pub struct TomlConfigStore {
    config_file: Option<PathBuf>,
}

impl TomlConfigStore {
    pub fn new() -> Self {
        let config_file = ProjectDirs::from("com", "", "animelist-studio")
            .map(|dirs| dirs.config_dir().join("config.toml"));

        Self { config_file }
    }

    #[cfg(test)]
    fn with_file(config_file: PathBuf) -> Self {
        Self {
            config_file: Some(config_file),
        }
    }

    fn config_file(&self) -> anyhow::Result<&Path> {
        self.config_file
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("could not determine config file path"))
    }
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

fn map_paths(config: &Config, map: fn(&Path) -> PathBuf) -> Config {
    Config::new(
        config.store_path().map(|path| map(path)),
        config.store_schema_path().map(|path| map(path)),
        config.get_vcs().clone(),
    )
}

impl ConfigStore for TomlConfigStore {
    fn load(&self) -> anyhow::Result<Config> {
        let config_file = self.config_file()?;

        let config_directory = config_file
            .parent()
            .ok_or_else(|| anyhow::anyhow!("config file has no parent directory"))?;
        std::fs::create_dir_all(config_directory)?;

        let config = match config_file.exists() {
            true => toml::from_str::<Config>(&std::fs::read_to_string(config_file)?)?,
            false => Config::default(),
        };
        let config = map_paths(&config, expand_home);

        if let Some(schema_directory) = config.store_schema_path().and_then(|path| path.parent()) {
            std::fs::create_dir_all(schema_directory)?;
        }

        Ok(config)
    }

    fn save(&self, config: &Config) -> anyhow::Result<()> {
        let config_file = self.config_file()?;
        let content = toml::to_string_pretty(&map_paths(config, contract_home))?;
        std::fs::write(config_file, content)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::{Provider, VcsConfig};
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path =
                std::env::temp_dir().join(format!("animelist-config-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_yields_defaults() {
        let temp = TempDir::new();
        let store = TomlConfigStore::with_file(temp.0.join("nested").join("config.toml"));

        let config = store.load().unwrap();

        assert_eq!(config, Config::default());
        assert!(temp.0.join("nested").is_dir());
    }

    #[test]
    fn reads_the_existing_file_format() {
        let temp = TempDir::new();
        let file = temp.0.join("config.toml");
        let schema = temp.0.join("schema").join("schema.json");
        std::fs::write(
            &file,
            format!(
                "store_path = \"/data/AnimeList.yaml\"\nstore_schema_path = \"{}\"\n",
                schema.display()
            ),
        )
        .unwrap();
        let store = TomlConfigStore::with_file(file);

        let config = store.load().unwrap();

        assert_eq!(
            config.store_path(),
            Some(&PathBuf::from("/data/AnimeList.yaml"))
        );
        assert_eq!(config.store_schema_path(), Some(&schema));
        assert!(temp.0.join("schema").is_dir());
        assert_eq!(config.get_vcs(), &VcsConfig::default());
    }

    #[test]
    fn save_then_load_round_trips() {
        let temp = TempDir::new();
        let store = TomlConfigStore::with_file(temp.0.join("config.toml"));
        let config = Config::new(
            Some(PathBuf::from("/data/AnimeList.yaml")),
            None,
            VcsConfig {
                enabled: false,
                provider: Provider::Git,
            },
        );

        store.save(&config).unwrap();

        assert_eq!(store.load().unwrap(), config);
    }

    #[test]
    fn home_is_contracted_on_disk_and_expanded_on_load() {
        let Some(dirs) = BaseDirs::new() else { return };
        let temp = TempDir::new();
        let store = TomlConfigStore::with_file(temp.0.join("config.toml"));
        let path = dirs.home_dir().join("lists").join("AnimeList.yaml");
        let config = Config::new(Some(path), None, VcsConfig::default());

        store.save(&config).unwrap();

        let raw = std::fs::read_to_string(temp.0.join("config.toml")).unwrap();
        assert!(
            raw.contains("store_path = \"~/lists/AnimeList.yaml\""),
            "{raw}"
        );
        assert_eq!(store.load().unwrap(), config);
    }

    #[test]
    fn unknown_provider_fails_to_load() {
        let temp = TempDir::new();
        let file = temp.0.join("config.toml");
        std::fs::write(&file, "[vcs]\nprovider = \"svn\"\n").unwrap();
        let store = TomlConfigStore::with_file(file);

        let error = store.load().unwrap_err().to_string();

        assert!(error.contains("svn"), "{error}");
    }

    #[test]
    fn no_config_file_location_is_an_error() {
        let store = TomlConfigStore { config_file: None };

        assert!(store.load().is_err());
        assert!(store.save(&Config::default()).is_err());
    }
}
