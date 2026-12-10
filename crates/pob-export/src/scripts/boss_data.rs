//! `Scripts/bossData.lua`. Disabled upstream ("temporarily disabled due to
//! issues with game files": a `goto exit` precedes all work), so it writes nothing.

use anyhow::Result;

use crate::context::Ctx;

pub fn run(_ctx: &Ctx) -> Result<()> {
    Ok(())
}
