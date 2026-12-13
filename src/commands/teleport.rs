use pumpkin_plugin_api::{
    Context, EventHandler, Server,
    command::{Command, CommandError},
    commands::CommandHandler,
    events::{EventData, EventPriority, PlayerTeleportEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::{NamedColor, TextComponent},
};

use crate::STATE;

/// Remembers where a player was before their most recent teleport so `/back` can return them.
struct TeleportTracker;
impl EventHandler<PlayerTeleportEvent> for TeleportTracker {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerTeleportEvent>,
    ) -> EventData<PlayerTeleportEvent> {
        STATE.with(|s| {
            s.borrow_mut()
                .last_teleport
                .insert(event.player.get_name(), event.from_position);
        });
        event
    }
}

struct BackCommand;
impl CommandHandler for BackCommand {
    fn handle(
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
        let last_pos = STATE.with(|s| s.borrow().last_teleport.get(&player.get_name()).cloned());

        let Some(pos) = last_pos else {
            let text = TextComponent::text("You have no previous position stored")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            return Err(CommandError::InvalidRequirement);
        };

        player.teleport(pos, None, None, player.get_world());
        let text = TextComponent::text("Teleported to your previous position")
            .color_named(NamedColor::Green);
        sender.send_message(text);
        Ok(1)
    }
}

pub fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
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
    context.register_command(back, "vessentials:command.back");

    context.register_event_handler(TeleportTracker, EventPriority::Normal, false)?;
    Ok(())
}
