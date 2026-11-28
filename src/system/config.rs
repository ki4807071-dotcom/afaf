use crate::ime::{InputMode, TextEncoding, TypingMethod};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

const CONFIG_FILE: &str = "config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub schema_version: u32,
    pub input_mode: InputMode,
    pub typing_method: TypingMethod,
    pub encoding: TextEncoding,
    pub click_to_type: bool,
    pub click_requires_alt: bool,
    pub smart_app_switching: bool,
    pub remember_mode_by_app: bool,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub hotkeys: HotkeyConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: 1,
            input_mode: InputMode::Vietnamese,
            typing_method: TypingMethod::Telex,
            encoding: TextEncoding::Unicode,
            click_to_type: false,
            click_requires_alt: true,
            smart_app_switching: false,
            remember_mode_by_app: false,
            start_with_windows: false,
            minimize_to_tray: true,
            hotkeys: HotkeyConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub toggle_mode: String,
    pub speech_to_text: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            toggle_mode: "Ctrl+Shift".to_owned(),
            speech_to_text: "Ctrl+Alt+V".to_owned(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("could not determine the user configuration directory")]
    ConfigDirectoryUnavailable,
    #[error("failed to access configuration at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid configuration at {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

impl Config {
    pub fn load_default() -> Result<Self, ConfigError> {
        let path = default_config_path()?;
        Self::load_from(path)
    }

    pub fn load_from(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        match std::fs::read(path) {
            Ok(contents) => serde_json::from_slice(&contents).map_err(|source| ConfigError::Json {
                path: path.to_path_buf(),
                source,
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(ConfigError::Io {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    pub fn save_default(&self) -> Result<(), ConfigError> {
        self.save_to(default_config_path()?)
    }

    pub fn save_to(&self, path: impl AsRef<Path>) -> Result<(), ConfigError> {
        let path = path.as_ref();
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
            path: parent.to_path_buf(),
            source,
        })?;

        let contents = serde_json::to_vec_pretty(self).map_err(|source| ConfigError::Json {
            path: path.to_path_buf(),
            source,
        })?;
        let mut temporary =
            tempfile::NamedTempFile::new_in(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        use std::io::Write;
        temporary
            .write_all(&contents)
            .and_then(|()| temporary.as_file().sync_all())
            .map_err(|source| ConfigError::Io {
                path: temporary.path().to_path_buf(),
                source,
            })?;
        temporary.persist(path).map_err(|error| ConfigError::Io {
            path: path.to_path_buf(),
            source: error.error,
        })?;
        Ok(())
    }
}

fn default_config_path() -> Result<PathBuf, ConfigError> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .ok_or(ConfigError::ConfigDirectoryUnavailable)?;

    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or(ConfigError::ConfigDirectoryUnavailable)?;

    Ok(base.join("VietKey AI").join(CONFIG_FILE))
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn missing_config_uses_defaults_and_round_trips() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("config.json");

        let defaults = Config::load_from(&path).expect("load defaults");
        assert_eq!(defaults.schema_version, 1);
        defaults.save_to(&path).expect("save config");

        let loaded = Config::load_from(&path).expect("reload config");
        assert_eq!(loaded.hotkeys.toggle_mode, "Ctrl+Shift");
        assert!(loaded.click_requires_alt);
    }

    #[test]
    fn malformed_config_is_reported_instead_of_silently_reset() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("config.json");
        std::fs::write(&path, b"{").expect("write malformed config");

        assert!(Config::load_from(&path).is_err());
    }
}
