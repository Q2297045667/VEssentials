use pumpkin_plugin_api::{
    Context,
    command::{Command, CommandError, CommandNode},
    command_wit::Arg,
    commands::CommandHandler,
    common::NamedColor,
    text::TextComponent,
};

const ARG_TARGET: &str = "target";

struct SurvivalCommand;
impl CommandHandler for SurvivalCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(targets) = args.get_value(ARG_TARGET) {
            for target in targets {
                if !target
                    .set_gamemode(pumpkin_plugin_api::common::GameMode::Survival)
                    .await
                {
                    let text = TextComponent::text("Error setting game mode for player ")
                        .add_child(target.get_display_name())
                        .color_named(NamedColor::Red);
                    sender.send_message(text);
                }
            }
            Ok(1)
        } else if sender.is_player() {
            if !sender
                .as_player()
                .unwrap()
                .set_gamemode(pumpkin_plugin_api::common::GameMode::Survival)
                .await
            {
                let text =
                    TextComponent::text("Error setting gamemode").color_named(NamedColor::Red);
                sender.send_message(text);
            }
            Ok(1)
        } else {
            let text = TextComponent::text("Gamemode command can only be run as a player")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            Err(CommandError::InvalidRequirement)
        }
    }
}

struct CreativeCommand;
impl CommandHandler for CreativeCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(targets) = args.get_value(ARG_TARGET) {
            for target in targets {
                if !target
                    .set_gamemode(pumpkin_plugin_api::common::GameMode::Creative)
                    .await
                {
                    let text = TextComponent::text("Error setting game mode for player ")
                        .add_child(target.get_display_name())
                        .color_named(NamedColor::Red);
                    sender.send_message(text);
                }
            }
            Ok(1)
        } else if sender.is_player() {
            if !sender
                .as_player()
                .unwrap()
                .set_gamemode(pumpkin_plugin_api::common::GameMode::Creative)
                .await
            {
                let text =
                    TextComponent::text("Error setting gamemode").color_named(NamedColor::Red);
                sender.send_message(text);
            }
            Ok(1)
        } else {
            let text = TextComponent::text("Gamemode command can only be run as a player")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            Err(CommandError::InvalidRequirement)
        }
    }
}

struct SpectatorCommand;
impl CommandHandler for SpectatorCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(targets) = args.get_value(ARG_TARGET) {
            for target in targets {
                if !target
                    .set_gamemode(pumpkin_plugin_api::common::GameMode::Spectator)
                    .await
                {
                    let text = TextComponent::text("Error setting game mode for player ")
                        .add_child(target.get_display_name())
                        .color_named(NamedColor::Red);
                    sender.send_message(text);
                }
            }
            Ok(1)
        } else if sender.is_player() {
            if !sender
                .as_player()
                .unwrap()
                .set_gamemode(pumpkin_plugin_api::common::GameMode::Spectator)
                .await
            {
                let text =
                    TextComponent::text("Error setting gamemode").color_named(NamedColor::Red);
                sender.send_message(text);
            }
            Ok(1)
        } else {
            let text = TextComponent::text("Gamemode command can only be run as a player")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            Err(CommandError::InvalidRequirement)
        }
    }
}

struct AdventureCommand;
impl CommandHandler for AdventureCommand {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(targets) = args.get_value(ARG_TARGET) {
            for target in targets {
                if !target
                    .set_gamemode(pumpkin_plugin_api::common::GameMode::Adventure)
                    .await
                {
                    let text = TextComponent::text("Error setting game mode for player ")
                        .add_child(target.get_display_name())
                        .color_named(NamedColor::Red);
                    sender.send_message(text);
                }
            }
            Ok(1)
        } else if sender.is_player() {
            if !sender
                .as_player()
                .unwrap()
                .set_gamemode(pumpkin_plugin_api::common::GameMode::Adventure)
                .await
            {
                let text =
                    TextComponent::text("Error setting gamemode").color_named(NamedColor::Red);
                sender.send_message(text);
            }
            Ok(1)
        } else {
            let text = TextComponent::text("Gamemode command can only be run as a player")
                .color_named(NamedColor::Red);
            sender.send_message(text);
            Err(CommandError::InvalidRequirement)
        }
    }
}

pub async fn register(context: &Context) -> pumpkin_plugin_api::Result<()> {
    let survival = Command::new(
        &["gms".to_string(), "gamemodes".to_string()],
        "Set gamemode to survival",
    )
    .then(
        CommandNode::argument(
            ARG_TARGET,
            &pumpkin_plugin_api::command_wit::ArgumentType::Players,
        )
        .execute(SurvivalCommand),
    )
    .execute(SurvivalCommand);

    let creative = Command::new(
        &["gmc".to_string(), "gamemodec".to_string()],
        "Set gamemode to creative",
    )
    .then(
        CommandNode::argument(
            ARG_TARGET,
            &pumpkin_plugin_api::command_wit::ArgumentType::Players,
        )
        .execute(CreativeCommand),
    )
    .execute(CreativeCommand);

    let spectator = Command::new(
        &["gmsp".to_string(), "gamemodesp".to_string()],
        "Set gamemode to spectator",
    )
    .then(
        CommandNode::argument(
            ARG_TARGET,
            &pumpkin_plugin_api::command_wit::ArgumentType::Players,
        )
        .execute(SpectatorCommand),
    )
    .execute(SpectatorCommand);

    let adventure = Command::new(
        &["gma".to_string(), "gamemodea".to_string()],
        "Set gamemode to adventure",
    )
    .then(
        CommandNode::argument(
            ARG_TARGET,
            &pumpkin_plugin_api::command_wit::ArgumentType::Players,
        )
        .execute(AdventureCommand),
    )
    .execute(AdventureCommand);

    context
        .register_command(survival, "minecraft:command.gamemode".into())
        .await;
    context
        .register_command(creative, "minecraft:command.gamemode".into())
        .await;
    context
        .register_command(spectator, "minecraft:command.gamemode".into())
        .await;
    context
        .register_command(adventure, "minecraft:command.gamemode".into())
        .await;

    Ok(())
}
