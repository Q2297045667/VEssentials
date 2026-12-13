use std::time::{SystemTime, UNIX_EPOCH};

use pumpkin_plugin_api::{
    Context, Server,
    command::{Command, CommandError, CommandNode},
    command_wit::Arg,
    commands::CommandHandler,
    common::NamedColor,
    events::{
        EventData, EventHandler, EventPriority, PlayerChatEvent, PlayerCommandSendEvent,
        PlayerJoinEvent, PlayerMoveEvent,
    },
    permission::{Permission, PermissionDefault, PermissionLevel},
    player::Player,
    text::TextComponent,
};
use serde::{Deserialize, Serialize};

use crate::{CONFIG, SESSION};

#[derive(Debug)]
pub struct AFKStatus {
    pub is_afk: bool,
    pub afk_since: u64,
    pub reason: String,
    pub original_name: Option<TextComponent>,
}

impl Default for AFKStatus {
    fn default() -> Self {
        Self {
            is_afk: false,
            afk_since: 0,
            reason: "".to_string(),
            original_name: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AFKConfig {
    pub enabled: bool,
    pub tablist: String,
    pub broadcast_afk: bool,
    pub broadcast_back: bool,
}

impl Default for AFKConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            tablist: "[AFK] {player}".to_string(),
            broadcast_afk: true,
            broadcast_back: true,
        }
    }
}

const PLAYER_ARG: &str = "PLAYER";
const REASON_ARG: &str = "REASON";

struct AFKCommand;
impl CommandHandler for AFKCommand {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let config = CONFIG.with(|c| c.borrow().afk.clone());

        if !config.enabled {
            let text =
                TextComponent::text("AFK is disabled on this server").color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        }

        let tablist_name;
        let mut display_name;
        let name_comp;
        let player_name = if let Arg::Players(players) = args.get_value(PLAYER_ARG) {
            if players.is_empty() {
                if !sender.is_player() {
                    let text =
                        TextComponent::text("You must be a player to use /afk without a target")
                            .color_named(NamedColor::Red);
                    sender.send_message(text);
                    return Err(CommandError::InvalidRequirement);
                }
                let p = sender.as_player().unwrap();
                tablist_name = p.get_tab_list_name();
                display_name = p.get_display_name();
                name_comp = p.get_tab_list_name().unwrap_or(p.get_display_name());
                p.get_name()
            } else {
                tablist_name = players[0].get_tab_list_name();
                display_name = players[0].get_display_name();
                name_comp = players[0]
                    .get_tab_list_name()
                    .unwrap_or(players[0].get_display_name());
                players[0].get_name()
            }
        } else if sender.is_player() {
            let p = sender.as_player().unwrap();
            tablist_name = p.get_tab_list_name();
            display_name = p.get_display_name();
            name_comp = p.get_tab_list_name().unwrap_or(p.get_display_name());
            p.get_name()
        } else {
            let text = TextComponent::text("You must be a player to use /afk")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        };

        let reason = if let Arg::Simple(reason) = args.get_value(REASON_ARG) {
            reason.clone()
        } else {
            "".to_string()
        };

        let is_currently_afk = SESSION.with(|s| {
            s.borrow()
                .afk_status
                .get(&player_name)
                .map(|status| status.is_afk)
                .unwrap_or(false)
        });

        if is_currently_afk {
            let mut original_name = None;
            SESSION.with(|s| {
                let mut session = s.borrow_mut();
                if let Some(afk_status) = session.afk_status.get_mut(&player_name) {
                    original_name = afk_status.original_name.take();
                    afk_status.is_afk = false;
                    afk_status.afk_since = 0;
                    afk_status.reason = "".to_string();
                    afk_status.original_name = None;
                }
            });

            if !config.tablist.is_empty() {
                if let Arg::Players(players) = args.get_value(PLAYER_ARG) {
                    if !players.is_empty() {
                        players[0].set_tab_list_name(original_name);
                    } else if let Some(player) = sender.as_player() {
                        player.set_tab_list_name(original_name);
                    }
                } else if let Some(player) = sender.as_player() {
                    player.set_tab_list_name(original_name);
                }
            }

            display_name = display_name
                .add_child(TextComponent::text(" is no longer afk"))
                .color_named(NamedColor::Yellow);
            if config.broadcast_afk {
                sender
                    .as_player()
                    .unwrap()
                    .get_world()
                    .broadcast_system_message(display_name, false);
            } else {
                sender.send_message(display_name);
            }
            Ok(0)
        } else {
            let reason_clone = reason.clone();
            SESSION.with(|s| {
                let mut session = s.borrow_mut();
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();

                let afk_status = session
                    .afk_status
                    .entry(player_name.to_string())
                    .or_insert_with(AFKStatus::default);
                afk_status.is_afk = true;
                afk_status.afk_since = now;
                afk_status.reason = reason_clone;
                afk_status.original_name = tablist_name;
            });

            if !config.tablist.is_empty() {
                let tab_text;
                if let Some(index) = config.tablist.find("{player}") {
                    if index > 0 {
                        let (prefix, rest) = config.tablist.split_at(index);
                        tab_text = TextComponent::text(prefix)
                            .add_child(name_comp)
                            .add_text(rest.strip_prefix("{player}").unwrap_or(""));
                    } else {
                        tab_text = name_comp
                            .add_text(config.tablist.strip_prefix("{player}").unwrap_or(""));
                    }
                } else {
                    tab_text = TextComponent::text(&config.tablist);
                };

                if let Arg::Players(players) = args.get_value(PLAYER_ARG) {
                    if !players.is_empty() {
                        players[0].set_tab_list_name(Some(tab_text));
                    } else if let Some(player) = sender.as_player() {
                        player.set_tab_list_name(Some(tab_text));
                    }
                } else if let Some(player) = sender.as_player() {
                    player.set_tab_list_name(Some(tab_text));
                }
            }

            let msg = if !reason.is_empty() {
                format!(" is now AFK: {}", reason)
            } else {
                " is now AFK".to_string()
            };
            display_name = display_name
                .add_child(TextComponent::text(&msg))
                .color_named(NamedColor::Yellow);
            if config.broadcast_afk {
                sender
                    .as_player()
                    .unwrap()
                    .get_world()
                    .broadcast_system_message(display_name, false);
            } else {
                sender.send_message(display_name);
            }
            Ok(0)
        }
    }
}

pub fn set_player_not_afk(player: &Player, quiet: bool) {
    let config = CONFIG.with(|c| c.borrow().afk.clone());

    SESSION.with(|s| {
        let mut session = s.borrow_mut();
        if let Some(afk_status) = session.afk_status.get_mut(&player.get_name())
            && afk_status.is_afk
        {
            if !config.tablist.is_empty() {
                player.set_tab_list_name(None);
            }
            afk_status.is_afk = false;
            afk_status.afk_since = 0;
            afk_status.reason = "".to_string();
            afk_status.original_name = None;

            if !config.tablist.is_empty() {
                player.set_tab_list_name(None);
            }

            if !quiet {
                let text = player
                    .get_display_name()
                    .add_text(" is no longer AFK")
                    .color_named(NamedColor::Yellow);
                if config.broadcast_afk {
                    player.get_world().broadcast_system_message(text, false);
                } else {
                    player.send_system_message(text, false);
                }
            }
        }
    });
}

struct PlayerMoveEventHandler;
impl EventHandler<PlayerMoveEvent> for PlayerMoveEventHandler {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerMoveEvent>,
    ) -> EventData<PlayerMoveEvent> {
        let delta = (
            event.from_position.0 - event.to_position.0,
            event.from_position.1 - event.to_position.1,
            event.from_position.2 - event.to_position.2,
        );
        if delta.0 != 0.0 || delta.1 != 0.0 || delta.2 != 0.0 {
            set_player_not_afk(&event.player, false);
        }
        event
    }
}

struct PlayerChatEventHandler;
impl EventHandler<PlayerChatEvent> for PlayerChatEventHandler {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerChatEvent>,
    ) -> EventData<PlayerChatEvent> {
        set_player_not_afk(&event.player, false);
        event
            .player
            .set_tab_list_name(Some(TextComponent::text(event.message.as_str())));
        event
    }
}

struct PlayerCommandSendEventHandler;
impl EventHandler<PlayerCommandSendEvent> for PlayerCommandSendEventHandler {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerCommandSendEvent>,
    ) -> EventData<PlayerCommandSendEvent> {
        if event.command == "afk" {
            return event;
        }
        set_player_not_afk(&event.player, false);
        event
    }
}

struct PlayerJoinEventHandler;
impl EventHandler<PlayerJoinEvent> for PlayerJoinEventHandler {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerJoinEvent>,
    ) -> EventData<PlayerJoinEvent> {
        set_player_not_afk(&event.player, true);
        event
    }
}

pub fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
    let config = CONFIG.with(|c| c.borrow().afk.clone());

    if !config.enabled {
        return Ok(());
    }

    context.register_permission(&Permission {
        node: "vessentials:command.afk".into(),
        description: "Allows the player to toggle their AFK status".into(),
        default: PermissionDefault::Op(PermissionLevel::Zero),
        children: Vec::new(),
    })?;

    let afk_command = Command::new(&["afk".to_string()], "Toggle AFK status")
        .then(
            CommandNode::argument(
                PLAYER_ARG,
                &pumpkin_plugin_api::command_wit::ArgumentType::Players,
            )
            .then(
                CommandNode::argument(
                    REASON_ARG,
                    &pumpkin_plugin_api::command_wit::ArgumentType::String(
                        pumpkin_plugin_api::command_wit::StringType::SingleWord,
                    ),
                )
                .execute(AFKCommand),
            )
            .execute(AFKCommand),
        )
        .then(
            CommandNode::argument(
                REASON_ARG,
                &pumpkin_plugin_api::command_wit::ArgumentType::String(
                    pumpkin_plugin_api::command_wit::StringType::SingleWord,
                ),
            )
            .execute(AFKCommand),
        )
        .execute(AFKCommand);

    context.register_command(afk_command, "vessentials:command.afk");

    context.register_event_handler(PlayerMoveEventHandler, EventPriority::Normal, false)?;
    context.register_event_handler(PlayerChatEventHandler, EventPriority::Normal, false)?;
    context.register_event_handler(PlayerCommandSendEventHandler, EventPriority::Normal, false)?;
    context.register_event_handler(PlayerJoinEventHandler, EventPriority::Normal, false)?;

    Ok(())
}
