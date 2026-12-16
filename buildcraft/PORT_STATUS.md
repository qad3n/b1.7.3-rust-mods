# BuildCraft port status

Source: BuildCraft 2.1.1 for b1.7.3 (ModLoader and Forge): Core, Transport, Energy, Factory and Builders zips merged
into one jar, remapped to MCP names with tiny-remapper and the decomp mappings, decompiled with Vineflower into
`reference/src` (never committed). `reference/src_obf` holds the obfuscated decompile, `reference/textures` the raw
sheets.
Target: b1.7.3_rewrite loader API 2.7 (manifest `api = "2.7"`), one `buildcraft-2.1.1.bmod` for client and server.
Assets: `assets.toml` cuts the block and item sheets of the player's zips in
`mods/buildcraft_assets/`, copies the guis and engine textures, and fills the oil sprites the live effect paints over.
Names ship in the port's own `assets/buildcraft/lang/en_US.lang`.
Build: `./build.sh`. Test: `../../tools/modport/test.sh deploy ports/buildcraft --game` (the loader changed).

## Loader additions (API 1.33, generic, documented in tools/rewrite/modloader-progress.md)

Item, fluid and energy capabilities on mod tiles; an energy registry with conversion between mods' kinds; capability
query; block drops, block placing without a player, autocrafting, container items, fuel ticks, item info, item drops
with motion, item entity stack changes, entities in a box, inventory size, biome at a column; six face connection
masks for model cuboids; block item models; a stack draw op; startup material unification from `c:` tags and names;
`blockDropStack`, the single idDropped/quantityDropped stack ModLoader era machines take from a block.

## Done

| Feature | Source | Port |
|---|---|---|
| Gears, wrench | `BuildCraftCore` | `core/items.rs`; gears in `c:gears/*`, any `c:tools/wrench` item turns machines |
| Power providers, pneumatic and redstone frameworks, continuous current | `PowerProvider`, `RedstonePowerProvider`, `PneumaticPowerProvider` | `core/power.rs`, config `power.framework`, `current.continuous`; energy kind `buildcraft:mj`, worth 10 |
| Pipes: wooden, stone, cobblestone, iron, golden, diamond, obsidian | `transport/*` | `transport/`; connection rules, speeds, routing, wooden extraction with energy and switching, iron output and wrench and redstone, gold boost and powered look, diamond filters and screen, obsidian suction and collision pickup |
| Items in pipes | `TilePipe`, `EntityPassiveItem`, `RenderPipe` | `transport/travel.rs`, `pipe.rs`, `render.rs`; item packets to tracking clients, client side movement |
| Liquids in pipes | `TilePipe.moveLiquids`, `RenderPipe` | `transport/liquids.rs`, `render.rs`; one fluid per pipe |
| Engines: redstone, steam, combustion | `energy/*Engine*`, `RenderEngine`, guis | `energy/engine.rs`, `model.rs`, `mod.rs`; stages, piston stroke, explosions, fuel, oil, chaining, wrench, red dust, screens, 3d items |
| Oil, oil bucket, deposits | `BlockOil*`, `ItemBucketOil`, `OilPopulate`, `TextureOil*FX` | `energy/oil.rs`; loader fluid, desert springs and underground pools with wells and geysers, seeded per chunk by name |
| Mining well, mining pipe, frame | `factory/*` | `factory/well.rs`, `mod.rs` |
| Quarry | `TileQuarry`, `EntityMechanicalArm`, `BluePrintBuilder` | `factory/quarry.rs`; landmark or default area, frame building with stripe lasers, arm movement and digging, output to inventories, pipes or the air |
| Pump, tank | `TilePump`, `TileTank`, `RenderTank` | `factory/pump.rs`, `tank.rs`; tube, layer by layer pumping, tank columns |
| Automatic crafting table | `TileAutoWorkbench` | `factory/workbench.rs`; refill rules, crafting on extraction, nearby ingredients, containers |
| Landmarks | `TileMarker`, `BlockMarker` | `builders/marker.rs`; linking, red box, blue signals while powered, area for machines |
| Filler and its six patterns | `TileFiller`, `Filler*`, `FillerRegistry` | `builders/filler.rs`, `stairs.rs`; pattern recipes, side icons, screen |
| Template drawing table, builder, templates | `TileTemplate`, `TileBuilder`, `BluePrint`, `ItemTemplate` | `builders/blueprint.rs`; computing time, inverted masks while powered, rotations, building and clearing; blueprints shared by every save in `moddata/buildcraft/blueprints.dat`, templates named "Template #N" |
| Landmark block | `BlockMarker`, `renderMarkerWithMeta` | `builders/landmark.rs`; any full block face including ceilings, BlockMarker's selection sticks, the marker model drawn full bright |
| Crafting from the automatic table | `ContainerAutoWorkbench` | crafting result slot over the table's grid |
| Pipe routing and packets | `TilePipe.resolveDestination`, `createItemPacket` | random in single player, deterministic on servers with item packets at most once a second |
| Obsidian pipe extras | `TileEntityPickupFX`, chest minecarts | `transport/pickup.rs`, `obsidian.rs` |
| Machine glow | `BlockMachineRoot.getBlockBrightness` | quarry and mining well blocks half again as bright next to a working quarry, mining well or pump |
| Live oil textures | `TextureOilFX`, `TextureOilFlowFX` | `energy/oil_fx.rs`, painted each client tick |

## Additions beyond the original

BuildCraft plays as 2.1.1 did. These only add compatibility with other mods:

- Gears sit in `c:gears/*`, and any item in `c:tools/wrench` turns machines.
- Machines take `buildcraft:mj` (worth 10 base units) and other mods' energy that converts to it; engines power
  any mod's machine that takes a convertible kind. A machine takes from another mod's sender only what fits, so that
  sender keeps the rest; an engine still loses what a full BuildCraft machine or engine refuses, as in 2.1.1.
- A wooden pipe pays a unit of energy per item pulled from another mod's item handler, as it does for a chest. The
  auto workbench and filler (2.1.1's `ISpecialInventory`) still give for free.
- Pipes and machines reach every mod's inventories and tanks through the loader, BuildCraft's own slot rules kept
  for two and three slot inventories such as the furnace.
- A pipe carries one fluid at a time by name; 2.1.1 had only oil.
- The pump also fills other mods' fluid blocks next to it; BuildCraft's own tanks and engines still need a pipe.

## BuildCraft bugs fixed

Behaviour follows the 2.1.1 code line by line (audited 2026-11-11 against `reference/src`), except where it broke:

- `MangoPackUtils.isBlockUnbreakable` is not in the zips; it is read as `Utils.unbreakableBlock` (bedrock, lava)
  plus any block with negative hardness.
- The pump filed sideways oil under the previous block's upper layer, draining out of order; each block keeps its
  own layer.
- A wooden pipe could pick a diamond pipe's filter slots as its source and then pull nothing; pipes never count.
- The builder used up a block before trying to place it; it is used only when placed.
- A chest minecart's item could enter an obsidian pipe as an empty stack; it stays on the ground instead.
- Large oil geysers that would reach y 128 vanished through a byte cast; they stop at the top layer.
- An empty tank on top of a column stopped drains from the tanks below it.
- The quarry and filler rescanned their whole volume from the start before every dig or placement, which near
  bedrock in a 64 block area cost about 727,000 host calls per dig. They keep their place in the tile and resume,
  dig and fill order unchanged; before they report done they walk the volume once more from the start, so blocks
  that changed behind them are still found. A walk looks at no more than 1024 cells per work call and goes on next
  tick; such a call costs no energy and needs no new redstone pulse. They read a layer of cells in one host call
  (`World::blocks`) and ask block hardness once per block id, not once per cell.
- Pipe item ids restarted at 1 each session, so an item could take the place of a saved one with the same id in a
  pipe and vanish; the server gives such an item a fresh id. The obsidian pipe's list of items it dropped held
  entity ids from before a restart, which then named other items it would not pull; the list is dropped at restart.
- Engines drop their fuel when broken, as every other BuildCraft machine drops its contents.

## Audit against 2.1.1 (2026-11-11, second pass)

Checked one to one with `reference/src`: engine energy stages, piston speeds, extraction caps, fuel times (furnace
fuels, lava, oil buckets and pumped oil), redstone engine gain, explosion ranges; every PowerProvider configure and
perdition row (mining well, pump, quarry, filler, builder, wooden and obsidian pipes); pump layering and surveys;
block hardness and resistance. The port had no weapons or tools with damage to check.

Fixed:
- Engines exploded from the block center; createExplosion gets the block corner.

Still unverified: the pump's survey of a very large oil lake runs in one guest call (three host calls a block), so a
lake of tens of thousands of blocks could near the 500 ms budget; checked by code review only.

## Names, tags and states (2026-11-11, API 1.39)

The port names content instead of carrying numeric ids or metadata:

- Identity by name (`world.is`, `blockIs`), groups by tag. No private id caches: `core/ids.rs` and the item id cache
  in `core/stacks.rs` are gone. The SDK's `resolve`, `named` and `tagMembers` answer cache hits without allocating.
- Tags BuildCraft adds: `c:oil` (both oil blocks, read by the pump and oil generation), `buildcraft:pipes`,
  `buildcraft:engines`, `buildcraft:machines` (IMachine: quarry, mining well, pump) and `buildcraft:pipe_connections`
  (IPipeConnection blocks besides pipes: frame, mining pipe, engines, quarry, mining well).
- Vanilla groups use the loader's tags: `minecraft:water`, `minecraft:lava`, `minecraft:sand`, `minecraft:leaves`,
  `minecraft:logs`. Bedrock, grass, snow layers and the vanilla chest (double chest joining) stay by name, since a tag
  would widen them.
- Named states, listed in the order 2.1.1 stored them as metadata so existing worlds read the same: `facing` on the
  quarry, mining well, builder and template table (an unplaced item faces down and shows its front south), `source`
  on the wooden pipe (six faces or `none`), `output` on the iron pipe, `powered` on the golden pipe and `support` on
  the landmark. Reads go through the SDK's per epoch state cache (`stateAt`, `stateOf`), writes through
  `setBlockState`, which keeps tile entities.
- The engine heat stage travels as a named `Stage` in the view packet. Engine facing and stage stay in tile data, as
  in TileEngine.
- Steam engine recipe pages list every furnace fuel in the item catalog instead of a fixed list, so other mods' fuels
  show too.
- Wooden pipe exclusions in the config take block names, paths or `#tags`. Numeric ids no longer match.

Not converted, and why:

- `World::dropBlockItems` gets the numeric handle and metadata read back from the world, as the source drops what
  the block there was. It takes a name too since API 1.47, the port has none to give.
- Pipes and engines still load and save their whole tile data every tick, and wooden pipe exclusions read the config
  string on each check. Both predate this pass. Reading an iron or wooden pipe's state costs a block and a metadata
  host call where the port used to read only metadata. The state lookup itself is cached and allocation free.
- Oil generation places blocks by name, one name parse per block, only while a deposit generates.
- Deposit wells still look down through grass only, not `minecraft:dirt`: that tag holds dirt too and would sink
  every pool down to stone.

## What BuildCraft registers with the loader

Every subsystem goes through a loader registry, so other mods' content takes part on load without glue code:

| Subsystem | Registered through | Where |
|---|---|---|
| Blocks, items, block states | `ctx.blocks()`, `ctx.items()`, `ctx.blocks().states` | every module; states in `core/state.rs` |
| Tags | block and item specs `.tag(...)`: `c:gears/*`, `c:tools/wrench`, `c:oil`, `c:buckets/oil`, `buildcraft:pipes`, `buildcraft:engines`, `buildcraft:machines`, `buildcraft:pipe_connections` | `core/items.rs`, `energy/`, `factory/`, `transport/mod.rs` |
| Recipes | `ctx.recipes()` with tag keys: gears by tier tag, ingots, gems, cobblestone, planks, stone, obsidian, glass, redstone, sticks, chests and crafting tables by `c:` or `minecraft:` tag | `core/items.rs`, `transport/mod.rs`, `energy/mod.rs`, `factory/`, `builders/` |
| Fuel | steam engine: `machineFuel(steam_engine, stack, furnace)`, its own `ctx.machines().fuel` entries over furnace burn times; combustion engine: `ctx.machines().job` entries, read with `matchJob` for duration and `energy_out` | `energy/engine.rs` |
| Machine jobs | `buildcraft:combustion_engine`: a `c:buckets/oil` bucket giving back an empty bucket, and 1000 mB of the `c:oil` fluid tag, each 10000 ticks at 2 MJ a tick; other mods add their fuels as jobs on the same machine | `energy/engine.rs` |
| Recipe viewer pages | `ctx.machines()`: redstone engine note, steam engine pages for every catalog fuel; combustion pages come from its jobs | `energy/engine.rs` |
| Fluids | `ctx.fluids()`: oil with its still and flowing blocks and bucket, in the `c:oil` fluid tag | `energy/oil.rs` |
| Oil deposits | `ctx.dimensions().generator("minecraft:overworld")`, seeded per chunk from the feature name | `energy/oil.rs` |
| Energy | `ctx.energy()`: `buildcraft:mj`, worth 10; engines push with `sendEnergy`, machines take any convertible kind | `core/power.rs`, `energy/engine.rs` |
| Items, fluids, energy between blocks | tile capabilities (`insertItem`, `extractItem`, `fillFluid`, `drainFluid`, `energyDemand`, `receiveEnergy`) on pipes, tanks, engines and machines, and the same calls on any neighbour | `transport/`, `factory/`, `energy/`, `core/stacks.rs` |
| Screens, channels, config | `ctx.screens()`, `ctx.channels()`, `ctx.config()` | per module |
| Names | `assets/buildcraft/lang/en_US.lang`, loaded by the loader | assets |

Not registered, and why:

- 2.1.1 has no assembly table, refinery, fuel liquid, loot or achievements, so there is nothing for `ctx.loot()`,
  `ctx.achievements()` or more machine jobs.
- The steam engine has no job: a job input needs an item or a tag, and the steam engine burns any furnace fuel. It
  reads `machineFuel` instead, so other mods can still add steam fuels with `ctx.machines().fuel`.
- An engine's tile data gained the burning fuel's energy rate, so engines saved before API 1.40 start empty once.
- Quarry and filler tile data gained their search place (2026-12-12), so quarries and fillers saved before that
  start over once: a quarry sets its area again from a landmark or in front of it, a filler needs a new landmark.
- Plain vanilla inventories (no item handler) keep BuildCraft's own slot walk in `core/stacks.rs`: the loader's
  `insertItem` uses modern furnace sides (fuel from the sides), while 2.1.1 fills the fuel slot only from below and
  joins double chests its own way. Inventories with a handler, any mod's machine, go through `insertItem` and
  `extractItem`.
- The steam engine returns an empty bucket for a lava bucket by name, as TileEngine does; it does not ask the
  container item registry, since beta's lava bucket has no container item.
- Dye ingredients (ink, lapis, yellow) are damage values of `minecraft:dye`. Tags hold whole items, so they stay
  item stacks.

## Loader API 1.48 to 1.55 (registries and data pass, 2026-11-11)

- Manifest `api = "1.51"`. `Setup::build` became `Setup::provider`, since the SDK's `Build` trait covers every type.
- One declaration per block: pipes, pump, tank, quarry, mining well, auto workbench, filler, builder, template
  table and marker take their tile (`Tile::new`), facing or pipe property, state model and item model in the block
  builder. Frame, mining pipe and engine item models too. The engine tile stays registered on its own because all
  three engines share it. Oil uses the `Fluid` builder and MJ the `Energy` builder.
- The mining well's digging flag reaches clients as a synced tile attachment instead of its own channel, so a client
  that joins later sees it too.
- Kept: the engine, pump and quarry view packets and the pipe item and liquid packets carry per tick animation the
  tiles do not store, so synced tile data would resend whole states every tick.
- No per-entity maps, no code rolled drops. `c:` gears, oil and wrench tags were already explicit.
- Not run: build and clippy only.

## Loader API 2.3 to 2.6 (2026-12-12)

- Manifest `api = "2.6"`.
- Items in pipes keep their components: a travelling item's `Stored` row carries them (`#[serde(default)]`, so pipe
  data saved before reads as stacks without any). The wooden pipe pulls with `takeWhole` and `extractWhole`, pipes
  deliver with `insertWhole` or `putWhole` (joining only the same item with the same components), drop with
  `dropWhole`, and the obsidian pipe picks up through `StackRef::Item` and `StackRef::Entity`. The pipe tile answers
  `insertWhole` only, so what other mods push in keeps its components (from API 2.7 the loader lists it as an item
  handler by that method). Pipes give nothing to extractors, as in 2.1.1.
- Machine output goes to inventories and pipes as a whole stack too. Fuel, resource and grid slots that lose one
  item keep the stack in place under the loader's same-item rule.
- The quarry's frame check, its layer search and the filler's walks read blocks a layer or box at a time.
- API 2.7: delivery into a plain inventory keeps 2.1.1's face rule (a furnace takes from the top into its input and
  from the bottom into its fuel, sides take nothing, a two slot inventory takes into slot 1 from the sides) and then
  skips any slot `World::slotAccepts` refuses. Pipes no longer fill IC2 machine outputs, the template table's result
  or a furnace output, and the furnace fuel slot refuses items that are not fuel, which 2.1.1 put there.
- Not run: one build only.

## Multiplayer client sweep (2026-12-13)

- Only the server sets a placed machine's facing (`facePlacer`: mining well, builder, architect table) and a marker's support on placement. The block sweep logged `could not set facing` from a multiplayer client.
- Breaking a mining well or quarry by hand ran over the 20 ms guest budget on the client. The cost is the state texture hook (`textureFor`) that the dig overlay calls for every face every frame. Each call builds the state, crosses into the guest and asks the host for the sprite slot again. The pump uses the cached metadata hook and stays under budget. The fix needs a loader cache, see `docs/modloader-review/pass2/reports/PX5.md`.

## Bugs to check at the end

- Checked live on the test server: a redstone engine powers a wooden pipe that pulls from a chest into stone pipes
  and a second chest. That run found power loss applied before work in `Provider::update` (now `update` then
  `decay`, as PowerProvider.update calls doWork first), which starved wooden pipes, builders and fillers.
- Everything changed after that run is checked by build and clippy only.

## Todo, in order

1. Deploy with `--game` (the loader gained `blockDropStack`), then console runs of: wooden pipe to chest chains and
   double chests, iron, golden, diamond and obsidian pipes, steam and combustion engines with fuel, mining well and
   quarry output into chests and pipes, pump draining an oil pool, tank columns, auto workbench fed by a pipe,
   filler patterns, builder with a template, landmarks, oil generation in a fresh world, wrench turns of iron
   and wooden pipes and machines after the move to named states, and a world saved before it.
2. Client visual check of pipes and items in them, engines, quarry, pump tube, landmark lasers and the screens.
