use super::palette::{self, Placed};
use b173_api::prelude::*;
use b173_api::terrain::Random;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;

mod cache
{
    pub const CHUNK: i32 = 16;
    // a populate step owns its chunk and the three loaded neighbours toward positive x and z
    pub const WIDTH: i32 = CHUNK * 2;
    pub const EDGE: i32 = 8;
    pub const ACROSS: i32 = WIDTH / EDGE;
    pub const CELLS: usize = (EDGE * EDGE * EDGE) as usize;
    // single reads a cube takes before it is read whole in one box
    pub const FILL: u32 = 8;
    // beta's log removal flags leaves this far for decay and every other add or remove reaches one block
    pub const DECAY: i32 = 4;
    pub const NEAR: i32 = 1;
}

// one cube of the area as a box read it, cells a write may have changed read live again
#[derive(Default)]
struct Cube
{
    m_cells: Option<BlockBox>,
    m_stale: Vec<bool>,
    m_reads: u32,
}

// the loaded area of one populate step read in cubes, every cube inside one chunk a single read already loaded
struct Area
{
    m_x: i32,
    m_z: i32,
    m_cubes: Vec<Cube>,
    m_touched: Vec<(i32, i32)>,
    m_broken: bool,
}

impl Area
{
    fn new(chunkX: i32, chunkZ: i32) -> Self
    {
        let layers: i32 = crate::world::WORLD_HEIGHT / cache::EDGE;
        let count: usize = (cache::ACROSS * cache::ACROSS * layers) as usize;
        Self
        {
            m_x: chunkX * cache::CHUNK,
            m_z: chunkZ * cache::CHUNK,
            m_cubes: (0..count).map(|_| Cube::default()).collect(),
            m_touched: Vec::new(),
            m_broken: false,
        }
    }

    fn inside(&self, x: i32, z: i32) -> bool
    {
        (self.m_x..self.m_x + cache::WIDTH).contains(&x) && (self.m_z..self.m_z + cache::WIDTH).contains(&z)
    }

    // the cube holding a cell and the cell's place in it, in the box order of x then z then y
    fn find(&self, pos: BlockPos) -> Option<(usize, usize)>
    {
        if !self.inside(pos.x, pos.z) || !(0..crate::world::WORLD_HEIGHT).contains(&pos.y)
        {
            return None;
        }

        let (x, z): (i32, i32) = (pos.x - self.m_x, pos.z - self.m_z);
        let cube: i32 = ((pos.y / cache::EDGE) * cache::ACROSS + z / cache::EDGE) * cache::ACROSS + x / cache::EDGE;
        let cell: i32 = ((pos.y % cache::EDGE) * cache::EDGE + z % cache::EDGE) * cache::EDGE + x % cache::EDGE;
        Some((cube as usize, cell as usize))
    }

    fn reset(&mut self) { self.m_cubes.iter_mut().for_each(|cube| *cube = Cube::default()); }
}

// the world a generator writes into, with block properties cached for one populate call
pub(crate) struct GenWorld
{
    pub m_world: World,
    m_info: RefCell<HashMap<i32, BlockInfo>>,
    m_area: Option<RefCell<Area>>,
}

impl GenWorld
{
    pub(crate) fn new(world: World) -> Self
    {
        Self { m_world: world, m_info: RefCell::new(HashMap::new()), m_area: None }
    }

    // a populate step reading its loaded area through box reads, kept true across its own writes
    pub(crate) fn withArea(world: World, chunkX: i32, chunkZ: i32) -> Self
    {
        Self { m_area: Some(RefCell::new(Area::new(chunkX, chunkZ))), ..Self::new(world) }
    }

    pub(crate) fn block(&self, x: i32, y: i32, z: i32) -> i32
    {
        self.read(BlockPos::new(x, y, z), BlockBox::block, World::block)
    }

    pub(crate) fn meta(&self, x: i32, y: i32, z: i32) -> i32
    {
        self.read(BlockPos::new(x, y, z), BlockBox::meta, World::meta)
    }

    pub(crate) fn isAir(&self, x: i32, y: i32, z: i32) -> bool { self.block(x, y, z) == 0 }

    // world generation places blocks without neighbour updates, as WorldGenerator.setBlockAndNotifyAdequately
    pub(crate) fn set(&self, x: i32, y: i32, z: i32, placed: Placed)
    {
        if !(0..crate::world::WORLD_HEIGHT).contains(&y)
        {
            return;
        }

        let pos: BlockPos = BlockPos::new(x, y, z);
        let reach: i32 = self.reach(pos);
        let _ = self.m_world.setBlockQuiet(pos, placed.0, placed.1);
        self.forget(pos, reach);
    }

    pub(crate) fn clear(&self, x: i32, y: i32, z: i32) { self.set(x, y, z, palette::AIR); }

    // a sapling growing into a tree notifies its neighbours as World.setBlock does
    pub(crate) fn setNotify(&self, x: i32, y: i32, z: i32, placed: Placed)
    {
        let _ = self.m_world.setBlock(BlockPos::new(x, y, z), placed.0, placed.1);

        // neighbour updates can pop plants and move blocks well away from the cell
        self.reset();
    }

    pub(crate) fn setSpawner(&self, x: i32, y: i32, z: i32, mob: &str) -> Result<()>
    {
        let pos: BlockPos = BlockPos::new(x, y, z);
        let reach: i32 = self.reach(pos);
        let result: Result<()> = self.m_world.setSpawner(pos, mob);
        self.forget(pos, reach);
        result
    }

    // a feature writes through its own world so nothing read before it stays
    pub(crate) fn feature(&self, name: &str, pos: BlockPos, random: &Random) -> bool
    {
        let placed: bool = self.m_world.placeFeature(name, pos, random);
        self.reset();
        placed
    }

    // World.getHeightValue, the first air above the topmost light blocking block
    pub(crate) fn height(&self, x: i32, z: i32) -> i32
    {
        let height: i32 = self.m_world.height(x, z);
        self.touch(BlockPos::new(x, 0, z));
        height
    }

    // World.getTopSolidOrLiquidBlock
    pub(crate) fn topSolid(&self, x: i32, z: i32) -> i32
    {
        let mut y: i32 = self.height(x, z).min(crate::world::WORLD_HEIGHT - 1);
        while y > 0
        {
            let block: i32 = self.block(x, y - 1, z);
            if block != 0 && (self.info(block).solid || self.info(block).liquid) && !self.leafy(block)
            {
                return y;
            }

            y -= 1;
        }
        -1
    }

    pub(crate) fn is(&self, x: i32, y: i32, z: i32, name: &str) -> bool { blockIs(self.block(x, y, z), name) }

    pub(crate) fn tagged(&self, x: i32, y: i32, z: i32, tag: &str) -> bool { blockTagged(self.block(x, y, z), tag) }

    pub(crate) fn info(&self, block: i32) -> BlockInfo
    {
        *self.m_info.borrow_mut().entry(block).or_insert_with(|| World::blockInfo(block))
    }

    pub(crate) fn isOpaque(&self, x: i32, y: i32, z: i32) -> bool { self.info(self.block(x, y, z)).opaque }

    pub(crate) fn isSolid(&self, x: i32, y: i32, z: i32) -> bool { self.info(self.block(x, y, z)).solid }

    pub(crate) fn isLiquid(&self, x: i32, y: i32, z: i32) -> bool { self.info(self.block(x, y, z)).liquid }

    pub(crate) fn isReplaceable(&self, x: i32, y: i32, z: i32) -> bool
    {
        let block: i32 = self.block(x, y, z);
        block == 0 || self.info(block).replaceable
    }

    // drops every cached cell after something this world cannot follow changed blocks
    pub(crate) fn reset(&self)
    {
        if let Some(area) = &self.m_area
        {
            area.borrow_mut().reset();
        }
    }

    fn leafy(&self, block: i32) -> bool { blockTagged(block, crate::tags::LEAVES) }

    fn read(&self, pos: BlockPos, cached: fn(&BlockBox, BlockPos) -> i32, live: fn(World, BlockPos) -> i32) -> i32
    {
        if let Some(value) = self.cached(pos, cached)
        {
            return value;
        }

        let value: i32 = live(self.m_world, pos);
        self.touch(pos);
        value
    }

    // a cached cell, or none after counting one more single read toward reading its cube whole
    fn cached(&self, pos: BlockPos, read: fn(&BlockBox, BlockPos) -> i32) -> Option<i32>
    {
        let mut guard: RefMut<Area> = self.m_area.as_ref()?.borrow_mut();
        let area: &mut Area = &mut guard;
        let (index, cell): (usize, usize) = area.find(pos)?;
        if area.m_broken
        {
            return None;
        }

        let low: BlockPos = BlockPos::new(
            pos.x - (pos.x - area.m_x) % cache::EDGE,
            pos.y - pos.y % cache::EDGE,
            pos.z - (pos.z - area.m_z) % cache::EDGE,
        );
        let cube: &mut Cube = area.m_cubes.get_mut(index)?;
        if let Some(cells) = &cube.m_cells
            && !cube.m_stale.get(cell).copied().unwrap_or(true)
        {
            return Some(read(cells, pos));
        }

        cube.m_reads += 1;
        if cube.m_reads < cache::FILL
        {
            return None;
        }

        let high: BlockPos = BlockPos::new(low.x + cache::EDGE - 1, low.y + cache::EDGE - 1, low.z + cache::EDGE - 1);
        match self.m_world.blocks(low, high)
        {
            Ok(cells) =>
            {
                let value: i32 = read(&cells, pos);
                *cube = Cube { m_cells: Some(cells), m_stale: vec![false; cache::CELLS], m_reads: 0 };
                Some(value)
            }

            Err(error) =>
            {
                warn(&format!("generation box read at {low:?}: {}", error.0));
                area.m_broken = true;
                None
            }
        }
    }

    // how far a write's add and remove effects can change other cells, from the block it replaces
    fn reach(&self, pos: BlockPos) -> i32
    {
        let old: Option<i32> = self.m_area.as_ref().and_then(|area|
        {
            let area: Ref<Area> = area.borrow();
            let (index, cell): (usize, usize) = area.find(pos)?;
            let cube: &Cube = area.m_cubes.get(index)?;
            let fresh: bool = !cube.m_stale.get(cell).copied().unwrap_or(true);
            cube.m_cells.as_ref().filter(|_| fresh).map(|cells| cells.block(pos))
        });

        match old
        {
            Some(block) if !blockTagged(block, crate::tags::LOGS) => cache::NEAR,
            _ => cache::DECAY,
        }
    }

    // marks every cached cell a write may have changed for a live read
    fn forget(&self, pos: BlockPos, reach: i32)
    {
        if let Some(area) = &self.m_area
        {
            let mut area: RefMut<Area> = area.borrow_mut();
            for y in pos.y - reach..=pos.y + reach
            {
                for z in pos.z - reach..=pos.z + reach
                {
                    for x in pos.x - reach..=pos.x + reach
                    {
                        let Some((index, cell)) = area.find(BlockPos::new(x, y, z))
                        else
                        {
                            continue;
                        };

                        if let Some(stale) = area.m_cubes.get_mut(index).and_then(|cube| cube.m_stale.get_mut(cell))
                        {
                            *stale = true;
                        }
                    }
                }
            }
        }

        self.touch(pos);
    }

    // the first access to a chunk past the area may generate it and populate a neighbour that writes into the area
    fn touch(&self, pos: BlockPos)
    {
        let Some(area) = &self.m_area
        else
        {
            return;
        };

        let mut area: RefMut<Area> = area.borrow_mut();
        let outside: bool = !area.inside(pos.x, pos.z) && (0..crate::world::WORLD_HEIGHT).contains(&pos.y);
        let chunk: (i32, i32) = (pos.x >> 4, pos.z >> 4);
        if !outside || area.m_touched.contains(&chunk)
        {
            return;
        }

        area.m_touched.push(chunk);
        area.reset();
    }
}
