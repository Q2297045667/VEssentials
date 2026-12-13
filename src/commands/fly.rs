use pumpkin_plugin_api::{
    Context,
    command::{Command, CommandError, CommandNode},
    command_wit::{Arg, ArgumentType, Number},
    commands::CommandHandler,
    common::NamedColor,
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::TextComponent,
    world::BlockPos,
};

const PLAYERS_ARG: &str = "PLAYERS";
const FLIGHT_SPEED_ARG: &str = "FLIGHT_SPEED";

struct FlyCommand;
impl CommandHandler for FlyCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(p) = args.get_value(PLAYERS_ARG) {
            for player in p {
                let is_flying = !player.is_flying();
                player.set_flying(is_flying);
                let mut pos = player.get_position();
                let world = player.get_world();
                if is_flying
                    && world
                        .get_block_state(BlockPos {
                            x: pos.0.floor() as i32,
                            y: (pos.1 - 1.0) as i32,
                            z: pos.2.floor() as i32,
                        })
                        .is_solid
                {
                    pos.1 += 0.5;
                    player.teleport(pos, None, None, player.get_world()).await;
                }
                let text = TextComponent::text("Flight mode toggled!");
                text.color_named(NamedColor::Green);
            }
            Ok(0)
        } else if sender.is_player() {
            let player = sender.as_player().unwrap();
            let is_flying = !player.is_flying();
            player.set_flying(is_flying);
            let mut pos = player.get_position();
            let world = player.get_world();
            if is_flying
                && world
                    .get_block_state(BlockPos {
                        x: pos.0.floor() as i32,
                        y: (pos.1 - 1.0) as i32,
                        z: pos.2.floor() as i32,
                    })
                    .is_solid
            {
                pos.1 += 0.5;
                player.teleport(pos, None, None, player.get_world()).await;
            }
            let text = TextComponent::text("Flight mode toggled!").color_named(NamedColor::Green);
            player.send_system_message(text, false);
            Ok(0)
        } else {
            let text =
                TextComponent::text("Have to be player to use /fly").color_named(NamedColor::Red);
            sender.send_message(text);
            Err(CommandError::InvalidRequirement)
        }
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
        .then(CommandNode::argument(PLAYERS_ARG, &ArgumentType::Players).execute(FlyCommand))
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
