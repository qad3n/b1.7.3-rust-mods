# Music Discs port status

Our own mod for the b1.7.3_rewrite loader, not a port of a Java mod. It adds the nine C418 discs from Beta 1.9
Prerelease 2 and blank discs that burn a song from a link. One `discs-<version>.bmod` for client and server, loader
API 2.3 (media and clipboard from 2.1, stack aware names from 2.3).
Assets: `assets.toml` cuts the nine disc icons from the player's Minecraft 1.0 jar in `mods/discs_assets/`. The music
is beta's own `resources/streaming`. The blank and burned disc sprites and the lang file are the mod's own.
Build: `./build.sh`. Test: `../../tools/modport/test.sh deploy ports/discs`, then the steps below.

## Status

- Records: the nine discs register as vanilla records (`ItemSpecBuilder::record`), tagged `c:music_discs`, and play
  with "Now playing: C418 - <name>". A creeper killed by a skeleton's arrow drops one of all eleven (`lib.rs`).
- Blank discs (`blank.rs`): crafted from four coal around a flint. Right click opens the burn screen. The server imports
  the song with the loader media API, then turns the first blank disc in the inventory into a burned disc with the
  `discs:song` component (hash, title, length). Only one burn runs at a time. The limits are set in the config.
- Burned discs: they go into an empty jukebox with their component (`insertHeld`). Every tracking player streams the
  song from the same moment, and the loader shows its title as the now playing line. Ejecting stops it. A burned disc
  in the crafting grid wipes back to blank.
- Look: a new burned disc takes damage 1 to 9, picked from its song hash, and `icon` draws that record's sprite, so it
  looks like a crafted record. Discs burned before this keep damage 0 and the burned disc sprite. They still play,
  eject and wipe. The wipe recipe takes any damage.
- Name: a burned disc shows its song title as its name in the hotbar and the tooltip. `ItemBehavior::name` reads the
  `discs:song` component through `StackRef::Hooked`. The component is registered as synced, so a multiplayer client
  names the disc too. A disc without a title keeps the item name. The damage 1 to 9 look is unchanged.

## Open items

- D4 (loader): song import has no timeout, cancel or progress, so a stalled yt-dlp keeps the burn running.
- D6 (loader): a burn link can reach private addresses through a name that resolves to them.
- D8, D9 and E8 (loader): client download state lasts the whole process. Two burned disc jukeboxes that start while a
  client still downloads leave only the last one playing for that client.
- Fixed in the loader (pass 2): D1 (Cancel and Burn closed the screen inside its callback and trapped the mod) and C4
  (on a server every click on a burned disc was rejected).
- The disc burns the first blank in the inventory when the import ends, not the one that was right clicked.
