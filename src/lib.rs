use std::cell::RefCell;

use pumpkin_plugin_api::{Context, Plugin, PluginMetadata};
use tracing::*;

use crate::{
    commands::{afk, fly, gamemode, home, teleport},
    utils::state::{Config, GlobalState, SessionData, load_data, save_data},
};

pub mod commands;
pub mod utils;

thread_local! {
    pub static STATE: RefCell<GlobalState> = RefCell::new(GlobalState::new());
    pub static CONFIG: RefCell<Config> = RefCell::new(Config::new());
    pub static SESSION: RefCell<SessionData> = RefCell::new(SessionData::new());
}

struct VEssentials;
impl Plugin for VEssentials {
    fn new() -> Self {
        VEssentials
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "vessentials".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["vyPal".into()],
            description: "vyPal's Essentials".into(),
            dependencies: vec![],
            permissions: vec!["fs.read.data".into(), "fs.write.data".into()],
        }
    }

    fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        load_data(&context);
        afk::register(&context)?;
        fly::register(&context)?;
        gamemode::register(&context)?;
        teleport::register(&context)?;
        home::register(&context)?;
        info!("Commands registered!");
        Ok(())
    }

    fn on_unload(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        save_data(&context)?;
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(VEssentials);
