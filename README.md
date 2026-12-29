# b1.7.3 Rust mods

Minecraft mods ported to the mod loader in [b1.7.3-rust-rewrite](https://github.com/qad3n/b1.7.3-rust-rewrite). Each folder is one mod that builds to one `.bmod` for client and server.

| Folder | Mod | Original authors | Ported from | Original |
|---|---|---|---|---|
| `aether/` | The Aether (Aether Legacy) | The Aether Team, Modding Legacy | 1.7.10 v1.1.2.5 | [Modrinth](https://modrinth.com/mod/aether/version/1.7.10-v1.1.2.5), [source](https://github.com/The-Aether-Team/The-Aether) |
| `buildcraft/` | BuildCraft (Core, Transport, Energy, Factory, Builders) | SpaceToad and the BuildCraft team | b1.7.3 2.1.1 | [archive](https://mcarchive.net/mods/buildcraft), [source](https://github.com/BuildCraft/BuildCraft) |
| `ic2/` | IndustrialCraft 2 | Alblaka and the IC2 Dev Team | b1.7.3 v1.00 | [archive](https://mcarchive.net/mods/ic2), [forum](https://forum.industrial-craft.net) |
| `spc/` | Single Player Commands (core commands only) | simo_415 | b1.7.3 v2.11.1 | [archive](https://mcarchive.net/mods/singleplayercommands), [source](https://github.com/simo415/spc) |
| `rei/` | Roughly Enough Items (item list, recipes and cheat mode only) | shedaniel | Fabric 16.0.799 | [Modrinth](https://modrinth.com/mod/rei), [source](https://github.com/shedaniel/RoughlyEnoughItems) |
| `twilightforest/` | The Twilight Forest | Benimatic (Ben Mazur), Team Twilight | 1.7.10 2.4.3 | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/the-twilight-forest), [source](https://github.com/TeamTwilight/twilightforest) |
| `wirelessredstone/` | Wireless Redstone and its five addons | ali4z, Eurymachus | beta 1.4 | [forum thread](https://www.minecraftforum.net/forums/mapping-and-modding-java-edition/minecraft-mods/1273821-1-4-7-wireless-redstone-v1-6-1), [SourceForge](https://sourceforge.net/projects/wirelessredston/) |
| `discs/` | Music Discs (the nine C418 discs of Beta 1.9) | own mod, music by C418, disc art by Mojang | | |

## Install a mod

1. Build it and drop the `.bmod` into the `mods/` folder of the client and the server.
2. For a ported mod, also put the original mod's download into `mods/<modid>_assets/` on the client. The mod's `README.md` names the exact file. The client converts it once on the next start.

Step 2 is needed because the original textures, sounds and lang files belong to their authors and are not included here.

## Build

```
aether/build.sh   # one mod, into aether/out/
./build-all.sh    # all of them
```

This uses `cargo-b173` from `PATH`, or the SDK in a `b1.7.3_rewrite` checkout next to this one. Set `B173_SDK` to use another SDK folder.

## Credits

The ideas, designs, art and sounds are the work of the authors above, and so is the code the ports follow. The ports are unofficial and not endorsed by them, so report port bugs here and not to them. Each mod's `README.md` has its full credits. If you worked on one of these mods and are missing or listed wrongly, open an issue.

## Licenses

Each mod has its own `LICENSE`. Ports follow the original mod's license. Ports of mods released without one are free for non-commercial use, with all rights left to the original authors. See [LICENSE](LICENSE).
