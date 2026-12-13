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

use super::{TARGET_ARG, error, require_player, targets};

const PLAYERS_ARG: &str = "PLAYERS";
const FLIGHT_SPEED_ARG: &str = "FLIGHT_SPEED";

const MAX_SPEED: f32 = 10.0;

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
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let Arg::Num(Ok(Number::Float32(speed))) = args.get_value(FLIGHT_SPEED_ARG) else {
            return Err(error("Invalid flight speed"));
        };
        let players = match args.get_value(PLAYERS_ARG) {
            Arg::Players(players) => players,
            _ => vec![require_player(&sender, "flyspeed")?],
        };
        let mut changed = 0;
        for player in players {
            if !player.is_flying() {
                sender.send_error(TextComponent::text(&format!(
                    "{} is not flying! Please take flight to modify flight speed.",
                    player.get_name()
                )));
                continue;
            }

            player.set_fly_speed(speed / MAX_SPEED);
            player.send_system_message(
                TextComponent::text("Flight speed set!").color_named(NamedColor::Green),
                false,
            );
            changed += 1;
        }
        Ok(changed)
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
                    &ArgumentType::Float((Some(0.0), Some(MAX_SPEED))),
                )
                .execute(FlySpeedCommand),
            ),
        )
        .then(
            CommandNode::argument(
                FLIGHT_SPEED_ARG,
                &ArgumentType::Float((Some(0.0), Some(MAX_SPEED))),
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
