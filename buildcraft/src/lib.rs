mod builders;
mod core;
mod energy;
mod factory;
mod machines;
mod transport;

use b173_api::prelude::*;

#[mod_main]
fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    core::register(ctx)?;
    transport::register(ctx)?;
    energy::register(ctx)?;
    factory::register(ctx)?;
    builders::register(ctx)
}
