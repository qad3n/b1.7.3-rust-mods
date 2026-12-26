use crate::names::{self, block, item};
use b173_api::prelude::*;

const PLACED: &str = "placed";
const DUNGEON: &str = "dungeon";

pub(crate) fn tracked(spec: BlockSpecBuilder, marked: bool) -> BlockSpecBuilder
{
    let spec: BlockSpecBuilder = if marked
    {
        spec.property(Property::bool(DUNGEON))
    }
    else
    {
        spec
    };
    spec.property(Property::bool(PLACED))
}

const AMBER_MIN: i32 = 1;
const AMBER_SPREAD: i32 = 2;
const ONCE: i32 = 1;
const TWICE: i32 = 2;

fn holds(player: Player, name: &str) -> bool { player.held().is_some_and(|stack| stack.item.is(name)) }

fn skyroot(class: &str) -> String { format!("skyroot_{class}") }

fn natural(ctx: &BlockCtx) -> bool { ctx.stateAt().is_some_and(|state| !state.flag(PLACED) && !state.flag(DUNGEON)) }

fn drop(ctx: &BlockCtx, times: i32)
{
    for _ in 0..times
    {
        let _ = ctx.world().dropBlockItems(ctx.pos(), ctx.block(), i32::from(ctx.meta()));
    }
}

fn placedByPlayer(ctx: &mut BlockCtx, entity: Entity)
{
    if ctx.isAuthority() && entity.info().is_some_and(|info| info.player.is_some())
    {
        names::setProperty(ctx, PLACED, true);
    }
}

pub(crate) fn doubled(ctx: &mut BlockCtx, player: Player, class: &str)
{
    let twice: bool = natural(ctx) && holds(player, &skyroot(class));
    drop(ctx, if twice { TWICE } else { ONCE });
}

pub(crate) fn placed(ctx: &mut BlockCtx, entity: Entity) { placedByPlayer(ctx, entity) }

pub(crate) struct DoubleDrop
{
    pub m_tool: &'static str,
}

#[block_behavior]
impl BlockBehavior for DoubleDrop
{
    fn onPlacedBy(&self, ctx: &mut BlockCtx, entity: Entity) { placedByPlayer(ctx, entity) }

    fn onHarvest(&self, ctx: &mut BlockCtx, player: Player) { doubled(ctx, player, self.m_tool) }
}

pub(crate) struct Ore;

#[block_behavior]
impl BlockBehavior for Ore
{
    fn onHarvest(&self, ctx: &mut BlockCtx, player: Player)
    {
        drop(
            ctx,
            if holds(player, &skyroot("pickaxe"))
            {
                TWICE
            }
            else
            {
                ONCE
            },
        );
    }
}

pub(crate) struct Log;

#[block_behavior]
impl BlockBehavior for Log
{
    fn onPlacedBy(&self, ctx: &mut BlockCtx, entity: Entity) { placedByPlayer(ctx, entity) }

    fn onHarvest(&self, ctx: &mut BlockCtx, player: Player)
    {
        let world: World = ctx.world();
        let strong: bool = player.held().is_some_and(|stack| stack.item.tagged(crate::tags::AMBER_AXES));
        if strong && ctx.is(block::GOLDEN_OAK_LOG)
        {
            let amber: i32 = AMBER_MIN + world.random(AMBER_SPREAD);
            let pos: BlockPos = ctx.pos();
            let _ = world.spawnItem(
                [f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)],
                ItemStack::of(item::GOLDEN_AMBER, amber),
            );
        }

        let twice: bool = natural(ctx) && holds(player, &skyroot("axe"));
        drop(ctx, if twice { TWICE } else { ONCE });
    }
}
