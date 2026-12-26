pub(crate) mod area;
pub(crate) mod dir;
pub(crate) mod items;
pub(crate) mod power;
pub(crate) mod random;
pub(crate) mod render;
pub(crate) mod stacks;
pub(crate) mod state;

use b173_api::prelude::*;

pub(crate) const AIR: &str = "minecraft:air";
pub(crate) const SEARCH_BUDGET: i32 = 1024;

pub(crate) fn cells(world: World, min: [i32; 3], max: [i32; 3]) -> Option<BlockBox>
{
    match world.blocks(BlockPos::new(min[0], min[1], min[2]), BlockPos::new(max[0], max[1], max[2]))
    {
        Ok(cells) => Some(cells),
        Err(error) =>
        {
            warn(&format!("could not read the blocks from {min:?} to {max:?}: {error}"));
            None
        }
    }
}

pub(crate) fn ours(world: World, pos: BlockPos) -> bool
{
    nameOf(RegistryKind::Block, world.block(pos)).is_some_and(|name| name.namespace() == power::kind().namespace())
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.config().options([
        Setting::choice(power::FRAMEWORK, power::PNEUMATIC, &[power::PNEUMATIC, power::REDSTONE])
            .label("Power framework")
            .comment("pneumatic machines run on engines, redstone machines work once per redstone pulse")
            .restart(),
        Setting::bool(power::CONTINUOUS, false)
            .label("Continuous current")
            .comment("set to true for allowing machines to be driven by continuous current"),
    ])?;

    power::register(ctx)?;
    items::register(ctx)
}
