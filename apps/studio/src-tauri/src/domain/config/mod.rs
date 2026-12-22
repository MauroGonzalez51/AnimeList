// The `New` derive expands to `field: field`, which this lint flags.
#![allow(clippy::redundant_field_names)]

mod vcs;

pub use vcs::{Provider, VcsConfig};

use lombok_macros::{Getter, New};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Getter, New)]
pub struct Config {
    #[get(skip)]
    store_path: Option<PathBuf>,
    #[get(skip)]
    store_schema_path: Option<PathBuf>,
    #[serde(default)]
    #[get(pub)]
    vcs: VcsConfig,
}

impl Config {
    // Written by hand: the derived getter for an `Option` field panics on `None`.
    pub fn store_path(&self) -> Option<&PathBuf> {
        self.store_path.as_ref()
    }

    pub fn store_schema_path(&self) -> Option<&PathBuf> {
        self.store_schema_path.as_ref()
    }

    /// Directory containing the store file, used to locate its repository.
    pub fn store_directory(&self) -> Option<PathBuf> {
        let parent = self.store_path.as_deref()?.parent()?;
        if parent.as_os_str().is_empty() {
            return Some(PathBuf::from("."));
        }

        Some(parent.to_path_buf())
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
            .unwrap_err()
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
