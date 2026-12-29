# Music Discs

Adds the nine C418 discs from Beta 1.9 (11, blocks, chirp, far, mall, mellohi, stal, strad and ward) and blank discs you can burn any song to.

## Install

1. Run `./build.sh` and drop `out/discs-<version>.bmod` into the `mods/` folder of the client and the server.
2. Put the Minecraft 1.0 client jar, named `1.0.jar`, into `mods/discs_assets/` on the client. The disc icons come from it. The music is already in the game's own files.

## Getting discs

A creeper killed by a skeleton's arrow drops a random disc, 13 and cat included.

## Burning your own

1. Craft a blank disc from four coal around a flint.
2. Right click it, paste a link or type a song name, and press Burn.
3. Play the disc in any jukebox. Everyone nearby hears it in sync.

Put a burned disc back in the crafting grid to wipe it.

Songs always come from YouTube. A link from Spotify, Apple Music, SoundCloud or elsewhere is turned into the song name and searched there. The server, or your own game in single player, does the download with `yt-dlp` and fetches `yt-dlp` itself if it is not installed.

One disc burns at a time. Songs over 10 minutes or 20 MB are refused, change `burn.max_minutes` and `burn.max_megabytes` in the mod config. Burned songs are saved in the world's `media` folder.
