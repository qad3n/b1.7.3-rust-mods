use super::mobs::{GHASTS, MOBS, Mob, Spawning};
use crate::world::biomes::{self, Biome};
use crate::world::features::Feature;
use crate::world::generate::GenWorld;
use b173_api::prelude::*;
use b173_api::terrain::Random;

// ChunkProviderTwilightForest.getPossibleCreatures: inside a feature's pieces its own lists, nothing in a conquered
// feature, the biome's underground monsters below sea level and the biome's own lists elsewhere; beta lacks
// endermen, witches, blazes, bats and cave spiders, so those entries are left out and cave spiders become spiders

mod depth
{
    // TFWorld.SEALEVEL, below it a twilight biome offers its underground monsters
    pub const SEA: i32 = 31;
}

type Entries = &'static [(&'static str, i32)];

// TFBiomeBase.undergroundMonsterList, TFBiomeHighlands keeps its own
const UNDERGROUND: Entries = &[
    ("minecraft:spider", 10),
    ("minecraft:zombie", 10),
    ("minecraft:skeleton", 10),
    ("minecraft:creeper", 1),
    ("minecraft:slime", 10),
    ("twilightforest:kobold", 10),
];
const HIGHLANDS_UNDERGROUND: Entries =
    &[("minecraft:skeleton", 10), ("minecraft:creeper", 1), ("minecraft:slime", 10), ("twilightforest:troll", 10)];

// the monster lists a few biomes offer on a one in odds roll of their monsterRNG, every other biome has none
struct Surface
{
    m_biomes: &'static [Biome],
    m_odds: i32,
    m_entries: Entries,
}

const SURFACE: [Surface; 3] = [
    // TFBiomeDarkForest, the dark forest center included
    Surface
    {
        m_biomes: &[Biome::DarkForest, Biome::DarkForestCenter],
        m_odds: 20,
        m_entries: &[
            ("minecraft:zombie", 5),
            ("minecraft:skeleton", 5),
            ("twilightforest:mist_wolf", 10),
            ("twilightforest:skeleton_druid", 10),
            ("twilightforest:king_spider", 10),
            ("twilightforest:kobold", 10),
        ],
    },
    // TFBiomeSnow
    Surface
    {
        m_biomes: &[Biome::SnowyForest],
        m_odds: 10,
        m_entries: &[("twilightforest:yeti", 20), ("twilightforest:winter_wolf", 5)],
    },
    // TFBiomeSwamp
    Surface
    {
        m_biomes: &[Biome::Swamp],
        m_odds: 20,
        m_entries: &[("twilightforest:mosquito_swarm", 10), ("minecraft:creeper", 10), ("minecraft:zombie", 10)],
    },
];

// TFBiomeBase's creature list beside the twilight animals, which mobs.rs weighs
// TFBiomeBase's vanilla creatures with their SpawnListEntry group sizes
const VANILLA_CREATURES: &[(&str, i32, [i32; 2])] = &[("minecraft:chicken", 10, [4, 4]), ("minecraft:wolf", 5, [4, 4])];
// TFBiomeTwilightLake
const LAKE_WATER: Entries = &[("minecraft:squid", 10)];
// TFFeature.waterCreatureList of the dark tower
const TOWER_WATER: Entries = &[("minecraft:squid", 10)];

// TFFeature.addMonster by feature and list index, with the source's weights
const FEATURE_MONSTERS: &[(Feature, i32, &str, i32)] = &[
    (Feature::LichTower, 0, "minecraft:zombie", 10),
    (Feature::LichTower, 0, "minecraft:skeleton", 10),
    (Feature::LichTower, 0, "minecraft:creeper", 1),
    (Feature::LichTower, 0, "twilightforest:death_tome", 10),
    (Feature::SmallHill, 0, "minecraft:spider", 10),
    (Feature::SmallHill, 0, "minecraft:zombie", 10),
    (Feature::SmallHill, 0, "twilightforest:redcap", 10),
    (Feature::SmallHill, 0, "twilightforest:swarm_spider", 10),
    (Feature::SmallHill, 0, "twilightforest:kobold", 10),
    (Feature::MediumHill, 0, "twilightforest:redcap", 10),
    (Feature::MediumHill, 0, "twilightforest:redcap_sapper", 1),
    (Feature::MediumHill, 0, "twilightforest:kobold", 10),
    (Feature::MediumHill, 0, "minecraft:skeleton", 10),
    (Feature::MediumHill, 0, "twilightforest:swarm_spider", 10),
    (Feature::MediumHill, 0, "minecraft:spider", 10),
    (Feature::MediumHill, 0, "minecraft:creeper", 10),
    (Feature::MediumHill, 0, "twilightforest:fire_beetle", 5),
    (Feature::MediumHill, 0, "twilightforest:slime_beetle", 5),
    (Feature::LargeHill, 0, "twilightforest:redcap", 10),
    (Feature::LargeHill, 0, "twilightforest:redcap_sapper", 2),
    (Feature::LargeHill, 0, "minecraft:skeleton", 10),
    (Feature::LargeHill, 0, "minecraft:spider", 10),
    (Feature::LargeHill, 0, "minecraft:creeper", 10),
    (Feature::LargeHill, 0, "twilightforest:twilight_wraith", 2),
    (Feature::LargeHill, 0, "twilightforest:fire_beetle", 10),
    (Feature::LargeHill, 0, "twilightforest:slime_beetle", 10),
    (Feature::LargeHill, 0, "twilightforest:pinch_beetle", 10),
    (Feature::Labyrinth, 0, "twilightforest:minotaur", 20),
    (Feature::Labyrinth, 0, "minecraft:spider", 10),
    (Feature::Labyrinth, 0, "minecraft:creeper", 10),
    (Feature::Labyrinth, 0, "twilightforest:maze_slime", 10),
    (Feature::Labyrinth, 0, "twilightforest:fire_beetle", 10),
    (Feature::Labyrinth, 0, "twilightforest:slime_beetle", 10),
    (Feature::Labyrinth, 0, "twilightforest:pinch_beetle", 10),
    (Feature::DarkTower, 0, "twilightforest:tower_golem", 10),
    (Feature::DarkTower, 0, "minecraft:skeleton", 10),
    (Feature::DarkTower, 0, "minecraft:creeper", 10),
    (Feature::DarkTower, 0, "twilightforest:mini_ghast", 10),
    (Feature::DarkTower, 0, "twilightforest:tower_broodling", 10),
    (Feature::DarkTower, 0, "twilightforest:pinch_beetle", 10),
    (Feature::DarkTower, 1, "twilightforest:tower_ghast", 10),
    (Feature::Stronghold, 0, "twilightforest:block_goblin", 10),
    (Feature::Stronghold, 0, "twilightforest:goblin_knight_lower", 5),
    (Feature::Stronghold, 0, "twilightforest:helmet_crab", 10),
    (Feature::Stronghold, 0, "twilightforest:slime_beetle", 10),
    (Feature::Stronghold, 0, "twilightforest:redcap_sapper", 2),
    (Feature::Stronghold, 0, "twilightforest:kobold", 10),
    (Feature::Stronghold, 0, "minecraft:creeper", 10),
    (Feature::Stronghold, 0, "minecraft:slime", 5),
    (Feature::YetiCave, 0, "twilightforest:yeti", 10),
    (Feature::IceTower, 0, "twilightforest:snow_guardian", 10),
    (Feature::IceTower, 0, "twilightforest:stable_ice_core", 10),
    (Feature::IceTower, 0, "twilightforest:unstable_ice_core", 5),
    (Feature::TrollCave, 0, "minecraft:creeper", 5),
    (Feature::TrollCave, 0, "minecraft:skeleton", 10),
    (Feature::TrollCave, 0, "twilightforest:troll", 20),
    (Feature::TrollCave, 1, "twilightforest:giant_miner", 10),
    (Feature::TrollCave, 1, "twilightforest:armored_giant", 10),
    (Feature::FinalCastle, 0, "twilightforest:kobold", 10),
    (Feature::FinalCastle, 0, "twilightforest:adherent", 10),
    (Feature::FinalCastle, 0, "twilightforest:harbinger_cube", 10),
    (Feature::FinalCastle, 1, "twilightforest:kobold", 10),
    (Feature::FinalCastle, 1, "twilightforest:adherent", 10),
    (Feature::FinalCastle, 1, "twilightforest:harbinger_cube", 10),
    (Feature::FinalCastle, 1, "twilightforest:armored_giant", 10),
    (Feature::FinalCastle, 2, "twilightforest:adherent", 10),
];

fn entries(list: impl IntoIterator<Item = (&'static str, i32)>) -> Vec<SpawnEntry>
{
    list.into_iter().filter_map(|(name, weight)| spawnEntry(name, weight).ok()).collect()
}

// TFFeature.getSpawnableList, creatures never spawn inside a feature's pieces
fn featureList(feature: Feature, index: i32, kind: CreatureKind) -> Vec<SpawnEntry>
{
    match kind
    {
        CreatureKind::Monster => entries(
            FEATURE_MONSTERS
                .iter()
                .filter(|(listed, list, ..)| *listed == feature && *list == index)
                .map(|(_, _, name, weight)| (*name, *weight)),
        ),
        CreatureKind::Water if feature == Feature::DarkTower => entries(TOWER_WATER.iter().copied()),
        CreatureKind::Water | CreatureKind::Creature => Vec::new(),
    }
}

// TFBiomeBase's creature list, the final plateau keeps only ravens, the thornlands and streams have none; the ambient
// fireflies come along unless only creatures are asked for
fn creatureOffered(mob: &Mob, biome: Biome, ambient: bool) -> Option<(i32, [i32; 2])>
{
    let cleared: bool = matches!(biome, Biome::Thornlands | Biome::Stream);
    let forest: bool = !cleared && biome != Biome::FinalPlateau;

    match mob.m_spawn
    {
        Spawning::Forest(weight, group) if forest => Some((weight, group)),
        Spawning::Ambient(weight, group) if ambient && forest => Some((weight, group)),
        Spawning::Everywhere(weight, group) if !cleared => Some((weight, group)),
        Spawning::Only(weight, group, biomes) if biomes.contains(&biome) => Some((weight, group)),
        _ => None,
    }
}

// the biomes TFBiomeBase's vanilla creatures live in
fn base(biome: Biome) -> bool { !matches!(biome, Biome::Thornlands | Biome::Stream | Biome::FinalPlateau) }

// a creature list of names with their weights and group sizes
fn creatureRows(biome: Biome, ambient: bool) -> Vec<(&'static str, i32, [i32; 2])>
{
    let vanilla: &[(&'static str, i32, [i32; 2])] = if base(biome) { VANILLA_CREATURES } else { &[] };
    let twilight = MOBS
        .iter()
        .chain(GHASTS.iter())
        .filter_map(|mob| creatureOffered(mob, biome, ambient).map(|(weight, group)| (mob.m_name, weight, group)));
    vanilla.iter().copied().chain(twilight).collect()
}

fn biomeIds(offered: impl Fn(Biome) -> bool) -> Vec<Identifier>
{
    biomes::BIOMES
        .iter()
        .filter(|row| offered(row.m_biome))
        .filter_map(|row| Identifier::parseIn(row.m_name, &modId()).ok())
        .collect()
}

// the twilight biomes whose creature lists offer a mob, as a registry spawn rule so the loader builds those lists and
// other mods' spawn changes join them
pub(crate) fn creatureSpawn(mob: &Mob) -> Option<SpawnSpec>
{
    let (weight, _): (i32, [i32; 2]) = biomes::BIOMES.iter().find_map(|row| creatureOffered(mob, row.m_biome, true))?;
    let biomes: Vec<Identifier> = biomeIds(|biome| creatureOffered(mob, biome, true).is_some());
    Some(SpawnSpec { kind: CreatureKind::Creature, weight, biomes })
}

fn addSpawns(
    ctx: &mut RegisterCtx,
    entity: &str,
    kind: CreatureKind,
    weight: i32,
    biomes: Vec<Identifier>,
) -> Result<()>
{
    let entity: Identifier = Identifier::parse(entity)?;
    ctx.blocks().modifySpawns(SpawnModifySpec { entity, spawn: SpawnSpec { kind, weight, biomes } })
}

// the vanilla creatures and lake squid the twilight biomes offer, as registry spawn changes
pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    for (name, weight, _) in VANILLA_CREATURES
    {
        addSpawns(ctx, name, CreatureKind::Creature, *weight, biomeIds(base))?;
    }

    for (name, weight) in LAKE_WATER
    {
        addSpawns(ctx, name, CreatureKind::Water, *weight, biomeIds(|biome| biome == Biome::Lake))?;
    }

    Ok(())
}

mod worldgen
{
    // TFBiomeBase.getSpawningChance
    pub const CHANCE: f32 = 0.12;
    pub const TRIES: i32 = 4;
    pub const WANDER: i32 = 5;
    pub const AREA: i32 = 16;
}

// SpawnerAnimals.performWorldGenSpawning, herds of the biome's creatures placed as a chunk is populated
pub(crate) fn worldgen(world: &GenWorld, random: &Random, biome: Biome, x: i32, z: i32)
{
    let rows: Vec<(&'static str, i32, [i32; 2])> = creatureRows(biome, false);
    let total: i32 = rows.iter().map(|row| row.1).sum();
    if total <= 0
    {
        return;
    }

    while random.nextFloat() < worldgen::CHANCE
    {
        let mut roll: i32 = world.m_world.random(total);

        let Some(&(name, _, [least, most])) = rows.iter().find(|row|
        {
            roll -= row.1;
            roll < 0
        })
        else
        {
            return;
        };

        let count: i32 = least + random.nextIntBounded(1 + most - least);
        herd(world, random, name, count, [x, z]);
    }
}

// one herd wanders out from a random column of the area, each animal on the first fitting spot in four tries
fn herd(world: &GenWorld, random: &Random, name: &str, count: i32, corner: [i32; 2])
{
    let area: i32 = worldgen::AREA;
    let wander = || random.nextIntBounded(worldgen::WANDER) - random.nextIntBounded(worldgen::WANDER);
    let start: [i32; 2] = [corner[0] + random.nextIntBounded(area), corner[1] + random.nextIntBounded(area)];
    let [mut x, mut z] = start;

    for _ in 0..count
    {
        let mut placed: bool = false;
        let mut tries: i32 = 0;
        while !placed && tries < worldgen::TRIES
        {
            tries += 1;

            let y: i32 = world.topSolid(x, z);
            if standable(world, x, y, z)
            {
                place(world, name, [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5], random.nextFloat() * 360.0);
                placed = true;
            }

            x += wander();
            z += wander();
            while x < corner[0] || x >= corner[0] + area || z < corner[1] || z >= corner[1] + area
            {
                x = start[0] + wander();
                z = start[1] + wander();
            }
        }
    }
}

// SpawnerAnimals.canCreatureTypeSpawnAtLocation for creatures
fn standable(world: &GenWorld, x: i32, y: i32, z: i32) -> bool
{
    let floor: i32 = world.block(x, y - 1, z);
    world.isOpaque(x, y - 1, z)
        && !blockIs(floor, "minecraft:bedrock")
        && !world.isOpaque(x, y, z)
        && !world.isLiquid(x, y, z)
        && !world.isOpaque(x, y + 1, z)
}

// creature rows name vanilla mobs in full and the port's own by their bare registry names
fn place(world: &GenWorld, name: &str, at: [f64; 3], yaw: f32)
{
    let kind: String = if name.contains(':')
    {
        name.to_owned()
    }
    else
    {
        format!("twilightforest:{name}")
    };

    match world.m_world.spawnEntity(&kind, at)
    {
        Ok(entity) => entity.setField(EntityField::Yaw, f64::from(yaw)),
        Err(error) => warn(&format!("worldgen spawn {name}: {}", error.0)),
    }

    // a joining entity runs every mod's join handlers and any of them may change blocks
    world.reset();
}

// TFBiomeDarkForest, TFBiomeSnow and TFBiomeSwamp.getSpawnableList
fn monsters(world: World, biome: Biome) -> Vec<SpawnEntry>
{
    let Some(surface) = SURFACE.iter().find(|surface| surface.m_biomes.contains(&biome))
    else
    {
        return Vec::new();
    };

    if world.random(surface.m_odds) != 0
    {
        return Vec::new();
    }

    entries(surface.m_entries.iter().copied())
}

// creatures and water creatures come from the biome spawn lists the loader builds from the registry
fn biomeList(world: World, biome: Biome, kind: CreatureKind, y: i32) -> Option<Vec<SpawnEntry>>
{
    let list: Vec<SpawnEntry> = match kind
    {
        CreatureKind::Monster if y < depth::SEA =>
        {
            let list: Entries = if biome == Biome::Highlands
            {
                HIGHLANDS_UNDERGROUND
            }
            else
            {
                UNDERGROUND
            };
            entries(list.iter().copied())
        }

        CreatureKind::Monster => monsters(world, biome),
        CreatureKind::Creature | CreatureKind::Water => return None,
    };
    Some(list)
}

// the dimension's spawn list handler, every natural spawn attempt in the twilight forest asks it
pub(crate) fn possible(query: &SpawnQuery) -> Option<Vec<SpawnEntry>>
{
    let world: World = query.world;
    let BlockPos { x, y, z } = query.pos;
    if let Some((feature, index)) = crate::world::structures::spawnListAt(world, x, y, z)
    {
        let center: [f64; 3] = [f64::from(x), f64::from(y), f64::from(z)];
        if crate::bosses::conquered(world, center)
        {
            return Some(Vec::new());
        }
        if index >= 0
        {
            return Some(featureList(feature, index, query.kind));
        }
    }

    let biome: Biome = biomes::at(world.seed(), x, z);
    biomeList(world, biome, query.kind, y)
}
