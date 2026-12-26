# The Aether

Port of Aether Legacy 1.7.10 v1.1.2.5 to the b1.7.3_rewrite mod loader. One `.bmod` runs on the client and the
server.

Original mod: [Aether Legacy 1.7.10 v1.1.2.5](https://modrinth.com/mod/aether/version/1.7.10-v1.1.2.5), also on [CurseForge](https://www.curseforge.com/minecraft/mc-mods/aether).

## Assets

The textures, sounds and lang files are All Rights Reserved by the original authors and are not in this repository or in the `.bmod`. Put your own
`aether-1.7.10-v1.1.2.5.jar` in the game's `mods/aether_assets/` folder. On its next launch the client builds the
mod's art from it, following `assets.toml`.

## Building

```
./build.sh
```

The release build lands in `out/aether-<version>.bmod`. Drop it into the `mods/` folder of the client and the server.

## Credits

From the original mod's own credits:

- Original Aether mod: the Aether Collaboration Team (Kingbdogz, Shockah, Kodaichi, Flan and 303)
- First ports to newer versions: Modding Legacy (115kino, KingPhygieBoo and Lachney)
- Aether Legacy 1.7.10: bconlon, Oscar Payn, Hugo Payn and JellySquid
- Inventory texture: InsomniaKitten

The Aether Team maintains the mod today, see its [source](https://github.com/The-Aether-Team/The-Aether) and
[contributor list](https://github.com/The-Aether-Team/The-Aether/blob/1.21.1-develop/docs/CREDITS.txt). This port is unofficial and not endorsed by them.

## License

Code is LGPL-3.0 like the original mod. Assets stay with their authors.
