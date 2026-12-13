use std::time::{SystemTime, UNIX_EPOCH};

use pumpkin_plugin_api::{
    Context, Player, Server, TextComponent,
    command::{Arg, Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    common::NamedColor,
    events::{
        EventHandler, EventPriority, EventRef, PlayerChatEvent, PlayerCommandPreprocessEvent,
        PlayerJoinEvent, PlayerMoveEvent,
    },
    permission::{Permission, PermissionDefault, PermissionLevel},
};
use serde::{Deserialize, Serialize};

use super::error;
use crate::{config, session};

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
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let caller = sender.as_player();
        let target = match args.get_value(PLAYER_ARG) {
            Arg::Players(players) => players.into_iter().next(),
            _ => None,
        };
        let player = target
            .or(caller)
            .ok_or_else(|| error("Specify an online player to use /afk from the console"))?;
        let reason = match args.get_value(REASON_ARG) {
            Arg::Simple(text) => text,
            _ => String::new(),
        };
        let config = &config().afk;
        let name = player.get_name();
        let status = session().afk_status.remove(&name);
        if let Some(status) = status.filter(|status| status.is_afk) {
            if !config.tablist.is_empty() {
                player.set_tab_list_name(status.original_name);
            }
            notify(
                &player,
                Some(&sender),
                config.broadcast_back,
                " is no longer AFK",
            );
            return Ok(1);
        }

        let original_name = if config.tablist.is_empty() {
            None
        } else {
            let original = player.get_tab_list_name();
            let tab_name = match config.tablist.split_once("{player}") {
                Some((prefix, suffix)) => {
                    let name = player
                        .get_tab_list_name()
                        .unwrap_or_else(|| player.get_display_name());
                    TextComponent::text(prefix).add_child(name).add_text(suffix)
                }
                None => TextComponent::text(&config.tablist),
            };
            player.set_tab_list_name(Some(tab_name));
            original
        };
        let afk_since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        session().afk_status.insert(
            name,
            AFKStatus {
                original_name,
                is_afk: true,
                afk_since,
                reason: reason.clone(),
            },
        );

        let suffix = if reason.is_empty() {
            " is now AFK".to_string()
        } else {
            format!(" is now AFK: {reason}")
        };
        notify(&player, Some(&sender), config.broadcast_afk, &suffix);
        Ok(1)
    }
}

fn notify(player: &Player, sender: Option<&CommandSender>, broadcast: bool, suffix: &str) {
    let message = || {
        player
            .get_display_name()
            .add_text(suffix)
            .color_named(NamedColor::Yellow)
    };
    if broadcast {
        player
            .get_world()
            .broadcast_system_message(message(), false);
    } else {
        player.send_system_message(message(), false);
    }
    if let Some(sender) = sender
        && (!sender.is_player() || (!broadcast && sender.get_name() != player.get_name()))
    {
        sender.send_message(message());
    }
}

pub fn set_player_not_afk(player: &Player, quiet: bool) {
    let config = &config().afk;

    {
        let mut session = session();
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
                if config.broadcast_back {
                    player.get_world().broadcast_system_message(text, false);
                } else {
                    player.send_system_message(text, false);
                }
            }
        }
    }
}

struct PlayerMoveEventHandler;
impl EventHandler<PlayerMoveEvent> for PlayerMoveEventHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerMoveEvent>) {
        let Ok(event) = event.get() else {
            return;
        };
        let delta = (
            event.from_position.0 - event.to_position.0,
            event.from_position.1 - event.to_position.1,
            event.from_position.2 - event.to_position.2,
        );
        if delta.0 != 0.0 || delta.1 != 0.0 || delta.2 != 0.0 {
            set_player_not_afk(&event.player, false);
        }
    }
}

struct PlayerChatEventHandler;
impl EventHandler<PlayerChatEvent> for PlayerChatEventHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(event) = event.get() else {
            return;
        };
        set_player_not_afk(&event.player, false);
    }
}

struct PlayerCommandPreprocessEventHandler;
impl EventHandler<PlayerCommandPreprocessEvent> for PlayerCommandPreprocessEventHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerCommandPreprocessEvent>) {
        let Ok(event) = event.get() else {
            return;
        };
        if event
            .command
            .trim_start_matches('/')
            .split_whitespace()
            .next()
            != Some("afk")
        {
            set_player_not_afk(&event.player, false);
        }
    }
}

struct PlayerJoinEventHandler;
impl EventHandler<PlayerJoinEvent> for PlayerJoinEventHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(event) = event.get() else {
            return;
        };
        set_player_not_afk(&event.player, true);
    }
}

pub async fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
    let config = &config().afk;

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

    context
        .register_command(afk_command, "vessentials:command.afk".into())
        .await;

    context.register_event_handler(PlayerMoveEventHandler, EventPriority::Normal, false);
    context.register_event_handler(PlayerChatEventHandler, EventPriority::Normal, false);
    context.register_event_handler(
        PlayerCommandPreprocessEventHandler,
        EventPriority::Normal,
        false,
    );
    context.register_event_handler(PlayerJoinEventHandler, EventPriority::Normal, false);

    Ok(())
}
