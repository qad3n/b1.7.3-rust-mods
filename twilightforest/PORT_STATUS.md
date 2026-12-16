# The Twilight Forest port status

Source: TwilightForest-2.4.3.jar for 1.7.10 (`reference/src`, Vineflower decompile, SRG names, never committed).
Target: b1.7.3_rewrite mod loader, one `twilightforest-<version>.bmod` for client and server.
Assets: never committed, `assets.toml` builds them from the player's jar in `mods/twilightforest_assets/`.

## Build and test

```bash
../../tools/modport/test.sh deploy ports/twilightforest
../../tools/modport/test.sh errors
../../tools/modport/modtest.sh cmd loader map <dim> 0 0 8 tf.png
```

## Port decisions

- Every block variant that has its own item is its own block (loader block items place meta 0). In-world state
  (device activity, jet phases, facing, axes, leaf decay) uses named states.
- Blocks, items and groups are named, never numbered (loader api 1.39). Code asks `world.is`, `blockIs`,
  `blockTagged`, `ItemRef::tagged` and reads properties through the SDK's `World::stateAt`, `BlockCtx::stateAt`
  and `World::setProperty` (`names.rs` `flag`, `number`, `pick`). Groups are tags (`tags.rs`): soil is `minecraft:flower_soil`, logs `minecraft:logs`, decaying
  leaves `minecraft:leaves`, and the forest's own `twilightforest:leaves` (plus darkwood), `stony` (base stone,
  cobblestones, sandstone, ores, obsidian, deadrock, trollsteinn), `giant_blocks`, `mazestone`, `plains_plants`,
  `cave_plants`. TF logs, leaves, planks and saplings join the vanilla block and item tags, its ingots `c:ingots/*`,
  knightmetal block `c:storage_blocks/knightmetal`, tools `minecraft:pickaxes` and the rest, armor the slot tags.
- Generators and structure builders place through per epoch `StateHandle`s (`world/palette.rs`), so a remap never
  leaves them stale; terrain and caves compare chunk buffer cells with those handles. The transcribed Java still names
  blocks by their 1.7 name and data value; `structures/legacy.rs` is the one table turning those into a beta block
  with its metadata or a forest block with named properties (`Resolved`), and `trees.rs` does the same for TF log and
  leaf data values. Unit tests check the castle rune, castle door, pedestal, shield, critter and boss spawner rows keep
  the metadata they stored before, so generation stays the same for a seed.
- Logs stand upright only, as beta logs do: twilight, magic and cinder logs have no axis state, and the sideways and
  all bark logs of 1.7 trees, structures and the cinder furnace are placed upright (2026-11-12, beta has no log
  rotation).
- Source class is cited here, never in code comments.
- Shared math comes from `b173_api::math` (`blockOf`, `floor`, `distance`, `length`, `normalize`, `Face`,
  `yawTowards` for faceEntity turns). Its lengths round through the float `MathHelper.sqrt_double` as Vec3 does.
  Naga segments now zero a too short offset as Vec3.normalize does instead of leaving it. Angles the source computed
  with double pi (hydra head aim, redcap and goblin knight facing tests, naga segments) and all world generation keep
  their own math.
- Terrain is TF's own 256 high shape squished to 128 (sea level 31), as ChunkProviderTwilightForest does. Random
  heights the source draws over 256 (lakes, dungeons) keep that range so every later draw lines up.
- The dimension is 256 high (TFWorld.CHUNKHEIGHT, loader api 1.9 `Dimensions::height`) with beta's build limit of
  128: players place blocks only below 128, world generation and structures fill the full height, so the final
  castle stands from y 152 up on its plateau as in 2.4.3. Terrain handlers still fill the bottom 128.
- Beta substitutes, accepted differences:
  - no enchantments: efficiency is baked into tool speed, other enchantments dropped;
  - potions ride the loader's status effects (api 1.22, `effects.rs`): slowness, speed, strength, poison and
    regeneration as the source gives them (ice sword, ice bow, ice bombs, tome and nature bolts, life drain scepter,
    zombie wand, lich minions, charms of life, the snowy forest and glacier locks); hunger, blindness, jump boost,
    resistance and fire resistance have no beta stat and stay out (swamp, dark forest, mosquitoes, mist wolves,
    charm extras), the tome and nature bolt lengths follow the difficulty as the source's do (api 2.2), the
    others are the normal difficulty's, regeneration four heals four every fifty ticks
    where 1.7 heals one every six; yeti armor's chill aura slows a mob that strikes the wearer one level per piece,
    and it and the fiery aura only answer a mob's own blow (damage type mob) as TFEventListener does;
  - biome locks: every locked biome may still bring a hint kobold for the feature that unlocks it;
  - foods heal their hunger value in half hearts and stack to one;
  - Massive Chops: with no food bar, a hydra chop eaten at one heart or less stands in for one eaten on an empty bar;
  - Gallons of Blood and Tears: beta's only left click hook on a block is its break, so a fiery tool earns it on a
    right click on a block or a broken block, not on every left click as PlayerInteractEvent did;
  - no vines: hollow trees climb with ladders, WorldGenVines only draws its randoms;
  - no lily pads, double plants or 1.7 flowers: lily pads only draw randoms, double plants place their single
    kin, flowers become rose or dandelion by colour;
  - no huge vanilla mushrooms: own `huge_brown_mushroom` and `huge_red_mushroom` drawn with tinted gloom textures;
  - no mycelium, podzol, coarse dirt, stone bricks, jungle or mega spruce wood: dirt, grass, mossy cobblestone or
    stone, oak, the tall taiga spruce;
  - no emerald ore: the emerald stalactite is a small diamond one;
  - swamp trees are plain oaks (WorldGenSwamp's vines are its only difference that beta could not show);
  - troll cave clouds sit at y 120 and hollow trees are cut to fit under 128;
  - no experience: uncrafting costs nothing, the recraft cost (enchantments) never applies;
  - no creative tabs: the sorting engine groups chests by item;
  - no spawn eggs: ItemTFSpawnEgg is left out;
  - no written books: the explorer's notes are their own items with beta's book icon and read out in chat;
  - no death messages in beta: TFDamageSources is left out;
  - no map copying in beta: TFMapCloningRecipe is left out;
  - maps: beta draws only its own map in the hand, so a held twilight map shows as a map panel in the top right
    corner of the screen (the loader's dynamic texture and HUD), the holder's pointer is drawn into the picture and
    hidden off a maze map's level, and the magic map skips pixels it already painted since biomes never change;
  - grass and leaves: beta colours them by climate only, so every twilight biome uses the colorizer colour of its
    temperature and rainfall; TF's per biome tints (dark forest, swamp, fire swamp, enchanted rings, dark forest
    center patches) are left out, and TF's own leaves use the same climate colours;
  - structures: no top slabs (bottom halves), stairs lose their upside down bit, iron bars and nether brick fences
    are fences, glass panes glass, cobblestone walls cobblestone, quartz sandstone, redstone lamps glowstone,
    trapped chests chests, vines, flower pots, skulls, tripwire and item frames are left out, stone bricks as above;
  - structure spawners keep beta's spawn range and counts (the dark tower mini ghast spawner's NBT is dropped);
  - the lich tower draws its paintings' spots and art from the random but places none (no hanging entity call).
- Drops: every mob and the boss drops a table can hold are entity spec drops, so recipe viewers list them through
  `lootList()` (minoshroom stroganoff and axe, alpha yeti fur and ice bombs, hydra fiery blood and trophy, naga
  scales and trophy, snow queen trophy). The naga's six to eleven scales drop as one stack instead of one per scale.
  Left in code, invisible to recipe viewers:
  - the lich: clones drop nothing, and the scepter is one of three and each gold armour piece one of five;
  - hydra chops: five to seven stacks of five;
  - the snow queen's bow (triple or seeker), and her one to four stacks of seven ice and five to nine of sixteen
    snowballs;
  - kobold hint books (only kobolds that carry one);
  - structure and boss chests (`src/treasure.rs`): each draw is one weighted pick from a tier with a side table one
    time in four, rolled on the same random that picks the slots, while `rollLoot` rolls every entry on its own, so a
    chest table would change the odds.

## Inventory

- 729 classes, ~78k lines. 66 block classes (~150 blocks after splitting variants), ~130 items, 58 mobs, 18
  projectiles, 9 bosses (Naga, Lich, Minoshroom, Hydra, Knight Phantoms, Ur-Ghast, Alpha Yeti, Snow Queen,
  plus the Final Castle placeholder), 23 biomes, ~15 structure families, 2 GUIs (uncrafting, cinder furnace).

## Done

- Blocks (BlockTF*), items, tools, armor, food, recipes and smelting (TFRecipes, gear tiers in `items/gear.rs`).
- Loader: animated sprites, mod biome source with each biome's climate, held item damage, world
  seed, colorizer, mob spawners from mods, facing and axis state faces.
- Dimension: GenLayer stack (`world/layers.rs`), terrain (ChunkProviderTwilightForest), caves and ravines
  (TFGenCaves, TFGenRavine), sky, fog and fixed evening.
- Trees: TFGenSmallTwilightOak, SmallRainboak, LargeRainboak (shared WorldGenBigTree port), CanopyTree, CanopyOak,
  CanopyMushroom, MangroveTree, DarkCanopyTree, HollowTree, TreeOfTime, TreeOfTransformation, MinersTree,
  SortingTree, LargeWinter; saplings grow them.
- Decoration: TFBiomeDecorator, TFDarkForestBiomeDecorator, every biome's decorate, tree, grass and flower picks,
  vanilla 1.7 BiomeDecorator order, the ruins (StoneCircle, Well, WitchHut, OutsideStalagmite, Foundation,
  Monolith, GroveRuins, HollowStump, FallenHollowLog, FallenSmallLog) and the small generators.
- Portal (BlockTFPortal, TFTeleporter, TFTickHandler.PortalEntityItem): a diamond tossed into a flower ringed pool,
  lightning, travel both ways, portals remembered in world data instead of the source's 200 block scan. The build
  spot search reads its 33 by 33 columns in one box (api 2.6) and scans each from y 127 as the source does.
- Progression (TFAchievementPage on the loader's mod achievements with beta toasts, old player data bits adopted once), biome enforcement
  (TFBiome*.enforceProgession), item pickups, forest mob kills (Twilight Hunter, hollow hills, hedge maze), crafting
  (maps, focus, naga armor) and fiery gear that advance it, config (TwilightForestMod.loadConfiguration).
- Damage types: hits carry the vanilla type of the source's DamageSource (mob, player, thrown, fireball, explosion,
  in_fire, cactus, magic), parts pass their hit on under its type, and the ur-ghast, knight phantoms, goblin knight
  riders, death tome, termites and naga segments (no blasts or fire) check the type as the source does. Wither and anvil hits have no beta type and
  stay generic. A hydra part stuck in a wall breaks the blocks it is caught in (damage type in_wall).
- Mob attack strength (EntityMob.attackEntityAsMob) is set on each mob's first tick after it loads, since beta saves
  none and an entity is not in its world yet when it joins. The forest's monster checks (protection, loyal zombies)
  also take the `c:hostile` tag, so the block goblin and yeti, which hurt through their own code, still count.
  Contact damage (knightmetal block, thorns) skips what no world holds, the single player client's own particles.
- Items with behaviors: ore meter, ore magnet, crumble horn, peacock fan, lamp of cinders, magic beans, tower key,
  charms of life and keeping (TFEventListener), magic tree cores (BlockTFMagicLogSpecial), uberous soil. Items a
  charm of keeping holds and tower keys wait in saved player data as whole stacks with their components (api 2.5)
  until respawn, so quitting or a server restart before respawning loses nothing; the source kept them in memory. A
  store saved before api 2.5 is still read back by name.
- Machines: uncrafting table (ContainerTFUncrafting on a tile inventory, ghost ingredients drawn over the assembly
  grid) and cinder furnace (TileEntityTFCinderFurnace). A player's take pays with the assembly before the result
  moves (api 2.3) and takes the whole result as the source's InventoryCraftResult does, so a right click on it takes
  nothing. A result a pipe pulls out pays on the next tick or when the screen closes.
- Loader api 1.20: the crumble horn crumbles every fifth tick while held, the lamp of cinders and ore magnet act on
  release after a short hold (ItemTFCrumbleHorn, ItemTFLampOfCinders, ItemTFOreMagnet); trophies are tile entities
  drawing the bosses' heads (TileEntityTFTrophyRenderer) on a floor turned in sixteenths or against a wall, and drop
  their trophy when broken.
- The cinder furnace reads the `minecraft:logs` tag for the source's logWood ore dictionary entry, so it chars and
  multiplies any mod's logs, not just names ending in log.
- Uberous soil joins the `minecraft:crop_soil` and `minecraft:flower_soil` tags, so crops, flowers and saplings stay on
  it as BlockTFUberousSoil.canSustainPlant allows.
- Fireflies, cicadas and moonworms are tile entity models (loader api 1.20) as TileEntityTFFireflyRenderer and kin:
  turned to the face they cling to, twitching every ten to twenty seconds, the firefly pulsing its glow and
  letting tiny fireflies drift when a player is near, the cicada singing with notes after each rest, and the
  moonworm crawling round with its pieces dipping. The glow blends by alpha where the source added it; the block
  itself draws a blank cuboid. Not seen in a client yet.
- Held use (loader api 1.20) as the source: the twilight wand fires a bolt every sixth tick of the hold, the life
  drain scepter works every fifth tick and heals every tenth, the zombie wand and peacock fan stay raised for 30
  and 20 ticks after use, the block and chain and cube of annihilation are held up while out (the cube returns
  when the use key is let go), and the moonworm queen fires a moonworm when let go after twelve ticks.
- Batch 3: the armored giant and redcaps wear their armor (RenderBiped's two armor layers over their own limb swing,
  `models/armor.rs`), chunks are populated with creature herds (SpawnerAnimals.performWorldGenSpawning with the
  creature list's SpawnListEntry group sizes, fireflies stay ambient), the tree of transformation turns columns to
  the enchanted forest (loader api 1.16 biome overrides, saved and synced).
- Loader api 1.13 and 1.14 features: castle runes glow a pixel off castle brick (RenderBlockTFCastleMagic), giant
  blocks show a quarter of a quarter of the vanilla face (GiantBlockIcon), nagastone heads and bodies refit to their
  neighbors with every source shape, sprite and turn (BlockTFNagastone, RenderBlockTFNagastone; an unchanged
  shape is not rewritten, as 1.7 skips the notify, so touching heads no longer refit each other forever), the stronghold
  shield is dug only from its inside face at the player's stone speed, a used trophy pedestal cannot be broken.
- Loader api 1.12 features: TwilightForestSeed seeds the dimension (WorldProviderTwilightForest.getSeed), the
  ur-ghast's tantrum storms the overworld for 6000 ticks, the hydra dies over 200 ticks with a head falling every
  second, trollsteinn shows its lit face toward light, huge lily pad and water lily items lay onto the still water
  the player looks at, and the slide block keeps its orientation in flight.
- Block effects: knightmetal block pricks what touches it and shows its spikes, trollsteinn glints red toward dark
  faces, transformation leaves shed runes, broken logs, cores, huge stalks and live thorns start nearby leaves decaying
  (BlockLog.onBlockRemoval). Slider (BlockTFSlider, EntityTFSlideBlock on the loader's moving_block): wakes on its
  four second beat while a player is within 32 of its column, slides out and back, hurts and knocks back what it
  hits. Trophy pedestal: RenderBlockTFPedestal's base, column and cap with the four boss faces turned by meta, lit
  while latent; a trophy set on it rewards nearby players first, so the first worthy visit opens it, and only the
  access chamber's latent shields (Java meta 15, the port's facing "none") vanish.
- Mobs: 46 entities from one table (`entities/mobs.rs`), models converted from every ModelTF* class, spawn rules by
  biome and depth (`entities/spawns.rs`), throwable shots (`entities/shots.rs`), the shared AI pieces
  (`entities/ai.rs`).
- Structures: every StructureComponent class of `twilightforest.structures` (170 classes, 18k lines of Rust) is
  translated by `tools/structgen.py` (javalang AST to Rust) and fixed by hand afterwards, so the drafts are no longer
  regenerated (use `--only Class` for a fresh draft to diff against). One `Piece` struct holds every class's fields
  in Cells, `piece.rs` dispatches overridden methods by `Kind`, one module per class holds its methods as free
  functions. StructureComponent and StructureTFComponent helpers live in `component.rs`, 1.7 and TF blocks map to
  beta and port blocks in `legacy.rs`, world generators in `gens.rs`. Starts are laid out once per feature chunk and
  built chunk by chunk with the populate random (MapGenStructure, StructureTFMajorFeatureStart incl.
  moveToAvgGroundLevel). Checked generating: lich tower, dark tower, hedge maze, ice tower and aurora palace,
  mushroom tower, naga courtyard, quest grove, hollow hills, hydra lair, labyrinth, stronghold, troll caves, yeti
  cave. Boss spawner block (BlockTFBossSpawner, TileEntityTF*Spawner). Bosses in `bosses/`: Naga, Lich, Minoshroom,
  Alpha Yeti (with EntityTFIceBomb and its item, EntityTFFallingIce, rampage, rider throw), Hydra (HydraHeadContainer
  state machine, heads and necks as entities placed by the body, mortars, armor and open mouth damage), Knight
  Phantoms (formations, charges, thrown axes and picks, the six knight spawner), Snow Queen (summon, drop and beam
  phases, ice shields, crystal minions), Ur-Ghast (hand made ModelTFTowerBoss, trap course, aggro, triple fireballs,
  tantrums with mini ghast flocks, ghast traps charged by mini ghasts dying within ten blocks across and sixteen up
  or down, ghast trap hold through `entities::ghastTrapped`). The active carminite reactor hums its rising portal
  sound on every client (a mirroring client counts on an unsaved tile attachment since it cannot write the tile).
- Structure protection (TFEventListener.isAreaProtected through `protection.rs`): breaking, chests, levers,
  buttons and tower devices, and hurting monsters inside an unconquered protected piece are refused without the
  feature's progress gate, the piece's edges flash red. Trophies place as small head blocks; a trophy on the
  stronghold's latent pedestal opens it for worthy players (BlockTFTrophyPedestal). Giant hollow oaks as structures
  (MapGenTFHollowTree, StructureTFHollowTreeStart, one chunk in 48 in the oak biomes).
- Loader structure registry (api 1.10, `structures::register` and `record`): every major feature with a structure is a
  kind `twilightforest:<FeatureRow.m_name>` with a finder on `features::directlyAt`, the hollow oaks are
  `twilightforest:hollow_tree`. A start is recorded with its piece boxes the first time a chunk builds part of it, so
  `/locate` and other mods see them. Protection and spawn lists still use the mod's own start cache, which also works on
  clients.
- Cinder furnace idle and lit blocks (BlockTFCinderFurnace.updateFurnaceBlockState): the lit block gives light 1.0 and
  drops the idle furnace, the swap goes through loader api 1.11 `World::swapBlock` so the tile entity, its slots and
  an open screen stay.
- Spawning is ChunkProviderTwilightForest.getPossibleCreatures through the dimension's spawn list handler (loader api
  1.9, `entities/spawns.rs` `possible`): inside a feature's pieces its own TFFeature lists with the source weights,
  nothing in a conquered feature's footprint, the underground lists below y 31, the dark forest, snowy forest and swamp
  monster lists on their 1 in 20 or 10 rolls, no surface monsters in any other biome, TFBiomeBase's creatures (only
  ravens on the final plateau, none in the thornlands and streams, penguins on the glacier), squid in lakes. Endermen,
  witches, blazes and bats are not in beta and left out; fireflies stand in as creatures for the ambient list.
  `loader spawns 4 monster <x> <y> <z>` on the console prints a spot's list.
- Boss bars only for the bosses with IBossDisplayData in 2.4.3: Naga, Lich, Hydra, Ur-Ghast, Snow Queen.
- Uberous soil turns to dirt under a solid block on a scheduled tick: the source's direct neighbor change cascaded
  through a whole troll garden patch covered by falling sand and overflowed the wasm stack, which disabled the mod and
  left flat stone terrain behind.
- Scepters (twilight, life drain, zombie with EntityTFLoyalZombie) and bows (triple, seeker, ice, ender with their
  arrows in `entities/arrows.rs` on the loader's `arrow` template, so beta EntityArrow flight, sticking, pickup and
  RenderArrow), drawn while the use key is held and loosed on release with the draw's speed (loader api 1.20 item
  use, with 1.7's bow zoom, slowed walk and first person pull; full draws trail crit specks but deal no critical damage). The triple bow's side arrows are a `side_arrow` kind
  that drops its shooter once stuck, so only the middle one can be picked up. The ender bow swaps places on any arrow
  hit while held, as TFEventListener does. Beta arrows deal a flat 4, not 1.7's speed scaled 6, and the triple bow
  cannot clear the target's hurt cooldown (no SDK field), so a second arrow in the same moment bounces. Transformation powder (beta pairs), moonworm queen.
- Block and chain and cube of annihilation (`items/thrown.rs`, EntityTFChainBlock, EntityTFCubeOfAnnihilation): one
  out per player, the ball smashes soft blocks and swings back, the cube eats blocks where its holder looks.
- Giant miner and armored giant (RenderTFGiant: a four times biped with the steve skin), harbinger cube
  (ModelTFApocalypseCube), roving cube (`entities/roving_cube.rs`, seeks rings of eight redstone wires).
- Mob AI (`entities/`): quest ram (`quest_ram.rs`, wool bands, loose wool, reward), redcaps and sapper (`redcap.rs`,
  shy circling, lighting and planting tnt), kobold packs (`flock.rs`, panic, flocking, leap; helmet crab leaps),
  block goblin chain (`goblin.rs`), goblin knight pair (`goblin_knight.rs`, rider, shield, armor, heavy spear,
  remount after reload, a spear running at save time ends on reload as the unsaved heavySpearTimer does), yeti grab and throw, troll death ripening trollber and its rare magic beans, tower termite
  allies and burrowing, adherent nature bolts, lich minion and loyal zombie tints with zombie arms, bunny and tiny
  bird texture variants, spider, wolf and ghast animations (ghast tentacles rebuilt by hand, the converter missed
  the loop). The troll's rock throw is dead code in 2.4.3 (only set from NBT) and is not ported.
- Every custom mob model animates (`models/animated.rs`): beetles, helmet crab, bunny, squirrel, birds, raven,
  penguin, tower golem, mosquito swarm, death tome, ice cores and crystal; wraith uses zombie arms. Loop-built
  children the converter merged (each ice spike's cube) are rebuilt per spike.
- Charm effects (EntityTFCharmEffect, `charms.rs`): two used charms circle the player for ten seconds.
- TFWeatherRenderer locks (`weather.rs`, on the loader's world render, API 1.8): blizzard, mosquitoes, ash, dark
  streams and heavy rain over biomes the player has not earned, and a refused guarded piece glitters inside its box
  under EntityTFProtectionBox's scrolling shell. The server syncs each player's progress to their client for it.
  TF's normal rain and snow are vanilla 1.7 weather, which beta draws itself.
- Held items on the loader's held item pose op (API 1.8): redcaps' picks, minotaur's gold axe, skeleton druid's gold
  hoe, the giants' stone tools, the minoshroom's axe and each knight phantom's weapon.
- Breath attacks (EntityAITFBreathAttack, `entities/breath.rs`): winter wolf frost and fire beetle flames that burn.
  Pinch beetle charges, pinches a player up and runs off with them (EntityAITFKidnapRider). Naga mixes its rattle
  into its hissing. `/tfprogress <player> <boss>` (CommandTFProgress).
- Hint kobolds (TFFeature.trySpawnHintMonster, `hints.rs` with the texts in `hint_books.rs`): a refused break or use
  in a guarded piece brings a kobold carrying that feature's explorer's notes, once a minute per feature.
- Config: DisableUncrafting, PortalCreationItem, TwilightOakChance join the earlier options. Item and block names
  follow the 2.4.3 lang file, [WIP] and [NYI] tags included.
- Magic, maze and ore maps with their blank maps and recipes (`items/maps.rs`), shown as a HUD panel while held:
  the server paints a stripe a tick around the holder (biome per chunk with feature icons, or the blocks of the
  map's level with ores shaded by depth), saves the picture in world data and sends it to the holder.
- Dev command `/twilightforest:tffeature info|center [x z]` (CommandTFFeature), coordinates for the console, plus
  `locate [ring] <label words>` (port test aid) giving the nearest center of a feature kind.

## Audit against 2.4.3 (2026-11-11)

Checked one to one with `reference/src`: tool materials, damage, speed, harvest level and durability of every tool and
weapon; armor materials; knightly, fiery, ice and glass weapon hits; giant pick and mazebreaker dig speed; crumble
horn, peacock fan, lamp of cinders, ore magnet and ore meter; cinder furnace fuel, cook speed, multipliers and
cinderizing; every registered item and entity is present; projectile trails and bursts; mob ambient particles; falling
ice; TF sound keys (all present, the boggard's are undefined in the jar's sounds.json and silent as in 2.4.3).

Fixed:
- Knightly pick hit as a plain pickaxe (5); it hits as hard as the knightly sword, as its attribute modifier sets.
- Giant pick and mazebreaker never sped up on their blocks (tool component blocks skip item behaviors); they now
  boost through the break speed event: giant rock 4 x 64, giant obsidian x 64 again, other giant blocks 64,
  mazestone 8 x 16 plus efficiency 4.
- Ore meter: 2.4.3 counts and shows nothing; the restored chat report scanned 3.2 million blocks in one guest call,
  past the 500 ms budget. It now does nothing visible, as in the source.
- Cinder furnace burned only a hand list of fuels; it takes the furnace's fuel (any wood material block and mod
  fuels) plus 1.7's wooden slab and wooden tools, and leaves container items.
- Shots: twilight wand and lich bolts trail spell specks, nature bolt happy villager specks, tome bolt crits, slime
  blob slime, ice snowball snow, lich bomb a flame, ur-ghast fireball smoke; nature bolt and moonworm shot burst into
  leaf and moonworm bits; the glass sword shatters into glass bits (loader `blockcrack_<id>_<meta>` particles).
- Snow guardians and ice cores shed snow specks, the carminite golem kicks up ground and red dust.
- Falling ice warns with snowwarning specks and shatters into 200 ice bits with stone and glass sounds.

Still differs or unverified:
- Minotaur axe charge bonus needs sprinting, which beta lacks.
- Maze slime lands with slime specks, not mazestone bits (the slime template draws its own).
- Peacock fan pushes every entity in its box, not only pushable ones; fiery weapons also light fire immune mobs.
- Cinder furnace output stacks to 64 without asking the item's own limit; the cinderized log's 2004 burst is two
  flames and smokes.
- Everything above is checked by build and code review only, not in a game.

Second pass (every entity, boss, item, block and tile entity class against the port by its numbers and logic):
- Fixed: knight phantom picks fall at their own 0.015; the lich's hand sparkles with spell specks tinted by its next
  attack (on the client, where the source draws them); mobile fireflies and fire beetles while breathing draw full
  bright.
- Still differs: the mobile firefly draws the firefly block model instead of TF's pulsing camera facing glow sprite.
  The lich's sparkles turn with its body (api 1.36 `EntityField::BodyYaw`).
- Checked and matching: every other mob and boss, magic leaves tints, trollsteinn's lit faces, force fields, lily
  pads, castle runes, the uncrafting table and the tower devices.

## Audit against 2.4.3 (2026-11-12, third pass)

Method: the loader's registry report of a full client start was compared with the 2.4.3 lang file, entity
registrations and TFRecipes, then TFEventListener, TFTickHandler and every item use handler were walked against the
port's event listeners and behaviors.

Registered content is complete: every block, item and entity name of the lang file has its port row.

Found and fixed:
- Stronghold cache loot named `knightmetal_ingot`, which is no item (the loader warned and dropped the entry); the
  ingot is `knightmetal`.
- Block and chain had no recipe (knightmetal loop, three ingots and a knightmetal block).
- Moonworm queen had no refill recipe (a queen of any wear and three torchberries).
- A giant log crafted into planks gave one stack; the source hands out four (TFEventListener.onCrafting).
- Giant's pickaxe broke one block; it now takes every block like its target out of the four block cell, each one
  wearing the pick, and a cell of nothing but cobblestone leaves one giant cobblestone (TFEventListener.breakBlock
  and harvestDrops). The source's leftover count that ate later cobblestone drops is not kept.

Still differs:
- Scepter recharge recipes need ender pearls, fermented spider eyes, rotten flesh and potions, none of which beta
  has, so scepters cannot be recharged.
- The giant pick counts as fit for a block when it digs it faster than a bare hand, the loader has no harvest query.
- Not run: build only.

## Names, tags and states (2026-11-11)

Moved off numeric ids: the private `ids.rs` id cache and its hand lists are gone, the structure resolver no longer
caches ids forever, the reverter keeps its snapshot in memory per content generation instead of saving numeric ids,
vanilla textures are sprite names (`minecraft:block/<sprite>`, `minecraft:item/<sprite>`). Shield facing and latent,
trophy pedestal turn and latent, trophy facing, slider axis and stagger, boss spawner kind, castle door and rune
colors, magic core stop, thorn axis, lily pad pieces, aurora phase are read and written as named
states. Small behaviour changes from tags: other mods' blocks in the matching tags now count (ores for the ore magnet
and cinder furnace, chests for the sorting core, buttons for protection), magic cores and the cinder log hold leaves
as their `sustains_leaves` flag says, and the ore magnet no longer takes any block with "ore" in its name.

Not converted, and why:
- Pedestal, trophy, slider and critter cuboids still filter by stored metadata (`Cuboid::metas`); `stateModel` (API
  1.45) would carry them, not converted yet. Nagastone faces come from `textureFor` by named state. The forest's leaves
  keep BlockLeaves' layout with `check_decay` first, which the loader's leaf decay (API 1.46) reads; logs, cores and live
  thorns are in `minecraft:logs` and no longer mark leaves by hand.
- Worldgen herds keep TF's creature rows: the loader's biome spawn lists (`World::biomeSpawns`) carry no group sizes
  and list entries in another order, which would change the picks.
- Named features (API 1.41): `twilightforest:structures` (hollow hills and the rest), `hollow_trees` and `ruins`, placed
  by the dimension's generator in the source's order on its chunk random; lakes, trees and the biome decorations stay
  inside the generator. Lich drops (only the lich itself) and kobold hint books are conditional loot pools (API 1.42).
  The biomes are in `twilightforest:is_twilight` and the shared forest, savanna, swamp, snowy, plains, mushroom and
  magical tags.
- Shot icons draw a cell of `minecraft:gui/items` in an entity model program, which binds texture files, not sprites.
- Air is still id 0 in `isAir` style checks.
- Checked by build and unit tests, not in a game; worldgen output was not compared with the golden harness.

`tools/modport/audit.sh` hits that stay:
- `world/generate.rs` `GenWorld::set` and `setNotify`: the one place generators hand the palette's resolved handles
  (`world/palette.rs`, refreshed every epoch) to `setBlockQuiet` and `setBlock`, kept numeric so generation does no
  per block allocation.
- Name lists that are not groups: drops and loot entries (magic leaf ores in `blocks/wood.rs`, the lich's gold gear,
  the snow queen's pools, `record_cat`), recipe ingredients (`recipes.rs`), held items, textures and sprite names
  (`entities/mobs.rs`, tower device sprites), the quest ram's ordered reward blocks, the cinder furnace's wooden tool
  fuels (registered with `ctx.machines().fuel`), single placements (`minecraft:air`, the dark forest mushrooms, the
  clay disc's dirt and clay), and tag definitions (`tags.rs`).
- Lists the audit counts that are already tags (`minecraft:dirt`, `minecraft:base_stone_overworld`, `c:gravels`,
  `c:glass_blocks`, `minecraft:ice` in `decorate.rs`, `scatter.rs`, `component.rs`, `yeti.rs`).

## Registries, what the loader knows (2026-11-11)

- Blocks, items, tile entities and block states: `ctx.blocks()`, `ctx.items()`, `ctx.tileEntities()` and
  `ctx.blocks().states` in `blocks/`, `items/`, `bosses/`, `machines.rs`.
- Tags (`tags.rs`): block tags (soil, logs, leaves, stony, giant blocks, mazestone, plains and cave plants, thorn
  ground), item tags (logs, leaves, planks, saplings, `c:ingots/*`, `c:storage_blocks/knightmetal`, tool and armor
  tags), entity tags (`armored`, `lich_poppable`, `naga_prey`, `hunted`, the shared
  `c:bosses` with every boss and its parts). Code asks tags, so other mods' content joins.
- Recipes: `ctx.recipes()` (`recipes.rs`), the ore map takes `c:storage_blocks/*` through `shapelessTagged`; the
  uncrafting table reverses whatever `recipeList()` holds, any mod's recipes included.
- Machines: uncrafting table and cinder furnace in `ctx.machines()` (`machines.rs`); the table refuses any stack with
  a container item (`containerItem`), not a bucket list.
- Entities, drops and spawns: `ctx.entities()` with `EntitySpec.drops` and a creature `SpawnSpec` per twilight biome
  (`mobs.rs`, `spawns.rs` `creatureSpawn`); vanilla chickens, wolves and lake squid join through `modifySpawns`. The
  dimension's spawn handler answers only monsters (depth lists, the dark forest, snow and swamp rolls) and feature
  lists, creatures and water creatures fall back to the registry built biome lists. Worldgen herds still roll the
  port's own creature table, the SDK cannot read a biome's spawn list.
- Dimension, biomes, terrain, biome source: `ctx.dimensions()` (`world/mod.rs`); structures with their finders:
  `ctx.structures().withFinder` (`world/structures/mod.rs`).
- Effects, particles, achievements (progression gates), config: `effects.rs`, `particles.rs`, `progress.rs`,
  `config.rs`.
- Generators place resolved named states (`world/palette.rs`, `GenWorld::set` takes a `Placed`); vanilla blocks
  keep their metadata through the `meta` property.
- Loot (api 1.40): every TFTreasure table is a chest loot table `twilightforest:<table>` of weighted pools
  (`treasure.rs`: four common draws whose useless side tier takes a quarter of the picks, two uncommon, one rare whose
  ultra rare side does the same), rolled with `rollLoot` seeded by the chest position; the hydra's chops and the snow
  queen's bow, ice and snowballs are entity pools beside their spec drops. The lich's scepter, gold gear, bones and trophy
  are entity pools under the `lich_original` loot condition, so its clones drop nothing.
- Not yet: hollow hills, ruins,
  trees and the rest are placed by the dimension's own generator, which the loader routes; `ctx.worldgen()` features
  are vanilla dimension populate steps and do not apply. No biome tags yet, the port's biome lists name its own
  biomes. The source has no game rules; display names come through each spec's `name`.

## Loader API 1.48 to 1.55 (registries and data pass, 2026-11-11)

- Manifest `api = "1.52"`.
- One declaration per block: named states, variants and state models of slider, nagastone, castle runes and doors,
  cinder and forest logs, magic cores, leaves, thorns, huge lily pad, huge mushrooms, aurora and shield blocks,
  trophy pedestal, trophy, boss spawner and critters are in the block builders. The uncrafting table and boss
  spawner declare their tile there too. Effects, particles and achievements use the builders.
- Tiles kept registered on their own: the cinder furnace's (shared by its lit and unlit blocks), the tower machine
  tiles (shared), and the critter and trophy tiles, whose names differ from their blocks and are saved in chunks.
- Per-entity state lives in `EntityState<T>`: goblin, lich, breath, goblin knight, naga (and its segments' owner,
  unsaved so a segment left after a reload removes itself), redcap, yeti, snow queen, ur-ghast, hydra (and its head
  and neck parts), knight phantoms, the mob AI timers, knight formation orders and kobold panic. Entity data holds
  only the home a boss spawner gives its boss. The
  `ai::forget` calls on death are gone. Bosses that keep ticking while they die still clear their brain in
  `onDeath`. The snow queen's ice shields now name their queen instead of searching every brain.
- `c:raw_materials/ironwood` is declared for raw ironwood instead of being guessed from the name.
- Kept as code: shears and trophy drops (`onHarvest` replaces the drop path, and the trophy kind is tile data), the
  quest ram reward, slide block spills, the fiery tools' smelting (`BlockHarvestDrops`). Boss treasure already rolls
  chest tables.
- Player state is `EntityState` too: the chain block ball and annihilation cube each player has out, the peacock
  fan's gust, the portal's sent flag and departure point, and the progress gates last sent to a client. The loader
  keeps them through dimension changes and drops them at death, so a respawned player is sent their gates again.
- Kept: each magic map chart's record of the version each player was last sent (`items/maps.rs`) belongs to the
  map, as beta's `MapData` tracks its viewers, and the block info cache in `world/generate.rs` is keyed by block.
- Not run: build and clippy only.

## Bugs to check at the end

- TFClientProxy.spawnParticle classes are loader mod particles (api 1.24, `particles.rs`): a beta particle recolored, resized, retimed or weighted toward each EntityFX; their own textures and animated fading are not reproduced.
- The tree of transformation's enchanted forest columns color grass and leaves and steer loader spawning, but the
  port's own biome lookups (biome locks, its spawn lists) still read the generated biome; the SDK has no biome query.
  Outside the forest the tree only chimes: a beta overworld column has no stored biome to turn (1.7 rewrites it).
- Death tome uses the 1.7 enchanting book texture, which beta and the jar do not have.
- Structure warnings from the translated Java (unused locals, never read assignments) are still to be cleaned.
- The stronghold shields from StructureTFMajorFeatureStart.addShieldFor are unused in 2.4.3 and not ported.
- Hydra: the mortar cannot be knocked back (projectile entities take no hits). Snow queen's triple and seeker bow drops need the bows (items).
- Boss AI is checked by code review only: dimension 3 keeps no chunks loaded without a player, so the test server
  cannot tick them.
- Not checked in a client yet: mob models, poses and textures, the uncrafting table ghosts, portal visuals.
- Cinder furnace: the title sits left like other mod screens instead of centred.
- A player placed trophy pedestal is never latent (beta block items place the default state).
- Moss patches puff a gray spore one tick in ten (BlockTFPlant), a recolored smoke since beta has no townaura.
- Seen-only effects (critter turns and glow, boss and mob particles, trap and jet effects, spawner smoke, shot
  trails, breath puffs, magic powder and peacock fan bursts) are drawn where `isClient()` holds, so they show in
  single player and never run on a dedicated server.
- Single player entry to the twilight forest shows beta's "Building terrain" screen for more than 10 s: beta's
  `prepareWorld` loads 289 chunks around the player and the forest generates them at about 25 ms each. A dedicated
  server sends chunks as they generate. By reading, a populated forest chunk made about 20000 block reads and 5000
  writes, one host call each. Population now reads its loaded 2 by 2 chunk area in 8 by 8 by 8 box reads (api 2.6,
  `GenWorld::withArea`), about 7000 read calls; writes stay one call each. Not timed yet.
- Peaceful (api 2.2): boss spawners wait while the world is peaceful, the naga puts its spawner back and leaves, the
  hydra and its parts stay, and the other bosses are removed as in the source. Difficulty reads follow the source:
  naga health 120, 200 or 250 set once when it first thinks, hydra head activity and flame tracking on hard, tome and
  nature bolt lengths. A beta dedicated server always runs at easy, or peaceful with `spawn-monsters=false`, where
  the bosses then wait for good.

## Remaining, in order

1. The redcaps'
   swap to tnt or flint while planting or lighting is not shown; tower ghast eye textures by attack state; per
   variant block names (Blue Castle Rune Brick and the like need per state names in the loader).
2. Config OldMapGen (pre 1.7 map gen, "may not be fully supported" in 2.4.3) is not ported.
3. TFClientEvents' iced entity overlay (ice cubes around a slowed mob) is not drawn yet; slowness now exists but
   other mobs' effects may not reach clients.
4. Not checked in a client: the map panel, mob poses and animations, held items, weather locks, charm effects,
   multiplayer.

## Original plan

1. Blocks: wood (logs, roots, leaves, planks, saplings, magic logs and cores, magic leaves), plants, critters (firefly,
   cicada, moonworm, jar), stone families (mazestone, nagastone, knightbrick, deadrock, troll steinn, castle bricks,
   castle magic, aurora set), tower blocks (towerwood, devices, translucent), thorns, clouds, giant blocks, huge
   lily pad and water lily, huge stalk, gloom, troll roots and berries, force field, slider, shield, spawners,
   trophy and pedestal, fire jet, uberous soil, knightmetal block, castle doors, cinder log and furnace, portal.
2. Items: materials, food, ironwood/steeleaf/fiery/knightly/naga/phantom/yeti/arctic armor and tools, giant tools,
   ice and glass swords, minotaur axe, mazebreaker, bows (triple, seeker, ice, ender), scepters, maps and foci,
   ore meter, ore magnet, crumble horn, peacock fan, moonworm queen, charms, tower key, lamp of cinders, ice bomb,
   chain block, cube of annihilation, magic beans, transformation powder, trophies, spawn eggs.
3. Recipes (TFRecipes), smelting, uncrafting table GUI, cinder furnace GUI.
4. Loader: animated block textures (mcmeta strips), multi biome dimension source with per chunk grass and foliage
   colors, per biome spawn lists.
5. Dimension: TFWorldChunkManager GenLayer stack, ChunkProviderTwilightForest terrain (sea level 31), caves and
   ravines, biome decorators, trees (canopy, mangrove, dark, rainbow, hollow, giant, magic trees), small features
   (stones, wells, ruins, lampposts, roots, mushgloom, fallen logs), sky and fog, fixed evening time, portal and
   teleporter.
6. Passive mobs: deer, boar, bighorn, bunny, squirrel, raven, tiny bird, penguin, firefly, quest ram.
7. Hostile mobs: redcap, sapper, kobold, swarm and hedge and king spiders, wolves (hostile, mist, winter), wraith,
   skeleton druid, mosquito swarm, death tome, beetles, maze slime, minotaur, mini ghast, tower ghast, golem,
   termite, broodling, goblins and knights, helmet crab, yeti, snow guardian, ice cores, troll, giants, ice crystal,
   harbinger cube, adherent, roving cube.
8. Projectiles: nature, lich, wand, tome bolts, hydra mortar, lich bomb, moonworm shot, slime blob, charm effect,
   thrown axe and pick, falling ice, ice bomb, seeker and ice arrows, ice snowball, chain block, cube, slide block.
9. Structures: hollow hills, hedge maze, naga courtyard, lich tower, minotaur labyrinth, hydra lair, quest grove,
   dark tower, yeti cave, aurora palace, troll caves, knight stronghold, mushroom tower, final castle, hollow trees.
10. Bosses: Naga, Lich, Minoshroom, Hydra, Knight Phantoms, Ur-Ghast, Alpha Yeti, Snow Queen; boss spawners,
    trophies, progression gates (biome enforcement and shields).
11. Player systems: charms of life and keeping, magic and maze maps, ore magnet, crumble horn, peacock fan,
    lamp of cinders, transformation powder, quest ram rewards.
12. Sounds, particles, music, config.
