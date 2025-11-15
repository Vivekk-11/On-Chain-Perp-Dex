use anchor_lang::prelude::*;

use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
};

#[derive(Accounts)]
#[instruction(symbol: String)]
pub struct InitializeMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"global-config"],
        bump
    )]
    pub global_config: Account<'info, GlobalConfig>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"market", symbol.as_bytes()],
        space = 8 + Market::INIT_SPACE,
        bump
    )]
    pub market: Account<'info, Market>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"long-orderbook", symbol.as_bytes()],
        space = 8 + LongOrderbook::INIT_SPACE,
        bump
    )]
    pub long_orderbook: Account<'info, LongOrderbook>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"short-orderbook", symbol.as_bytes()],
        space = 8 + ShortOrderbook::INIT_SPACE,
        bump
    )]
    pub short_orderbook: Account<'info, ShortOrderbook>,

    pub system_program: Program<'info, System>,
}
