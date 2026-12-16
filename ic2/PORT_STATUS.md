# IndustrialCraft 2 port status

Source: IndustrialCraft 2 v1.00 for b1.7.3 (ModLoader, Forge), `b1.7.3_files/IndustrialCraft2 v1.00.zip`. Its classes were
remapped from obfuscated beta names to MCP names with tiny-remapper and `b1.7.3_decomp/mappings/b1.7.3-client.tiny`,
then decompiled with Vineflower into `reference/src` (never committed).
Target: b1.7.3_rewrite loader API 2.5 (manifest `api = "2.5"`), one `ic2-1.00.bmod` for client and server.
Assets: `assets.toml` cuts the block, cable and item sheets of the zip in
`mods/ic2_assets/` into sprites and copies the guis and armor layers. Names ship in the port's own
`assets/ic2/lang/en_US.lang`. The zip has no sounds.
Build: `./build.sh`. Test: `../../tools/modport/test.sh deploy ports/ic2`.

## Design

- One block per IC2 metadata variant (machines, generators, storage, cables, metal blocks), named by what it is.
- Names, tags and states only, never numeric ids or metadata. Blocks are found with `world.is`, `blockIs`,
  `world.tagged` and `blockTagged`, placed with `world.place`, `setBlockState` or a `StateHandle` in world generation,
  and read with the per epoch `world.stateAt` / `ctx.stateAt` cache, so ticks and renders allocate nothing.
- Named block states replace every IC2 metadata value: machines `facing` and `active` (`TileEntityBlock`, the texture
  hooks draw IC2's per family looks from them), cable `color`, rubber wood `resin` (placed, plain, wet, dry) and
  `facing` of its hole, rubber sheet `supported`, iron fence `charge`, ITNT and nuke `lit`, dynamite `lean`,
  luminator `facing`, and the reinforced door's `half`, `open` and `facing`, listed so each state index is the
  metadata the vanilla door template reads. Vanilla blocks have no named states, so the terraformer still sets their
  `meta` state (tall grass type, ripe wheat, leaves of the log's wood type).
- Tags (`data/`): IC2 blocks and items join `c:ores/*`, `c:storage_blocks/*`, `minecraft:logs`, `leaves` and
  `saplings`. IC2's own lists are `ic2:` tags built from the seeded vanilla tags: `mineable/drill`, `laser_proof`,
  `burnable`, `meltable`, `defusable`, `dynamite_sticks`, `miner_outputs`, `terraformer_plants`, `flattenable`, item
  `reactor_components` and entity `monsters`. Scanner ore values go by `c:ores/*` tag, so other mods' ores count.
- Charge stays in item damage exactly as IC2 kept it (1 full, max-1 empty), so recipe damages carry over unchanged.
- The energy net (`energy/net.rs`) is a port of `EnergyNet`: cheapest-path discovery from each source with cable loss,
  packets split by 1/loss, shocks, cable burn-out, overload explosions. Paths are cached per source and dropped for the
  whole dimension when any IC2 energy block changes or a player places or breaks a block on or beside one. EU is
  registered as `ic2:eu` with worth 4 (2.5 EU per BuildCraft MJ); IC2 sinks take foreign energy through
  `energyDemand`/`receiveEnergy` capped at their rating, and a full one keeps its demand and wastes what an engine
  pushes, as a BuildCraft machine does, so the engine never explodes for want of a receiver (a sender with a loader kept
  buffer keeps what does not fit), and IC2 sources feed foreign sinks next to cables or generators.

## Registries

What each subsystem hands the loader, so other mods see and extend it without IC2 knowing them:

| Subsystem | Registers | Where |
|---|---|---|
| Blocks, items, tile entities, entities, screens | every block with its named states, items, tiles, the explosive and laser entities, every gui | `blocks.rs`, `items.rs`, `machines/`, `explosives.rs` |
| Tags | `c:ores/*`, `c:ingots/*`, `c:dusts/*`, `c:plates/*`, `c:circuits/*`, `c:rubbers`, `c:storage_blocks/*`, `minecraft:logs/leaves/saplings`, IC2's own block, item and entity lists | `data/`, item rows in `items.rs` |
| Crafting | all shaped and shapeless recipes; ingots, dusts, plates, circuits, rubber, redstone, glowstone, diamond, sticks and glass go in as tags | `recipes.rs` |
| Smelting and fuels | dust smelting and `mod_IC2.AddFuel` fuels; the iron furnace and generator read `machineFuel` with their own entries (lava 2000, fuel can 720000) over the furnace times | `recipes.rs`, `machines/processing.rs`, `machines/generators.rs` |
| Machine jobs | macerator, extractor and compressor jobs (tag inputs such as `c:ores/*`, `c:ingots/*`, `minecraft:coals`, `minecraft:wool`, `c:raw_materials/uranium`, EU per tick, duration), canner jobs per food (food plus N tin cans to N filled cans), electrolyzer split (EU in) and join (EU out); every tick asks `matchJob`, so another mod's jobs run in IC2's machines | `machines/processing.rs`, `machines/special.rs` |
| Machine fuels | canner fuel quality (coalfuel and biofuel cells), mass fabricator amplifier (scrap 5000), read with `machineFuel` | `machines/processing.rs`, `machines/special.rs` |
| Loot | the scrap box is a weighted chest pool `ic2:scrap_box`, one pick a box, rolled with `rollLoot` | `items.rs` |
| Pages | generator, recycler, magnetizer, tesla, mass fabricator UU and fuel can pages describe what is not a job | `machines/` |
| Energy | `ic2:eu` with worth 4, demand and receive on every sink, foreign sinks fed beside cables and generators | `energy/` |
| Item moves | induction furnace and miner store output through `insertItem` into `c:chests` and personal safes | `machines/special.rs`, `machines/mining.rs` |
| Lang | `assets/ic2/lang/en_US.lang` | `assets/` |

Not in a registry yet, and why:
- Redstone and glowstone adding a share of the canner's fuel quality, the reactor's component rules and UU-Matter's
  million EU are rules, not jobs; they describe themselves as pages.
- The pump fills buckets in a chest beside it only, as the source does; the container it holds fills through the
  loader's fluid containers. The Trade-O-Mat swaps whole, exactly equal stacks into an empty chest slot, which
  `extractMatching` (it takes from partial stacks) cannot express.

Moved onto loader systems (API 1.41 to 1.47): copper, tin and uranium as `Ore` features with summed heights, rubber
trees as the custom features `ic2:rubber_trees` (per chunk, biomes by tag) and `ic2:rubber_tree` (placed by saplings
and the terraformer through `placeFeature`), the recycler as a job taking anything off `ic2:recycler_blacklist`, the
processing machines' pace and draw from the matched job, water and lava cells as fluid containers. Ore and tree
placement now draws from the loader's per feature random, so a seed gives different spots than before.
- The IC2 energy net walks IC2's own conductors and meets other mods only through the energy capability.
- The scrap box drops and the terraformer's plant palette are IC2 data lists, registered (scrap) or placed as is.

## Loader additions (API 1.33, generic)

- `World::explosionResistance`, `World::blastBlock(pos, chance)`, `World::blockDensity(from, entity)` in
  `crates/modloader/src/blast.rs` and `b173_api/src/world/blast.rs`: mods run their own explosions the way
  `Explosion` does. Used for `ExplosionIC2`, `PointExplosion` and the mining laser.
- `minecraft:door` block template (`BlockDoor`), used by the reinforced door.
- API 1.57: `minecraft:primed_block` template and `EntityField::Fuse`, so primed ITNT and nukes fall, bounce,
  swell and flash as `EntityTNTPrimed` does with their own block. Manifest `api = "1.57"`.
- API 1.40 (Aether's): machine jobs and `matchJob`, per machine fuels and `machineFuel`, weighted loot pools.
- SDK only: `findJob` and `machineFuel` answer from a per epoch cache, and `nameWith` reads a block's name without
  copying it, so every machine tick and energy packet costs a hash lookup instead of a host round trip.
- SDK only, no API bump: `machineRecipe` / `machineRecipes` (registered machine recipes by machine, cached per
  epoch and content generation), and the loader now seeds item tags `c:ores/*`, `c:storage_blocks/*`, `c:gravels` and
  `minecraft:ice` like their block tags.
- SDK only, no API bump: `World::stateAt`, `BlockCtx::stateAt` (the per epoch `stateOf` cache at a spot), `World::clear`
  and `PropertySpec::new`.
- Fixed `itemInfo` in `tech.rs` reading the block table with item ids above 4096 (crashed the server thread).
- Kit: `MODTEST_HOME` and `MODTEST_PORT` give a parallel session its own test server; the server no longer holds the
  caller's stderr, so piped deploys return.

## Done

Verified on a test server (`tools/check_energy.sh`, `tools/check_reactor.sh`, own instance in
`target/modtest-ic2`): generator to macerator through copper cable smelts ore to dust; two uranium cells give 40 EU/t,
heat climbs 33 per cycle as IC2's formula gives, and an MFSU fills through glass fibre. No panics or errors.
Everything else is checked by build and clippy only.

| Feature | Source | Port |
|---|---|---|
| Ores, metal blocks, reinforced stone, glass and door | `BlockTex`, `BlockMetal`, `BlockTexGlass`, `BlockIC2Door`, `ItemIC2Door` | `blocks.rs` |
| Rubber trees: wood with resin holes and refill, leaves, sapling with bone meal | `BlockRubWood`, `BlockRubLeaves`, `BlockRubSapling`, `WorldGenRubTree` | `blocks.rs`, `world/tree.rs` |
| Resin puddle, rubber sheet trampoline, iron fence pole lift, mining pipe and tip | `BlockResin`, `BlockRubberSheet`, `BlockPoleFence`, `BlockMiningPipe`, `BlockMiningTip` | `blocks.rs` |
| Ore and rubber tree generation | `mod_IC2.GenerateSurface`, `WorldGenMinable` | `world/` |
| Resources, cells, cans, treetap, resin, painters, scrap box, bronze tools and armor, composite vest | `ItemIC2`, `ItemGradual`, `ItemCell`, `ItemTinCan`, `ItemTreetap`, `ItemResin`, `ItemToolPainter`, `ItemScrapbox`, `ItemIC2*`, `ItemArmorIC2` | `items.rs` |
| Batteries, charge rules of every electric item | `ItemBattery`, `ItemBatteryDischarged`, `ElectricItem`, `IChargeableItem` | `electric.rs` |
| Energy net, cables with paint and insulation, shocks, burn-out, overloads | `EnergyNet`, `TileEntityCable`, `BlockCable`, `RenderBlockCable` | `energy/` |
| BatBox, MFE, MFSU, LV/MV/HV transformers | `TileEntityElectricBlock`, `TileEntityTransformer`, `GuiElectricBlock` | `energy/storage.rs` |
| Generator, geothermal, water mill, solar panel, wind mill with drifting wind | `TileEntity*Generator`, `Gui*Generator` | `machines/generators.rs` |
| Iron and electric furnace, macerator, extractor, compressor, recycler, canning machine | `TileEntityIronFurnace`, `TileEntityElectricMachine` family, `TileEntityCanner` | `machines/processing.rs` |
| Electrolyzer, induction furnace (with this build's chest deposit), mass fabricator, magnetizer, tesla coil | `TileEntityElectrolyzer`, `TileEntityInduction`, `TileEntityMatter`, `TileEntityMagnetizer`, `TileEntityTesla` | `machines/special.rs` |
| Miner with scanners and pump link, pump with fountain and geothermal feed | `TileEntityMiner`, `TileEntityPump` | `machines/mining.rs` |
| Terraformer and its five blueprints | `TileEntityTerra`, `ItemTFBP*` | `machines/terraformer.rs` |
| Teleporter and frequency transmitter, luminator, personal safe, Trade-O-Mat | `TileEntityTeleporter`, `TileEntityLuminator`, `TileEntityPersonalChest`, `TileEntityTradeOMat` | `machines/` |
| Nuclear reactor, chambers, reactor screens for every width | `TileEntityNuclearReactor`, `BlockReactorChamber`, `GuiNuclearReactor` | `machines/reactor.rs` |
| Wrench, electric wrench, EU-reader, insulation cutter, drills, chainsaw, nano saber, scanners, mining laser | `ItemTool*`, `ItemElectricTool*`, `ItemNanoSaber`, `ItemScanner`, `ItemToolMiningLaser` | `tools.rs` |
| Industrial TNT, nuke, dynamite, sticky dynamite, Dynamite-O-Mote, laser beam | `BlockITNT`, `BlockDynamite`, `EntityIC2Explosive`, `EntityDynamite`, `ItemRemote`, `EntityMiningLaser`, `ExplosionIC2`, `PointExplosion` | `explosives.rs` |
| Rubber boots, jetpacks with hover, batpack, nano and quantum suits, suit, hover and laser keys | `ItemArmor*`, `mod_IC2.OnTickInGame` | `gear.rs`, `keys.rs` |
| All crafting, smelting and fuel recipes | `mod_IC2` | `recipes.rs` |

## Accepted differences

- IC2 sounds are played under `ic2.<name>` but the zip carries none; they are silent unless a pack adds them.
- The black painter paints nothing, as in IC2 (black is color 0, the unpainted look).
- Iron fences and mining pipes always collide as a thin pole.
- Rubber wood drops its bonus resin only when a player breaks it.
- The canner cans beta's own foods only.
- The luminator renders at normal brightness; IC2 v1.00 drew it full bright but never lit the world either.
- The reinforced door uses its own top and bottom sprites; IC2 v1.00 showed unfilled sheet slots in the world.
- Nano and quantum armor keep IC2's all-or-nothing absorption, but plain armor still counts once a hit gets through.
- Dynamite and lasers draw as flat sprites, not as crossed quads.
- Energy paths are rebuilt whenever an IC2 energy block changes or a player places or breaks a block beside one, so
  the EU-reader's totals restart then.
- Machines accept and give items through other mods' pipes by the loader's chest rule, as IC2's plain
  inventories did.
- Machine and crafting inputs take tags, so other mods' ores, ingots and circuits work in IC2 and IC2's in theirs. A
  miner find stores into a chest whenever the chest takes all of it, split over slots or not; IC2 wanted one slot.
- Tags widen IC2's vanilla lists to other mods' content: any `c:chests` takes miner, induction furnace and
  Trade-O-Mat output, any `c:glass_blocks` lets the sun reach a solar panel, any `minecraft:water` turns a water
  mill. Lasers and hot reactors burn every wood material block (IC2 listed logs, leaves, planks and wool).
- The wrench gives defused explosives back with damage 0; IC2 copied the block metadata into the item damage.
- Worlds saved before the named states (2026-11-11) show machines, cables and rubber wood in their default state
  until they change; nothing else is lost.

## Code checks

`cargo test --lib` runs 22 native unit tests (no game needed; `src/host_stub.rs` stands in for the host):
- `energy/net.rs`: path search and packet split against `EnergyNet.discover` and `emitEnergyFrom`: cable loss per
  type, the 0.1 floor, paint rules, cheapest route, storage front only, search limit, 1/loss shares.
- `machines/reactor.rs`: one cycle of `processChambers` against hand computed IC2 values: pulses, heat, coolant and
  plating spread in slot order, redstone stop, lava, ice, enrichment, parts breaking past 10000.
- `electric.rs`: `giveEnergyTo` and `getEnergyFrom` for batteries, crystals, tools, the discharged RE-Battery and the
  electric wrench.

Review fixes against the Java: stale energy paths kept after a burn-out or overload, machines clamping battery draw
(IC2 ignores the request), the wrench sometimes giving back a plain machine block (IC2 always returns the machine),
the water mill dropping a generator, cables joining the electrolyzer.

## Audit against v1.00 (2026-11-12)

All 246 crafting recipes were compared in order with `mod_IC2` by pattern, result, count and damage, and every
ingredient maps to one port item throughout. The two patterns that differ (quantum helmet, terraformer) follow the
source's unkeyed letters, which beta's crafting leaves empty. Smelting, fuels, scrap box drops, extractor and
compressor jobs and all 119 display names match. The macerator had a bronze ingot to bronze dust job v1.00 does not
have (its list names refined iron twice); removed.

## Needs a real run

- Client: machine textures and active looks, cable models and paint, every screen's gauges and slot layout (reactor
  for 3 to 9 columns), armor layers, door halves, flat entity sprites, the luminator.
- Player driven: wrench turning and dismantling, treetap, painter, cutter, scanners, mining laser modes, nano saber,
  dynamite throwing and sticking, remote, personal safe ownership, Trade-O-Mat trades, teleporter linking.
- Movement: jetpack thrust and hover, quantum run and jump, rubber and quantum boot fall absorption, nano and
  quantum hit absorption, and all of these for a second player in multiplayer.
- Server, quick console runs only: canner, induction furnace with a chest, mass fabricator with scrap, electrolyzer
  with an MFE, miner with a scanner and pump, terraformer blueprints, transformer redstone flip, cable shock and
  burn-out, overload explosions, ore and rubber tree generation in a fresh world.

## Loader API 1.48 to 1.55 (registries and data pass, 2026-11-11)

- Manifest `api = "1.52"`. Names go to SDK calls unborrowed.
- One declaration per block: every machine's tile, facing and active flag, the luminator's tile and facing, rubber
  wood resin holes, cable paint colors, the reinforced door, rubber sheet, iron fence charge and explosive states
  are declared in the block builder. EU uses the `Energy` builder.
- Per-player state lives in `EntityState`: held keys (`keys.rs`), rubber and quantum boot fall storage, quantum
  run ticker and jump charge, the EU meter's last reading, the jetpack hover mode and the mining laser mode. The
  loader keeps them through dimension changes and drops them at death, except hover and laser modes, which are
  `.kept()` so a chosen mode still survives death as it did with the id maps (kept values also save with the
  player). In the source all of these are fields of the shared item.
- `c:` ores, ingots, dusts, plates and storage blocks were already explicit. No code rolled drops.
- Not run: build and clippy only.

## Loader API 2.4 and 2.5 (2026-12-12)

- Manifest `api = "2.5"`.
- Machine gauges sync only to players with the screen open (`Reach::Screen`, `Tile::screenSynced`): processing
  machines, generators, miner and pump, the special machines, storage blocks and transformers. Facing and
  active are block states and every client tick of these tiles returns at once, so nothing the world draws reads
  their data. The reactor (smoke reads heat), the personal safe and the Trade-O-Mat stay synced to every watcher.
- Stacks keep their components: dismantling, the terraformer's blueprint eject and the reactor's ejects empty the
  slot through `takeWhole` and `dropWhole`; the Trade-O-Mat moves the payment and the chest's own goods with
  `moveStack` (IC2 copied the offer, the stacks are equal). Count and charge changes in machine slots keep the stack
  in place under the loader's same-item rule.
- The jump and forward state of a remote player comes from the loader's movement fields (`EntityField::Jumping`,
  `MoveForward`), so the client no longer sends them through `ic2:keys`. Suit, hover and laser stay IC2 keys.
- Output slots (processing `OUTPUT`, induction furnace 2 and 4, matter fabricator `OUTPUT`) refuse inserts from
  outside; IC2 fills them itself through `setTileSlot`.
- Not run: one build and `cargo test` only.

## Multiplayer client sweep (2026-12-13)

- Resin no longer reads or shortens the fall of an entity the client does not hold. The block sweep logged `no entity N` and `entity value fall_stored` every tick on a multiplayer client because resin ran `multiplyFall` before checking the entity.
- Only the server changes the world: machine facing (`setFacing`), the teleporter registry on removal, scaffold collapse under a living thing, dynamite placement and the remote, resin placement, cell filling, the wrench clearing a luminator or a defused block, and the terraformer blueprint eject. A mirroring client predicts the held stack and waits for the server's block.

## Bugs to check at the end

- Named states need a look: rubber wood resin holes on the right face, cable paint colors, machine fronts and
  active sprites after a reload, door halves and hinge side, dynamite leaning on walls.
- Client look of cables, machines, screens, armor layers, door, entities; multiplayer key and jetpack sync.

## Todo, in order

1. Client run: place and open every machine screen, check gauges and slot layouts against the IC2 guis.
2. Multiplayer: jetpack, quantum suit and laser key behaviour for a remote player.
