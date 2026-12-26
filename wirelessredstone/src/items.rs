use crate::blocks::{self, Kind};
use crate::screens;
use b173_api::prelude::*;
use b173_api::world::{Player, World};

pub(crate) const REMOTE: &str = "remote";
pub(crate) const CONFIGURATOR: &str = "power_configurator";
pub(crate) const SNIFFER: &str = "sniffer";
pub(crate) const TRIANGULATOR: &str = "triangulator";
pub(crate) const FREQ: &str = "wirelessredstone:freq";

const USES: i32 = 64;

// player position rounded like the source
fn standing(player: Player) -> Option<BlockPos>
{
    let [x, y, z] = player.info()?.pos;
    Some(BlockPos { x: x.round() as i32, y: y.round() as i32, z: z.round() as i32 })
}

fn open(player: Player, screen: &str, pos: Option<BlockPos>)
{
    if let Err(error) = player.openScreen(screen, pos, Vec::new())
    {
        warn(&format!("open {screen} screen: {error:?}"));
    }
}

fn wear(player: Player) -> Use
{
    if let Err(error) = player.damageHeld(1)
    {
        warn(&format!("wear held tool: {error:?}"));
    }

    Use::Done(player.held())
}

struct Remote;

impl Remote
{
    fn useAt(world: World, player: Player, stack: ItemStack, pos: Option<BlockPos>) -> Use
    {
        if !world.isAuthority()
        {
            return Use::Done(Some(stack));
        }

        open(player, screens::REMOTE, pos);
        wear(player)
    }
}

#[item_behavior]
impl ItemBehavior for Remote
{
    fn onRightClick(&self, world: World, player: Player, stack: ItemStack) -> Use
    {
        Self::useAt(world, player, stack, standing(player))
    }

    fn onUseOnBlock(&self, world: World, player: Player, stack: ItemStack, pos: BlockPos, _face: i32) -> Use
    {
        Self::useAt(world, player, stack, Some(pos))
    }
}

struct Configurator;

#[item_behavior]
impl ItemBehavior for Configurator
{
    fn onUseOnBlock(&self, world: World, player: Player, stack: ItemStack, pos: BlockPos, _face: i32) -> Use
    {
        if blocks::kindAt(world, pos) != Some(Kind::Receiver)
        {
            return Use::Pass;
        }

        if !world.isAuthority()
        {
            return Use::Done(Some(stack));
        }

        open(player, screens::CONFIGURATOR, Some(pos));
        wear(player)
    }
}

struct Sniffer;

#[item_behavior]
impl ItemBehavior for Sniffer
{
    fn onRightClick(&self, world: World, player: Player, stack: ItemStack) -> Use
    {
        if world.isAuthority()
        {
            open(player, screens::SNIFFER, None);
        }

        Use::Done(Some(stack))
    }
}

struct Triangulator;

impl Triangulator
{
    fn useAt(world: World, player: Player, stack: ItemStack) -> Use
    {
        if world.isAuthority()
        {
            open(player, screens::TRIANGULATOR, None);
        }

        Use::Done(Some(stack))
    }
}

#[item_behavior]
impl ItemBehavior for Triangulator
{
    fn onRightClick(&self, world: World, player: Player, stack: ItemStack) -> Use { Self::useAt(world, player, stack) }

    fn onUseOnBlock(&self, world: World, player: Player, stack: ItemStack, _pos: BlockPos, _face: i32) -> Use
    {
        Self::useAt(world, player, stack)
    }
}

fn tool(texture: &str, uses: Option<i32>) -> ItemSpecBuilder
{
    let mut spec: ItemSpecBuilder = ItemSpecBuilder::new().texture(texture).maxStack(1);

    if let Some(uses) = uses
    {
        spec = spec.maxDamage(uses);
    }

    spec.m_spec.full3d = Some(true);
    spec
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.items().register(REMOTE, tool("wirelessredstone:item/remote", Some(USES)).behavior(Remote))?;
    ctx.items()
        .register(CONFIGURATOR, tool("wirelessredstone:item/power_configurator", Some(USES)).behavior(Configurator))?;
    ctx.items().register(SNIFFER, tool("wirelessredstone:item/sniffer", None).behavior(Sniffer))?;
    ctx.items().register(TRIANGULATOR, tool("wirelessredstone:item/triangulator", None).behavior(Triangulator))?;
    Ok(())
}
