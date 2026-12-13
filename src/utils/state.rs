use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::PathBuf,
    str::FromStr,
};

use pumpkin_plugin_api::{Context, common::Position};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

use crate::{
    CONFIG, STATE,
    commands::afk::{AFKConfig, AFKStatus},
    commands::home::{HomesConfig, PlayerHome},
};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GlobalState {
    pub last_teleport: HashMap<String, Position>,
    pub player_homes: HashMap<String, Vec<PlayerHome>>,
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

pub fn load_data(context: &Context) {
    let plugin_dir = context.get_data_folder();
    let mut state_path = PathBuf::from_str(&plugin_dir).unwrap();
    state_path.push("state.toml");
    let mut conf_path = PathBuf::from_str(&plugin_dir).unwrap();
    conf_path.push("config.toml");

    if !state_path.exists() {
        let mut state_file = fs::File::create_new(&state_path).unwrap();
        state_file
            .write_all(GlobalState::export_state().as_bytes())
            .unwrap();
    } else {
        let mut state_file = fs::File::open(&state_path).unwrap();
        let mut state = String::new();
        state_file.read_to_string(&mut state).unwrap();
        GlobalState::load_state(state.as_str());

        GlobalState::migrate_if_needed(&state_path);
    }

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
}

pub fn save_data(context: &Context) -> pumpkin_plugin_api::Result<()> {
    let plugin_dir = context.get_data_folder();
    let mut state_path = PathBuf::from_str(&plugin_dir).unwrap();
    state_path.push("state.toml");

    if let Err(e) = fs::write(state_path, GlobalState::export_state()) {
        error!("Failed to save state: {}", e);
    }
    Ok(())
}

impl SessionData {
    pub fn new() -> Self {
        Self::default()
    }
}

impl GlobalState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_state(str: &str) {
        STATE.with(|s| {
            let mut state = s.borrow_mut();
            *state = toml::from_str(str).unwrap_or_else(|e| {
                warn!("Failed to parse state ({}), using defaults", e);
                Self::default()
            });
        })
    }

    pub fn export_state() -> String {
        STATE.with(|s| toml::to_string_pretty(s).expect("Unable to serialize state!"))
    }

    pub fn migrate_if_needed(state_path: &PathBuf) {
        let current_serialized = Self::export_state();

        match fs::read_to_string(state_path) {
            Ok(disk_content) => {
                if current_serialized != disk_content {
                    info!("State schema has changed, updating state file with new structure");
                    if let Err(e) = fs::write(state_path, current_serialized) {
                        warn!("Failed to update state file during migration: {}", e);
                    }
                }
            }
            Err(e) => {
                warn!("Failed to read state file for migration check: {}", e);
            }
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_conf(config: &str) {
        CONFIG.with(|s| {
            let mut state = s.borrow_mut();
            *state = toml::from_str(config).unwrap_or_else(|e| {
                warn!("Failed to parse config ({}), using defaults", e);
                Self::default()
            });
        })
    }

    pub fn export_conf() -> String {
        CONFIG.with(|s| toml::to_string_pretty(s).expect("Unable to serialize config!"))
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
