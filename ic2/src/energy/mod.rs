pub(crate) mod cable;
pub(crate) mod net;
pub(crate) mod storage;

use b173_api::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

pub(crate) const KIND: &str = "ic2:eu";

// one EU in the loader's base unit
const WORTH: i64 = 4;

pub(crate) fn kind() -> Identifier { Identifier::parse(KIND).expect("the energy kind is an identifier") }

pub(crate) struct Conductor
{
    pub(crate) m_loss: f64,
    pub(crate) m_absorption: i32,
    pub(crate) m_breakdown: i32,
}

pub(crate) trait EnergyTile
{
    fn accepts(&self, _world: World, _pos: BlockPos, _face: i32) -> bool { false }
    fn emits(&self, _world: World, _pos: BlockPos, _face: i32) -> bool { false }
    fn conductor(&self, _world: World, _pos: BlockPos) -> Option<&'static Conductor> { None }
    fn sink(&self) -> bool { false }
    fn demands(&self, _world: World, _pos: BlockPos) -> bool { false }
    fn inject(&self, _world: World, _pos: BlockPos, _face: i32, amount: i32) -> i32 { amount }
    fn joins(&self, _world: World, _pos: BlockPos, _from: BlockPos) -> bool { true }
}

thread_local!
{
    static TILES: RefCell<HashMap<String, &'static dyn EnergyTile>> = RefCell::new(HashMap::new());
}

pub(crate) fn add(block: &str, tile: &'static dyn EnergyTile)
{
    let name: &str =
        block.strip_prefix(crate::core::NAMESPACE).and_then(|rest| rest.strip_prefix(':')).unwrap_or(block);
    TILES.with(|tiles| tiles.borrow_mut().insert(name.to_owned(), tile));
}

pub(crate) fn tileAt(world: World, pos: BlockPos) -> Option<&'static dyn EnergyTile>
{
    nameWith(RegistryKind::Block, world.block(pos), |name|
    {
        let name: &Identifier = name.filter(|name| name.namespace() == crate::core::NAMESPACE)?;
        TILES.with(|tiles| tiles.borrow().get(name.path()).copied())
    })
}

pub(crate) fn foreignSink(world: World, pos: BlockPos, face: i32) -> bool
{
    tileAt(world, pos).is_none() && world.energyDemand(pos, face, &kind()).is_some_and(|demand| demand.max > 0)
}

pub(crate) fn connects(world: World, from: BlockPos, to: BlockPos, face: i32) -> bool
{
    match tileAt(world, to)
    {
        Some(tile) => tile.joins(world, to, from),
        None => world.capabilities(to, crate::core::dir::reverse(face)) & capability::ENERGY != 0,
    }
}

pub(crate) fn demand(world: World, pos: BlockPos, face: i32, room: bool, max: i32) -> Option<EnergyDemand>
{
    if !room && !voids(world, pos, face)
    {
        return None;
    }

    Some(EnergyDemand { kind: kind(), min: 1, max: i64::from(max) })
}

pub(crate) fn accepted(world: World, pos: BlockPos, face: i32, offered: i32, taken: i32) -> i64
{
    if taken < offered && voids(world, pos, face)
    {
        return i64::from(offered);
    }

    i64::from(taken)
}

// a full block wastes what an engine pushes
fn voids(world: World, pos: BlockPos, face: i32) -> bool
{
    let sender: BlockPos = crate::core::dir::step(pos, face);
    world.energyLevel(sender, crate::core::dir::reverse(face), &kind()).is_none()
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.energy().register("eu", Energy::new("EU", WORTH))?;
    net::register(ctx)?;
    cable::register(ctx)?;
    storage::register(ctx)
}
