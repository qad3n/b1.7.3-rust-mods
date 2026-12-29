# Single Player Commands

The core commands of simo_415's [Single Player Commands](https://mcarchive.net/mods/singleplayercommands) (b1.7.3 v2.11.1), for b1.7.3-rust-rewrite. Client only, works in single player only.

## Install

Run `./build.sh` and drop `out/spc-<version>.bmod` into the client's `mods/` folder. No other files needed.

## Commands

Press `T` in single player to open chat.

| Command | Does |
|---|---|
| `/help` | lists the commands |
| `/give <item> [count] [damage]` | gives an item by name or id |
| `/fly` | toggles flight |
| `/god` | toggles invulnerability |
| `/heal` | full health, puts out fire |
| `/repair` | repairs the held item |
| `/clear` | empties the inventory, armor stays |
| `/time <day\|noon\|night\|midnight\|ticks>` | moves forward to that time |
| `/tp <x> <y> <z>` | teleports, `~` for relative |
| `/summon <entity> [count]` | spawns at you |
| `/locate <structure> [radius]` | finds the nearest structure, such as `dungeon` |
| `/butcher` | kills hostile mobs around you, except bosses |
| `/effect <effect> [level] [seconds]` | gives a mod's status effect, `/effect remove <effect>` takes it away |

If another mod has the same command, use `/spc:<name>`.

## Credits

The original mod, its idea and its commands are by simo_415, see the later [source](https://github.com/simo415/spc). This version is unofficial and not endorsed by them.

## License

MIT for the code in this folder, see [LICENSE](LICENSE).
