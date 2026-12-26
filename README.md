# b1.7.3 Rust mods

Mods ported to the b1.7.3_rewrite mod loader. Each folder is a project of its own: its own `Cargo.toml`, `mod.toml`,
sources, tools and status notes. One `.bmod` per folder runs on both the client and the server.

| Folder | Mod | Original authors | Ported from | Original |
|---|---|---|---|---|
| `aether/` | The Aether (Aether Legacy) | The Aether Team, Modding Legacy | 1.7.10 v1.1.2.5 | [Modrinth](https://modrinth.com/mod/aether/version/1.7.10-v1.1.2.5), [source](https://github.com/The-Aether-Team/The-Aether) |
| `buildcraft/` | BuildCraft (Core, Transport, Energy, Factory, Builders) | SpaceToad and the BuildCraft team | b1.7.3 2.1.1 | [archive](https://mcarchive.net/mods/buildcraft), [source](https://github.com/BuildCraft/BuildCraft) |
| `ic2/` | IndustrialCraft 2 | Alblaka and the IC2 Dev Team | b1.7.3 v1.00 | [archive](https://mcarchive.net/mods/ic2), [forum](https://forum.industrial-craft.net) |
| `spc/` | Single Player Commands (modern, minimal redesign) | simo_415 | b1.7.3 v2.11.1 | [archive](https://mcarchive.net/mods/singleplayercommands), [source](https://github.com/simo415/spc) |
| `rei/` | Roughly Enough Items (item list, recipes and cheat mode only) | shedaniel | Fabric 16.0.799 | [Modrinth](https://modrinth.com/mod/rei), [source](https://github.com/shedaniel/RoughlyEnoughItems) |
| `twilightforest/` | The Twilight Forest | Benimatic (Ben Mazur), Team Twilight | 1.7.10 2.4.3 | [CurseForge](https://www.curseforge.com/minecraft/mc-mods/the-twilight-forest), [source](https://github.com/TeamTwilight/twilightforest) |
| `wirelessredstone/` | Wireless Redstone and its five addons | ali4z, Eurymachus | beta 1.4 | [forum thread](https://www.minecraftforum.net/forums/mapping-and-modding-java-edition/minecraft-mods/1273821-1-4-7-wireless-redstone-v1-6-1), [SourceForge](https://sourceforge.net/projects/wirelessredston/) |
| `discs/` | Music Discs (the nine C418 discs of Beta 1.9) | own mod, music by C418, disc art by Mojang | | |

## Credits

The ideas, designs, art and sounds of the ported mods are the work of the authors above, and so is the code the ports
follow. Only the Rust ports are made here. They are unofficial: the original authors neither made nor endorse them, so
please report port bugs here and not to them. The `README.md` in each ported mod's folder lists its full credits. If you
worked on one of these mods and are missing or listed wrongly, open an issue and it will be fixed.

## Building a mod

Each mod has a `build.sh` that runs `cargo-b173` from the modding SDK, either from `PATH` or from the SDK vendored in
the rewrite checkout next to this one (override with `B173_SDK=<sdk dir>`):

```
aether/build.sh
```

The release build lands in `<mod>/out/<id>-<version>.bmod`, which holds only the latest build of that mod. Drop it
into the `mods/` folder of the client and the server.

`build-all.sh` in the root runs every mod's `build.sh`, each into its own `out/`:

```
./build-all.sh
```

## Assets

Mods made here commit their assets with the source.

Ported mods do not: their textures, sounds and lang files belong to the original authors and never go in a `.bmod`.
Each ported mod ships an `assets.toml` recipe instead, and its `README.md` names the download a player puts in the
game's `mods/<modid>_assets/` folder. The client converts that download once and serves it below the mod's own
assets. Text the port wrote itself, such as names a mod set in code, ships in the mod's own `lang/en_US.lang`.

Every mod uses the modern resource pack layout only: `assets/<modid>/textures/<path>.png` with one file per sprite
(an animated sprite is a strip of square frames with a `.png.mcmeta` beside it), `assets/<modid>/sounds/<path>.ogg`
(discs under `sounds/record/`) and `assets/<modid>/lang/en_US.lang`. Old grid sheets are split into sprites by
`[[slice]]` steps in the port's `assets.toml`. The loader serves each mod's `assets/` as a texture pack layer above the beta jar,
so a player's texture pack retextures a mod or replaces its sounds and lang keys at the same paths.

## Licenses

Each mod has its own `LICENSE` file. Ports follow the original mod's license, and ports of mods released without
one carry a free non-commercial use notice that leaves all rights with the original authors. See [LICENSE](LICENSE).
