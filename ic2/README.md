# IndustrialCraft 2

Port of IndustrialCraft 2 v1.00 for beta 1.7.3 to the b1.7.3_rewrite mod loader. One `.bmod` runs on the client
and the server. Needs loader API 1.33.

Original mod: IndustrialCraft 2 v1.00 from the [mod archive](https://mcarchive.net/mods/ic2) or the [IC2 wiki downloads](https://wiki.industrial-craft.net/Download).

## Assets

The textures, gui images and armor layers belong to the original authors and are not in this repository or in the `.bmod`. Put your own
`IndustrialCraft2 v1.00.zip` in the game's `mods/ic2_assets/` folder. On its next launch the client builds the mod's
art from it, following `assets.toml`. The names and screen text are the port's own and ship in
`assets/ic2/lang/en_US.lang`. The zip carries no sounds; IC2 played them from a separate resource download, so a
texture pack may add them under `assets/ic2/sounds/`.

## Build

```
./build.sh
```

## Credits

- Creator and project lead: Alblaka
- IC2 Dev Team over the years, as listed by the [FTB Wiki](https://ftb.fandom.com/wiki/IndustrialCraft_2): Player,
  RichardG, Thunderdark, alexthesax, Feanturi, Lurch1985, Drashian, Elemtalist, tahu44, GregoriusT, Aroma1997, estebes
  and Chocohead

The team's home is the [IC2 forum](https://forum.industrial-craft.net). This port is unofficial and not endorsed by them.
