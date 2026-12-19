use crate::catalog::{self, Key};
use crate::cheat;
use b173_api::prelude::*;

const CHANNEL: &str = "transfer";
const INVENTORY_SLOTS: i32 = 36;
// the 2 by 2 inventory grid holds a shapeless recipe of up to four items
const SMALL_GRID: usize = 2;
const SMALL_CELLS: usize = SMALL_GRID * SMALL_GRID;
const LARGE_GRID: usize = 3;
pub(crate) const MISSING: &str = "Not Enough Materials";

// a crafting recipe laid out in rows as it goes into the top left of a grid
#[derive(Serialize, Deserialize)]
pub(crate) struct Pattern
{
    m_width: usize,
    m_cells: Vec<Option<Key>>,
}

impl Pattern
{
    pub(crate) fn of(recipe: &RecipeView) -> Option<Self>
    {
        match &recipe.shape
        {
            RecipeShape::Shaped { width, inputs } => Some(Self
            {
                m_width: usize::try_from(*width).ok().filter(|width| *width > 0)?,
                m_cells: inputs.iter().map(|input| input.as_ref().map(Key::of)).collect(),
            }),

            RecipeShape::Shapeless { inputs } =>
            {
                let width: usize = if inputs.len() <= SMALL_CELLS
                {
                    SMALL_GRID
                }
                else
                {
                    LARGE_GRID
                };
                Some(Self { m_width: width, m_cells: inputs.iter().map(|input| Some(Key::of(input))).collect() })
            }

            RecipeShape::Smelting { .. } => None,
        }
    }

    fn fits(&self, side: i32) -> bool
    {
        let side: usize = usize::try_from(side).unwrap_or(0);
        self.m_width > 0 && self.m_width <= side && self.m_cells.len().div_ceil(self.m_width) <= side
    }

    fn needed(&self) -> Vec<Key> { self.m_cells.iter().flatten().copied().collect() }

    fn slot(&self, cell: usize, side: i32) -> i32 { (cell / self.m_width) as i32 * side + (cell % self.m_width) as i32 }
}

#[derive(Serialize, Deserialize)]
struct Request
{
    m_pattern: Pattern,
    // as many sets as the ingredients and their stack size allow instead of one
    m_all: bool,
}

// the inventory and the first cells of the open grid, the stacks a transfer can draw from
pub(crate) fn held(player: Player, side: i32) -> Vec<(Key, i32)>
{
    (0..INVENTORY_SLOTS)
        .filter_map(|slot| player.slot(slot))
        .chain((0..side * side).filter_map(|slot| player.gridSlot(slot)))
        .filter_map(|stack| Key::ofStack(&stack).map(|key| (key, stack.count)))
        .collect()
}

// none when the open window has no grid the recipe fits, else whether the items for one craft are there
pub(crate) fn ready(pattern: &Pattern) -> Option<bool>
{
    let player: Player = localPlayer()?;
    let side: i32 = player.grid();
    if !pattern.fits(side)
    {
        return None;
    }

    Some(catalog::covers(&held(player, side), &pattern.needed()))
}

pub(crate) fn send(pattern: Pattern, all: bool)
{
    cheat::post(CHANNEL, Target::Server, &Request { m_pattern: pattern, m_all: all });
}

fn onTransfer(request: Request, player: Player)
{
    if let Err(error) = fill(&request, player)
    {
        warn(&format!("transfer failed: {error}"));
        player.chat(MISSING);
    }
}

// the grid empties into the inventory first so the ingredients already in it count
fn fill(request: &Request, player: Player) -> Result<()>
{
    let pattern: &Pattern = &request.m_pattern;
    let side: i32 = player.grid();
    if !pattern.fits(side)
    {
        return Err("the recipe does not fit the open grid".into());
    }

    for slot in 0..side * side
    {
        if let Some(whole) = takeWhole(StackRef::Grid { player: player.id, slot }, i32::MAX, false)?
        {
            player.giveWhole(whole)?;
        }
    }

    let sets: i32 = sets(pattern, player, request.m_all);
    if sets == 0
    {
        return Err("not enough materials".into());
    }

    // exact damages go first so a wildcard cell never takes the stack an exact cell needs
    let mut order: Vec<(usize, Key)> =
        pattern.m_cells.iter().enumerate().filter_map(|(cell, key)| key.map(|key| (cell, key))).collect();
    order.sort_by_key(|(_, key)| key.wildcard());

    for (cell, key) in order
    {
        place(player, key, StackRef::Grid { player: player.id, slot: pattern.slot(cell, side) }, sets)?;
    }

    Ok(())
}

// the most sets the inventory covers, capped where one cell's stack would fill
fn sets(pattern: &Pattern, player: Player, all: bool) -> i32
{
    let needed: Vec<Key> = pattern.needed();
    let held: Vec<(Key, i32)> = held(player, 0);
    let limit: i32 = if all
    {
        needed.iter().map(|key| key.stack(1).info().map_or(1, |info| info.max_stack)).min().unwrap_or(1)
    }
    else
    {
        1
    };

    (1..=limit).take_while(|count| catalog::covers(&held, &needed.repeat(*count as usize))).last().unwrap_or(0)
}

// a wildcard cell keeps to the damage of the first stack it takes so later stacks still join it
fn place(player: Player, key: Key, cell: StackRef, count: i32) -> Result<()>
{
    let mut wanted: Key = key;
    let mut left: i32 = count;

    for slot in 0..INVENTORY_SLOTS
    {
        if left == 0
        {
            break;
        }

        let Some(have) = player.slot(slot).as_ref().and_then(Key::ofStack).filter(|have| wanted.accepts(*have))
        else
        {
            continue;
        };

        let moved: i32 = moveStack(StackRef::Inventory { player: player.id, slot }, cell, left)?;
        if moved > 0
        {
            wanted = have;
            left -= moved;
        }
    }

    Ok(())
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.channels().register::<Request>(CHANNEL, Direction::ToServer, onTransfer)
}
