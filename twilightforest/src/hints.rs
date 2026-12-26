use crate::hint_books::{AUTHOR, HINTS, Hint};
use crate::items::put;
use crate::world::features::Feature;
use b173_api::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

const KOBOLD: &str = "twilightforest:kobold";
const BOOK_ICON: &str = "minecraft:item/book";

mod tuning
{
    pub const COOLDOWN: i64 = 1200;
    pub const TRIES: i32 = 20;
    pub const SPREAD: i32 = 16;
    pub const RISE: i32 = 4;
    pub const HEADROOM: i32 = 2;
    pub const EYES: f64 = 0.85;
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub(crate) struct Notes
{
    pub m_book: Option<String>,
}

thread_local!
{
    static LAST: RefCell<HashMap<Option<Feature>, i64>> = RefCell::new(HashMap::new());
}

fn hintFor(feature: Feature) -> &'static Hint
{
    HINTS.iter().find(|hint| hint.m_feature == Some(feature)).unwrap_or(&HINTS[HINTS.len() - 1])
}

fn clear(world: World, pos: BlockPos) -> bool
{
    (0..tuning::HEADROOM).all(|dy|
    {
        let at: BlockPos = pos.offset(0, dy, 0);
        world.block(at) == 0
    }) && World::blockInfo(world.block(pos.offset(0, -1, 0))).solid
}

fn spot(world: World, player: &EntityInfo, pos: BlockPos) -> Option<BlockPos>
{
    let spread = |range: i32| world.random(range) - world.random(range);

    (0..tuning::TRIES).find_map(|_|
    {
        let at: BlockPos = pos.offset(spread(tuning::SPREAD), spread(tuning::RISE), spread(tuning::SPREAD));
        let eyes: [f64; 3] = [f64::from(at.x) + 0.5, f64::from(at.y) + tuning::EYES, f64::from(at.z) + 0.5];
        (clear(world, at) && world.rayTrace(eyes, player.pos, false).is_none()).then_some(at)
    })
}

pub(crate) fn trySpawn(world: World, player: Player, feature: Feature, pos: BlockPos)
{
    let now: i64 = world.time();
    let hint: &Hint = hintFor(feature);
    let last: i64 = LAST.with(|last| last.borrow().get(&hint.m_feature).copied().unwrap_or(i64::MIN / 2));
    if now >= last && now - last <= tuning::COOLDOWN
    {
        return;
    }
    let Some(info) = player.info()
    else
    {
        return;
    };
    let Some(at) = spot(world, &info, pos)
    else
    {
        return;
    };

    let center: [f64; 3] = [f64::from(at.x) + 0.5, f64::from(at.y), f64::from(at.z) + 0.5];
    let Some(kobold) = crate::entities::spawnAt(world, KOBOLD, center, 0.0)
    else
    {
        return;
    };

    if let Err(error) = kobold.setData(&Notes { m_book: Some(hint.m_item.to_owned()) })
    {
        warn(&format!("hint kobold notes: {}", error.0));
    }

    LAST.with(|last| last.borrow_mut().insert(hint.m_feature, now));
}

// chat replaces beta's missing written book screen
struct Book
{
    m_hint: &'static Hint,
}

#[item_behavior]
impl ItemBehavior for Book
{
    fn onRightClick(&self, world: World, player: Player, stack: ItemStack) -> Use
    {
        if world.isAuthority()
        {
            player.chat(&format!("§e{}§f by {AUTHOR}", self.m_hint.m_title));

            for page in self.m_hint.m_pages
            {
                for line in page.replace("§0", "§f").lines()
                {
                    player.chat(line);
                }
            }
        }

        Use::Done(Some(stack))
    }
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    for hint in &HINTS
    {
        put(
            ctx,
            hint.m_item,
            ItemSpecBuilder::new().name(hint.m_title).texture(BOOK_ICON).maxStack(1).behavior(Book { m_hint: hint }),
        )?;
    }

    loot(ctx)
}

fn loot(ctx: &mut RegisterCtx) -> Result<()>
{
    let mut pool: PoolBuilder = PoolBuilder::new(1, 1);

    for hint in &HINTS
    {
        let book: &'static str = hint.m_item;
        let condition: String = format!("carries/{book}");
        let carries = move |query: &LootQuery|
        {
            query.entity.is_some_and(|entity| entity.data::<Notes>().m_book.as_deref() == Some(book))
        };
        ctx.loot().condition(&condition, &format!("Carries {}", hint.m_title), carries)?;
        pool = pool.entry(book, 1, 1, 1)?.when(&condition)?;
    }

    ctx.loot().pool(LootTarget::Entity, KOBOLD, pool.m_spec)
}
