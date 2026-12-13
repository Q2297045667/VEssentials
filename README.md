# VEssentials

VEssentials provides AFK status, flight, game mode shortcuts, homes and return teleports for Pumpkin. It uses the Rust SDK `pumpkin-plugin-api 0.3.0` for Pumpkin's Wasm plugin interface `0.2.0`.

## Build and install

```sh
rustup target add wasm32-wasip3
cargo build --locked --release
```

Copy `target/wasm32-wasip3/release/vessentials.wasm` to the server's `plugins/` directory. The plugin needs `fs.read.data` and `fs.write.data` for `plugins/data/vessentials/`. Back up that directory before upgrading.

## Commands

| Command | Default access | Behavior |
| --- | --- | --- |
| `/afk [reason]` | Everyone | Toggle your AFK status. Moving, chatting or using another command clears it. |
| `/afk <player> [reason]` | Level 3 operators for other players | Toggle one online player's status. Use `/afk @s <reason>` if your reason starts with a player's name. |
| `/fly [players]` | Level 3 operators | Toggle flight. Spectators stay in flight. |
| `/flyspeed [players] <speed>` | Level 3 operators | Set speed from 0 to 10 while flying. A single number always means your own speed. |
| `/gms`, `/gmc`, `/gmsp`, `/gma` | `minecraft:command.gamemode` | Switch to survival, creative, spectator or adventure. All accept optional targets. The aliases are `/gamemodes`, `/gamemodec`, `/gamemodesp` and `/gamemodea`. |
| `/sethome [name]`, `/home [name]`, `/delhome [name]`, `/listhomes` | Everyone | Manage your homes. An omitted name defaults to `home`. |
| `/back`, `/return` | Level 3 operators | Return to your position before the previous teleport. |

Plugin permissions use `vessentials:command.<command>` with the primary command name. Changing another player's AFK status also requires `vessentials:command.afk.others`. Game mode shortcuts use Pumpkin's existing game mode permission.

## Configuration and saved data

The plugin creates missing `config.toml` and `state.toml` files on startup. Restart the server to apply configuration edits.

```toml
[homes]
max_homes = 1

[afk]
enabled = true
tablist = "[AFK] {player}"
broadcast_afk = true
broadcast_back = true
```

Set `tablist = ""` to leave player list names untouched. The broadcast settings control entering and leaving AFK independently. The home limit must be a nonnegative integer. Updating an existing home does not take another slot.

New homes and return positions record the world name and dimension. Older coordinate-only entries still work in the player's current world. A saved destination in an unloaded world is rejected. Home edits are saved immediately. Return positions are saved on the next home edit or clean plugin shutdown.

Each TOML file has a 16 MiB limit. If either file is malformed or too large, the plugin reports the error and stops loading. Repair the file and restart the server. Existing files are preserved on load failure.
