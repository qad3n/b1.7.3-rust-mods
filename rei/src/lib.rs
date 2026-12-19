mod catalog;
mod cheat;
mod config;
mod display;
mod overlay;
mod spawner;
mod transfer;

use b173_api::prelude::*;

#[mod_main]
fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    config::register(ctx)?;
    cheat::register(ctx)?;
    spawner::register(ctx)?;
    transfer::register(ctx)?;
    overlay::register(ctx)
}
