use pumpkin_plugin_api::{
    Context,
    command::{Command, CommandError, CommandNode},
    command_wit::Arg,
    commands::CommandHandler,
    common::NamedColor,
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::TextComponent,
};
use serde::{Deserialize, Serialize};

use crate::{CONFIG, STATE};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerHome {
    pub name: String,
    pub owner: String,
    pub location: (f64, f64, f64),
}

impl Default for PlayerHome {
    fn default() -> Self {
        Self {
            name: String::new(),
            owner: String::new(),
            location: (0.0, 0.0, 0.0),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HomesConfig {
    pub max_homes: i32,
}

impl Default for HomesConfig {
    fn default() -> Self {
        Self { max_homes: 1 }
    }
}

const HOME_NAME_ARG: &str = "HOME_NAME";

struct SetHomeCommand;
impl CommandHandler for SetHomeCommand {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if !sender.is_player() {
            let text = TextComponent::text("You must be a player to use /sethome")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        }

        let player = sender.as_player().unwrap();
        let player_name = player.get_name();
        let home_name = if let Arg::Simple(name) = args.get_value(HOME_NAME_ARG) {
            if name.is_empty() {
                "home".to_string()
            } else {
                name.clone()
            }
        } else {
            "home".to_string()
        };

        let max_homes = CONFIG.with(|c| c.borrow().homes.max_homes);

        STATE.with(|s| {
            let mut state = s.borrow_mut();
            let player_homes = state
                .player_homes
                .entry(player_name.clone())
                .or_insert_with(Vec::new);

            // Check if we're at max homes and this is a new home
            if player_homes.len() >= max_homes as usize
                && !player_homes.iter().any(|h| h.name == home_name)
            {
                let msg = format!(
                    "You have reached the maximum number of homes ({})",
                    max_homes
                );
                let text = TextComponent::text(&msg).color_named(NamedColor::Red);
                return Err(CommandError::CommandFailed(text));
            }

            let pos = player.get_position();
            let new_home = PlayerHome {
                name: home_name.clone(),
                owner: player_name.clone(),
                location: (pos.0, pos.1, pos.2),
            };

            // Update existing home or add new one
            if let Some(index) = player_homes.iter().position(|h| h.name == home_name) {
                player_homes[index] = new_home;
            } else {
                player_homes.push(new_home);
            }

            let msg = format!("Home '{}' set!", home_name);
            let text = TextComponent::text(&msg).color_named(NamedColor::Green);
            player.send_system_message(text, false);
            Ok(0)
        })
    }
}

struct DelHomeCommand;
impl CommandHandler for DelHomeCommand {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if !sender.is_player() {
            let text = TextComponent::text("You must be a player to use /delhome")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        }

        let player = sender.as_player().unwrap();
        let player_name = player.get_name();
        let home_name = if let Arg::Simple(name) = args.get_value(HOME_NAME_ARG) {
            if name.is_empty() {
                "home".to_string()
            } else {
                name.clone()
            }
        } else {
            "home".to_string()
        };

        STATE.with(|s| {
            let mut state = s.borrow_mut();
            if let Some(homes) = state.player_homes.get_mut(&player_name) {
                if let Some(index) = homes.iter().position(|h| h.name == home_name) {
                    homes.remove(index);
                    let msg = format!("Home '{}' deleted!", home_name);
                    let text = TextComponent::text(&msg).color_named(NamedColor::Green);
                    player.send_system_message(text, false);
                    Ok(0)
                } else {
                    let msg = format!("Home '{}' not found!", home_name);
                    let text = TextComponent::text(&msg).color_named(NamedColor::Red);
                    Err(CommandError::CommandFailed(text))
                }
            } else {
                let text = TextComponent::text("You have no homes!").color_named(NamedColor::Red);
                Err(CommandError::CommandFailed(text))
            }
        })
    }
}

struct ListHomesCommand;
impl CommandHandler for ListHomesCommand {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        _args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if !sender.is_player() {
            let text = TextComponent::text("You must be a player to use /listhomes")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        }

        let player = sender.as_player().unwrap();
        let player_name = player.get_name();

        STATE.with(|s| {
            let state = s.borrow();
            if let Some(homes) = state.player_homes.get(&player_name) {
                if homes.is_empty() {
                    let text =
                        TextComponent::text("You have no homes!").color_named(NamedColor::Yellow);
                    player.send_system_message(text, false);
                } else {
                    let text = TextComponent::text("Your homes:").color_named(NamedColor::Green);
                    player.send_system_message(text, false);

                    for home in homes {
                        let msg = format!(
                            "  - {} (x: {:.1}, y: {:.1}, z: {:.1})",
                            home.name, home.location.0, home.location.1, home.location.2
                        );
                        let home_text = TextComponent::text(&msg).color_named(NamedColor::Gray);
                        player.send_system_message(home_text, false);
                    }
                }
                Ok(0)
            } else {
                let text =
                    TextComponent::text("You have no homes!").color_named(NamedColor::Yellow);
                player.send_system_message(text, false);
                Ok(0)
            }
        })
    }
}

struct HomeCommand;
impl CommandHandler for HomeCommand {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if !sender.is_player() {
            let text = TextComponent::text("You must be a player to use /home")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        }

        let player = sender.as_player().unwrap();
        let player_name = player.get_name();
        let home_name = if let Arg::Simple(name) = args.get_value(HOME_NAME_ARG) {
            if name.is_empty() {
                "home".to_string()
            } else {
                name.clone()
            }
        } else {
            "home".to_string()
        };

        STATE.with(|s| {
            let state = s.borrow();
            if let Some(homes) = state.player_homes.get(&player_name) {
                if let Some(home) = homes.iter().find(|h| h.name == home_name) {
                    let world = player.get_world();
                    let pos = home.location;
                    player.teleport((pos.0, pos.1, pos.2), None, None, world);
                    let msg = format!("Teleported to home '{}'!", home_name);
                    let text = TextComponent::text(&msg).color_named(NamedColor::Green);
                    player.send_system_message(text, false);
                    Ok(0)
                } else {
                    let msg = format!("Home '{}' not found!", home_name);
                    let text = TextComponent::text(&msg).color_named(NamedColor::Red);
                    Err(CommandError::CommandFailed(text))
                }
            } else {
                let text = TextComponent::text("You have no homes!").color_named(NamedColor::Red);
                Err(CommandError::CommandFailed(text))
            }
        })
    }
}

pub fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
    context.register_permission(&Permission {
        node: "vessentials:command.sethome".into(),
        description: "Allows the player to set a home".into(),
        default: PermissionDefault::Op(PermissionLevel::Zero),
        children: Vec::new(),
    })?;
    context.register_permission(&Permission {
        node: "vessentials:command.delhome".into(),
        description: "Allows the player to delete a home".into(),
        default: PermissionDefault::Op(PermissionLevel::Zero),
        children: Vec::new(),
    })?;
    context.register_permission(&Permission {
        node: "vessentials:command.listhomes".into(),
        description: "Allows the player to list their homes".into(),
        default: PermissionDefault::Op(PermissionLevel::Zero),
        children: Vec::new(),
    })?;
    context.register_permission(&Permission {
        node: "vessentials:command.home".into(),
        description: "Allows the player to teleport to a home".into(),
        default: PermissionDefault::Op(PermissionLevel::Zero),
        children: Vec::new(),
    })?;

    // /sethome command with optional name argument
    let sethome_command = Command::new(
        &["sethome".to_string()],
        "Set a home at your current location",
    )
    .then(
        CommandNode::argument(
            HOME_NAME_ARG,
            &pumpkin_plugin_api::command_wit::ArgumentType::String(
                pumpkin_plugin_api::command_wit::StringType::SingleWord,
            ),
        )
        .execute(SetHomeCommand),
    )
    .execute(SetHomeCommand);
    context.register_command(sethome_command, "vessentials:command.sethome");

    // /delhome command with optional name argument
    let delhome_command = Command::new(&["delhome".to_string()], "Delete a home")
        .then(
            CommandNode::argument(
                HOME_NAME_ARG,
                &pumpkin_plugin_api::command_wit::ArgumentType::String(
                    pumpkin_plugin_api::command_wit::StringType::SingleWord,
                ),
            )
            .execute(DelHomeCommand),
        )
        .execute(DelHomeCommand);
    context.register_command(delhome_command, "vessentials:command.delhome");

    // /listhomes command
    let listhomes_command =
        Command::new(&["listhomes".to_string()], "List all your homes").execute(ListHomesCommand);
    context.register_command(listhomes_command, "vessentials:command.listhomes");

    // /home command with optional name argument
    let home_command = Command::new(&["home".to_string()], "Teleport to a home")
        .then(
            CommandNode::argument(
                HOME_NAME_ARG,
                &pumpkin_plugin_api::command_wit::ArgumentType::String(
                    pumpkin_plugin_api::command_wit::StringType::SingleWord,
                ),
            )
            .execute(HomeCommand),
        )
        .execute(HomeCommand);
    context.register_command(home_command, "vessentials:command.home");

    Ok(())
}
