use pumpkin_plugin_api::{
    Context, Server,
    command::{Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
    common::GameMode,
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::{NamedColor, TextComponent},
    world::BlockPos,
};

use super::{TARGET_ARG, targets};

const PLAYERS_ARG: &str = "PLAYERS";
const FLIGHT_SPEED_ARG: &str = "FLIGHT_SPEED";

struct FlyCommand;

impl CommandHandler for FlyCommand {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let mut changed = 0;
        for player in targets(&sender, &args, "fly")? {
            let mode = player.get_gamemode();
            if mode == GameMode::Spectator {
                sender.send_error(TextComponent::text(&format!(
                    "Cannot toggle flight for {} in spectator mode",
                    player.get_name()
                )));
                continue;
            }

            let mut abilities = player.get_abilities();
            let flying = !abilities.flying;
            abilities.flying = flying;
            abilities.allow_flying = flying || mode == GameMode::Creative;
            player.set_abilities(abilities);

            if flying {
                let mut pos = player.get_position();
                let world = player.get_world();
                let below = BlockPos {
                    x: pos.0.floor() as i32,
                    y: (pos.1 - 1.0).floor() as i32,
                    z: pos.2.floor() as i32,
                };
                if world.get_block_state(below).is_solid {
                    pos.1 += 0.5;
                    player.teleport(pos, None, None, world).await;
                }
            }
            player.send_system_message(
                TextComponent::text("Flight mode toggled!").color_named(NamedColor::Green),
                false,
            );
            changed += 1;
        }
        Ok(changed)
    }
}

struct FlySpeedCommand;
impl CommandHandler for FlySpeedCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(p) = args.get_value(PLAYERS_ARG) {
            let Arg::Num(Ok(speed)) = args.get_value(FLIGHT_SPEED_ARG) else {
                return Err(CommandError::InvalidConsumption(Some(
                    FLIGHT_SPEED_ARG.to_string(),
                )));
            };
            for player in p {
                if !player.is_flying() {
                    let text = TextComponent::text(
                        "You are not flying! Please take flight to modify flight speed.",
                    )
                    .color_named(NamedColor::Red);
                    return Err(CommandError::CommandFailed(text));
                }

                let mut abilities = player.get_abilities();
                abilities.fly_speed = match speed {
                    Number::Float64(f) => (f / 10.0) as f32,
                    Number::Float32(f) => f / 10.0,
                    Number::Int32(n) => n as f32 / 10.0,
                    Number::Int64(n) => n as f32 / 10.0,
                };
                player.set_abilities(abilities);

                let text = TextComponent::text("Flight speed set!").color_named(NamedColor::Green);
                player.send_system_message(text, false);
            }
            Ok(0)
        } else if sender.is_player() {
            let Arg::Num(Ok(speed)) = args.get_value(FLIGHT_SPEED_ARG) else {
                return Err(CommandError::InvalidConsumption(Some(
                    FLIGHT_SPEED_ARG.to_string(),
                )));
            };
            let player = sender.as_player().unwrap();
            if !player.is_flying() {
                let text = TextComponent::text(
                    "You are not flying! Please take flight to modify flight speed.",
                )
                .color_named(NamedColor::Red);
                return Err(CommandError::CommandFailed(text));
            }

            let mut abilities = player.get_abilities();
            abilities.fly_speed = match speed {
                Number::Float64(f) => (f / 10.0) as f32,
                Number::Float32(f) => f / 10.0,
                Number::Int32(n) => n as f32 / 10.0,
                Number::Int64(n) => n as f32 / 10.0,
            };
            player.set_abilities(abilities);

            let text = TextComponent::text("Flight speed set!").color_named(NamedColor::Green);
            player.send_system_message(text, false);
            Ok(0)
        } else {
            let text = TextComponent::text("Have to be player to use /flyspeed")
                .color_named(NamedColor::Red);
            Err(CommandError::CommandFailed(text))
        }
    }
}

pub async fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
    context.register_permission(&Permission {
        node: "vessentials:command.fly".into(),
        description: "Allows the player to toggle their flight mode".into(),
        default: PermissionDefault::Op(PermissionLevel::Three),
        children: Vec::new(),
    })?;
    context.register_permission(&Permission {
        node: "vessentials:command.flyspeed".into(),
        description: "Allows the player to modify their flight speed".into(),
        default: PermissionDefault::Op(PermissionLevel::Three),
        children: Vec::new(),
    })?;

    let fly_command = Command::new(&["fly".to_string()], "Toggle player flight mode")
        .then(CommandNode::argument(TARGET_ARG, &ArgumentType::Players).execute(FlyCommand))
        .execute(FlyCommand);
    let flyspeed_command = Command::new(&["flyspeed".to_string()], "Modify player flight speed")
        .then(
            CommandNode::argument(PLAYERS_ARG, &ArgumentType::Players).then(
                CommandNode::argument(
                    FLIGHT_SPEED_ARG,
                    &ArgumentType::Float((Some(0.0), Some(10.0))),
                )
                .execute(FlySpeedCommand),
            ),
        )
        .then(
            CommandNode::argument(
                FLIGHT_SPEED_ARG,
                &ArgumentType::Float((Some(0.0), Some(10.0))),
            )
            .execute(FlySpeedCommand),
        );
    context
        .register_command(fly_command, "vessentials:command.fly".into())
        .await;
    context
        .register_command(flyspeed_command, "vessentials:command.flyspeed".into())
        .await;
    Ok(())
}
