use anchor_lang::prelude::*;

use crate::{contexts::initialize_market::InitializeMarket, state::market::NULL};

pub fn handler(
    ctx: Context<InitializeMarket>,
    symbol: String,
    oracle_pubkey: Pubkey,
    oracle_last_price: u64,
    oracle_last_updated_ts: u64,
    required_im: u64,
    maintenance_margin: u64,
    cum_funding_long: u64,
    cum_funding_short: u64,
    tick_size: u64,
    step_size: u64,
    min_order_notional: u64,
) -> Result<()> {
    let market = &mut ctx.accounts.market;
    let long_orderbook = &mut ctx.accounts.long_orderbook.load_init()?;
    let short_orderbook = &mut ctx.accounts.short_orderbook.load_init()?;

    long_orderbook.header.bump_index = 0;
    long_orderbook.header.free_head = NULL;
    long_orderbook.header.root = NULL;
    long_orderbook.header.leaf_count = 0;

    short_orderbook.header.bump_index = 0;
    short_orderbook.header.free_head = NULL;
    short_orderbook.header.root = NULL;
    short_orderbook.header.leaf_count = 0;

    market.long = ctx.accounts.long_orderbook.key();
    market.short = ctx.accounts.short_orderbook.key();
    market.symbol = symbol;
    market.oracle_pubkey = oracle_pubkey;
    market.oracle_last_price = oracle_last_price;
    market.oracle_last_updated_ts = oracle_last_updated_ts;
    market.required_im = required_im;
    market.maintenance_margin = maintenance_margin;
    market.cum_funding_long = cum_funding_long;
    market.cum_funding_short = cum_funding_short;
    market.tick_size = tick_size;
    market.step_size = step_size;
    market.min_order_notional = min_order_notional;

    Ok(())
}
