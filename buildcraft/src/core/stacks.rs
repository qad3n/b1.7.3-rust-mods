use crate::core::{AIR, dir, random};
use b173_api::prelude::*;
use std::collections::BTreeMap;

// a stack kept in tile data by name, numeric ids move when a world remaps them
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub(crate) struct Stored
{
    pub(crate) m_item: Identifier,
    pub(crate) m_count: i32,
    pub(crate) m_damage: i32,
    // pipe data saved before stacks kept their components reads as stacks without any
    #[serde(default)]
    pub(crate) m_components: BTreeMap<String, Vec<u8>>,
}

// the SDK caches item info per content epoch, pipes ask every frame
pub(crate) fn isBlock(stack: &ItemStack) -> bool { stack.info().is_some_and(|info| info.block) }

impl Stored
{
    pub(crate) fn of(stack: &ItemStack) -> Option<Stored> { whole(stack).map(Stored::fromWhole) }

    pub(crate) fn fromWhole(whole: WholeStack) -> Stored
    {
        Stored { m_item: whole.item, m_count: whole.count, m_damage: whole.damage, m_components: whole.components }
    }

    pub(crate) fn toWhole(&self) -> WholeStack
    {
        WholeStack
        {
            item: self.m_item.clone(),
            count: self.m_count,
            damage: self.m_damage,
            components: self.m_components.clone(),
        }
    }

    pub(crate) fn stack(&self) -> ItemStack
    {
        let item: ItemRef = ItemRef::Named(self.m_item.clone());
        ItemStack { item, count: self.m_count, damage: self.m_damage }
    }
}

// a fresh stack has no components so its whole form only names the item
pub(crate) fn whole(stack: &ItemStack) -> Option<WholeStack>
{
    Some(WholeStack { item: stack.item.name()?, count: stack.count, damage: stack.damage, components: BTreeMap::new() })
}

// a dropped stack the way Utils.dropItems throws it, a random spot inside the block
pub(crate) fn drop(world: World, pos: BlockPos, stack: ItemStack)
{
    const SPREAD: f64 = 0.7;
    const DELAY: i32 = 10;

    let offset = || random::float(world) * SPREAD + (1.0 - SPREAD) * 0.5;
    let spot: [f64; 3] = [pos.x as f64 + offset(), pos.y as f64 + offset(), pos.z as f64 + offset()];

    if let Err(error) = world.dropItem(spot, &stack, [0.0; 3], DELAY)
    {
        warn(&format!("could not drop items at {pos:?}: {error}"));
    }
}

// a machine's output thrown up out of its top when nothing next to it takes it, as the quarry and mining well do
fn eject(world: World, pos: BlockPos, whole: WholeStack)
{
    const SPREAD: f64 = 0.8;
    const EDGE: f64 = 0.1;
    const LIFT: f64 = 0.5;
    const WOBBLE: f64 = 0.05;
    const THROW: f64 = 1.0;
    const DELAY: i32 = 10;

    let offset = || random::float(world) * SPREAD + EDGE;
    let spot: [f64; 3] = [pos.x as f64 + offset(), pos.y as f64 + offset() + LIFT, pos.z as f64 + offset()];
    let motion: [f64; 3] =
        [random::gaussian(world) * WOBBLE, random::gaussian(world) * WOBBLE + THROW, random::gaussian(world) * WOBBLE];

    if let Err(error) = world.dropWhole(spot, whole, motion, DELAY)
    {
        warn(&format!("could not eject items at {pos:?}: {error}"));
    }
}

// StackUtil.addToRandomInventory: a random neighbour inventory with room takes what it can, and what is left goes on
// from that inventory to its own neighbours, as BuildCraft recurses from the inventory it filled
fn toInventories(world: World, pos: BlockPos, mut whole: WholeStack, from: i32) -> WholeStack
{
    let mut at: BlockPos = pos;

    loop
    {
        let candidates: Vec<i32> = dir::all()
            .filter(|face| *face != dir::reverse(from))
            .flat_map(|face| takers(world, at, face, &whole).into_iter().filter(|takes| *takes).map(move |_| face))
            .collect();
        if candidates.is_empty()
        {
            return whole;
        }

        let face: i32 = candidates[world.random(candidates.len() as i32) as usize];
        let target: BlockPos = dir::step(at, face);
        let left: i32 = insert(world, target, dir::reverse(face), &whole, false);
        if left == whole.count || left <= 0
        {
            whole.count = left;
            return whole;
        }

        whole.count = left;
        at = target;
    }
}

// the two ways addToRandomInventory lists a neighbour, so a special inventory that also joins counts twice: as a
// special inventory asked from the unknown side, and as any joined inventory with room
fn takers(world: World, at: BlockPos, face: i32, whole: &WholeStack) -> [bool; 2]
{
    let target: BlockPos = dir::step(at, face);
    let side: i32 = dir::reverse(face);
    if crate::transport::isPipe(world, target)
    {
        return [false; 2];
    }

    let special: bool = !plain(world, target, side)
        && world.insertWhole(target, dir::UNKNOWN, whole.clone(), true).is_ok_and(|left| left < whole.count);
    let joined: bool = world.capabilities(target, side) & capability::ITEMS != 0
        && crate::machines::connected(world, at, target)
        && insert(world, target, side, whole, true) < whole.count;
    [special, joined]
}

// a machine's product: inventories next to it first, then a pipe, then thrown out of the top
pub(crate) fn output(world: World, pos: BlockPos, stack: ItemStack)
{
    let Some(whole) = whole(&stack)
    else
    {
        warn(&format!("a machine at {pos:?} made an item with no name"));
        return;
    };

    let left: WholeStack = toInventories(world, pos, whole, dir::UNKNOWN);
    if left.count <= 0
    {
        return;
    }

    if crate::transport::toRandomPipe(world, pos, dir::UNKNOWN, &left)
    {
        return;
    }

    eject(world, pos, left);
}

// Utils.breakBlock: the block drops what it would when mined, then turns to air
pub(crate) fn breakBlock(world: World, pos: BlockPos)
{
    if !world.is(pos, AIR)
        && let Err(error) = world.dropBlockItems(pos, world.block(pos), world.meta(pos))
    {
        warn(&format!("could not drop the block at {pos:?}: {error}"));
    }

    if let Err(error) = world.clear(pos)
    {
        warn(&format!("could not clear {pos:?}: {error}"));
    }
}

// the slots BuildCraft reaches in a two or three slot inventory from a face, a furnace's layout; None for any other
fn smallSlots(size: i32, face: i32, inserting: bool) -> Option<Vec<i32>>
{
    let vertical: bool = face == dir::UP || face == dir::DOWN;

    match size
    {
        2 => Some(vec![if vertical { 0 } else { 1 }]),
        3 if inserting => Some(match face
        {
            dir::UP => vec![0],
            dir::DOWN => vec![1],
            _ => Vec::new(),
        }),
        3 => Some(vec![match face
        {
            dir::UP => 0,
            dir::DOWN => 1,
            _ => 2,
        }]),
        _ => None,
    }
}

pub(crate) fn plain(world: World, pos: BlockPos, face: i32) -> bool
{
    world.capabilities(pos, face) & capability::HANDLER == 0
}

// Utils.getInventory: a chest joined with the last neighbouring chest found west, east, north then south, its own
// slots first whichever side the other half is on
pub(crate) fn slotsOf(world: World, pos: BlockPos) -> Vec<(BlockPos, i32)>
{
    const CHEST: &str = "minecraft:chest";
    const SIDES: [i32; 4] = [dir::WEST, dir::EAST, dir::NORTH, dir::SOUTH];

    let own = |at: BlockPos| (0..world.inventorySize(at)).map(move |slot| (at, slot));
    let mut slots: Vec<(BlockPos, i32)> = own(pos).collect();

    if world.is(pos, CHEST)
        && let Some(other) = SIDES.iter().map(|face| dir::step(pos, *face)).rfind(|at| world.is(*at, CHEST))
    {
        slots.extend(own(other));
    }

    slots
}

// the slots BuildCraft reaches through a face of a plain inventory
fn reach(world: World, pos: BlockPos, face: i32, inserting: bool) -> Vec<(BlockPos, i32)>
{
    match smallSlots(world.inventorySize(pos), face, inserting)
    {
        Some(slots) => slots.into_iter().map(|slot| (pos, slot)).collect(),
        None => slotsOf(world, pos),
    }
}

// StackUtil.checkAvailableSlot: a special inventory answers itself, a plain one takes the stack an item at a time,
// joining the first equal stack with room before the first empty slot
// the whole calls put a stack with its components and join it only onto the same item with the same components
pub(crate) fn insert(world: World, pos: BlockPos, face: i32, whole: &WholeStack, simulate: bool) -> i32
{
    if !plain(world, pos, face)
    {
        return over(world.insertWhole(pos, face, whole.clone(), simulate), whole.count, pos);
    }

    let view: ItemStack = ItemStack::ofWhole(whole);
    let mut left: i32 = whole.count;

    for joining in [true, false]
    {
        for (at, slot) in reach(world, pos, face, true)
        {
            if left <= 0
            {
                break;
            }

            let open: bool = match world.tileSlot(at, slot)
            {
                Some(held) => joining && same(&held, &view),
                None => !joining,
            };
            // the face rule picks the slots and the slot's own rule and the output rule drop some of them
            if !open || !world.slotAccepts(at, slot, &view)
            {
                continue;
            }

            let part: WholeStack = WholeStack { count: left, ..whole.clone() };
            left = over(putWhole(StackRef::Tile { world: world.dimension, pos: at, slot }, part, simulate), left, at);
        }
    }

    left
}

// what an insert left over, all of it when the call failed
fn over(result: Result<i32>, offered: i32, pos: BlockPos) -> i32
{
    result.unwrap_or_else(|error|
    {
        warn(&format!("could not insert items at {pos:?}: {error}"));
        offered
    })
}

fn same(first: &ItemStack, second: &ItemStack) -> bool
{
    first.item.id().ok() == second.item.id().ok() && first.damage == second.damage
}

// TileWoodenPipe.checkExtract: a special inventory gives what it gives, a plain one its first filled slot BuildCraft
// reaches; pay sizes the take from what the slot holds
pub(crate) fn extract(world: World, pos: BlockPos, face: i32, mut pay: impl FnMut(i32) -> i32) -> Option<WholeStack>
{
    if !plain(world, pos, face)
    {
        // only BuildCraft's own blocks were an ISpecialInventory that gave for free so another mod's handler pays
        if crate::core::ours(world, pos)
        {
            return taken(world.extractWhole(pos, face, None, i32::MAX, false), pos);
        }

        let offered: WholeStack = taken(world.extractWhole(pos, face, None, i32::MAX, true), pos)?;
        let count: i32 = pay(offered.count).clamp(0, offered.count);
        if count <= 0
        {
            return None;
        }

        return taken(world.extractWhole(pos, face, None, count, false), pos);
    }

    let small: bool = smallSlots(world.inventorySize(pos), face, false).is_some();
    let slots: Vec<(BlockPos, i32)> = reach(world, pos, face, false);
    // a small inventory looks only at its one slot, a large one at its first filled slot
    let (at, slot, held): (BlockPos, i32, ItemStack) = if small
    {
        let (at, slot): (BlockPos, i32) = *slots.first()?;
        (at, slot, world.tileSlot(at, slot).filter(|held| held.count > 0)?)
    }
    else
    {
        slots.into_iter().find_map(|(at, slot)|
        {
            world.tileSlot(at, slot).filter(|held| held.count > 0).map(|held| (at, slot, held))
        })?
    };

    let count: i32 = pay(held.count).clamp(0, held.count);
    if count <= 0
    {
        return None;
    }

    taken(takeWhole(StackRef::Tile { world: world.dimension, pos: at, slot }, count, false), at)
}

// what a take answered, nothing when the call failed
fn taken(result: Result<Option<WholeStack>>, pos: BlockPos) -> Option<WholeStack>
{
    result.unwrap_or_else(|error|
    {
        warn(&format!("could not take items at {pos:?}: {error}"));
        None
    })
}
