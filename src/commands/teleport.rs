use pumpkin_plugin_api::{
    Context, EventHandler, Player, Server,
    command::{Command, CommandError},
    commands::CommandHandler,
    common::Position,
    events::{EventPriority, EventRef, PlayerTeleportEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::{NamedColor, TextComponent},
};

use super::error;
use crate::state;

/// Remembers where a player was before their most recent teleport so `/back` can return them.
struct TeleportTracker;
impl EventHandler<PlayerTeleportEvent> for TeleportTracker {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerTeleportEvent>) {
        let Ok(event) = event.get() else {
            return;
        };
        // Spawn and dimension synchronization also send same-position teleports.
        if event.cancelled || event.from_position == event.to_position {
            return;
        }
        let name = event.player.get_name();
        let mut state = state();
        state.last_teleport.insert(name, event.from_position);
        state.dirty = true;
    }
}

pub(super) async fn teleport_to(player: &Player, pos: Position) -> Result<(), CommandError> {
    if !pos.0.is_finite() || !pos.1.is_finite() || !pos.2.is_finite() {
        return Err(error("Invalid saved position"));
    }
    player.teleport(pos, None, None, player.get_world()).await;
    if player.get_position() != pos {
        return Err(error("Teleport cancelled"));
    }
    Ok(())
}

struct BackCommand;
impl CommandHandler for BackCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        _args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if !sender.is_player() {
            let text = TextComponent::text("You must be a player to use /back")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        }

        let player = sender.as_player().unwrap();
        let player_name = player.get_name();
        let last_pos = state().last_teleport.get(&player_name).copied();

        let Some(pos) = last_pos else {
            let text = TextComponent::text("You have no previous position stored")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        };

        teleport_to(&player, pos).await?;
        let text = TextComponent::text("Teleported to your previous position")
            .color_named(NamedColor::Green);
        sender.send_message(text);
        Ok(1)
    }
}

pub async fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
    context.register_permission(&Permission {
        node: "vessentials:command.back".to_string(),
        description: "Permission to run /back command".to_string(),
        default: PermissionDefault::Op(PermissionLevel::Three),
        children: Vec::new(),
    })?;

    let back = Command::new(
        &["back".to_string(), "return".to_string()],
        "Teleport to position before last teleport",
    )
    .execute(BackCommand);
    context
        .register_command(back, "vessentials:command.back".into())
        .await;

    context.register_event_handler(TeleportTracker, EventPriority::Normal, false);
    Ok(())
}
