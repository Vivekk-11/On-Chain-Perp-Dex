use anchor_lang::prelude::*;

use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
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
        seeds = [b"long-orderbook", market.key().as_ref()],
        space = 8 + std::mem::size_of::<LongOrderbook>(),
        bump
    )]
    pub long_orderbook: AccountLoader<'info, LongOrderbook>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"short-orderbook", market.key().as_ref()],
        space = 8 + std::mem::size_of::<ShortOrderbook>(),
        bump
    )]
    pub short_orderbook: AccountLoader<'info, ShortOrderbook>,

    pub system_program: Program<'info, System>,
}
