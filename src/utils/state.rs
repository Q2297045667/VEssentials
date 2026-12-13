use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use pumpkin_plugin_api::common::Position;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use tracing::{info, warn};

use crate::{
    CONFIG,
    commands::afk::{AFKConfig, AFKStatus},
    commands::home::{HomesConfig, PlayerHome},
};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GlobalState {
    pub last_teleport: HashMap<String, Position>,
    pub player_homes: HashMap<String, Vec<PlayerHome>>,
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    pub dirty: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub homes: HomesConfig,
    pub afk: AFKConfig,
}

#[derive(Debug, Default)]
pub struct SessionData {
    pub afk_status: HashMap<String, AFKStatus>,
}

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

fn load_or_create<T: Default + Serialize + DeserializeOwned>(path: &Path) -> io::Result<T> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            let value = T::default();
            let text = toml::to_string_pretty(&value).map_err(io::Error::other)?;
            File::create_new(path)?.write_all(text.as_bytes())?;
            return Ok(value);
        }
        Err(err) => return Err(err),
    };
    let mut text = String::new();
    file.take(MAX_FILE_BYTES + 1).read_to_string(&mut text)?;
    if text.len() as u64 > MAX_FILE_BYTES {
        return Err(io::Error::other("file exceeds 16 MiB"));
    }
    toml::from_str(&text).map_err(io::Error::other)
}

pub fn load_data(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    let path = dir.join("state.toml");
    let mut state: GlobalState =
        load_or_create(&path).map_err(|err| format!("Cannot load state.toml: {err}"))?;
    state.path = path;
    let conf_path = dir.join("config.toml");
    if !conf_path.exists() {
        let mut conf_file = fs::File::create_new(&conf_path).unwrap();
        conf_file
            .write_all(Config::export_conf().as_bytes())
            .unwrap();
    } else {
        let mut conf_file = fs::File::open(&conf_path).unwrap();
        let mut conf = String::new();
        conf_file.read_to_string(&mut conf).unwrap();
        Config::load_conf(conf.as_str());

        Config::migrate_if_needed(&conf_path);
    }
    *crate::state() = state;
    Ok(())
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_conf(config: &str) {
        CONFIG.get_or_init(|| {
            toml::from_str(config).unwrap_or_else(|e| {
                warn!("Failed to parse config ({}), using defaults", e);
                Self::default()
            })
        });
    }

    pub fn export_conf() -> String {
        toml::to_string_pretty(crate::config()).expect("Unable to serialize config!")
    }

    pub fn migrate_if_needed(conf_path: &PathBuf) {
        let current_serialized = Self::export_conf();

        match fs::read_to_string(conf_path) {
            Ok(disk_content) => {
                if current_serialized != disk_content {
                    info!("Config schema has changed, updating config file with new structure");
                    if let Err(e) = fs::write(conf_path, current_serialized) {
                        warn!("Failed to update config file during migration: {}", e);
                    }
                }
            }
            Err(e) => {
                warn!("Failed to read config file for migration check: {}", e);
            }
        }
    }
}

impl GlobalState {
    pub fn save(&mut self) -> io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(io::Error::other)?;
        if text.len() as u64 > MAX_FILE_BYTES {
            return Err(io::Error::other("state.toml exceeds 16 MiB"));
        }
        fs::write(&self.path, text)?;
        self.dirty = false;
        Ok(())
    }
}

// Pumpkin also calls on_unload after failed initialization.
pub fn save_data() -> Result<(), String> {
    let mut state = crate::state();
    if state.dirty {
        state
            .save()
            .map_err(|err| format!("Cannot save state.toml: {err}"))?;
    }
    Ok(())
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn malformed_state_is_not_replaced_with_defaults() -> TestResult {
        let dir = tempfile::tempdir()?;
        let state = dir.path().join("state.toml");
        fs::write(&state, "[last_teleport]\nAlex = [")?;
        assert!(load_or_create::<GlobalState>(&state).is_err());
        assert_eq!(fs::read_to_string(state)?, "[last_teleport]\nAlex = [");
        Ok(())
    }
}
