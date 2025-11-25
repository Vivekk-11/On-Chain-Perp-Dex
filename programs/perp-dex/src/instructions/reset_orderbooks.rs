use anchor_lang::prelude::*;

use crate::contexts::reset_orderbooks::ResetOrderBooks;

pub fn handler(ctx: Context<ResetOrderBooks>, _market_symbol: String) -> Result<()> {
    let long_ob = &mut ctx.accounts.long_orderbook.load_mut()?;
    long_ob.clear();

    let short_ob = &mut ctx.accounts.short_orderbook.load_mut()?;
    short_ob.clear();

    Ok(())
}
