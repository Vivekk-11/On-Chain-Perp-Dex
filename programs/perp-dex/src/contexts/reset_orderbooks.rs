use crate::state::market::{LongOrderbook, Market, ShortOrderbook};
use anchor_lang::prelude::*;

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
#[instruction(symbol: String)]
pub struct ResetOrderBooks<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"market", symbol.as_bytes()],
        bump
    )]
    pub market: Account<'info, Market>,

    #[account(
        mut,
        seeds = [b"short-orderbook", market.key().as_ref()],
        bump
    )]
    pub short_orderbook: AccountLoader<'info, ShortOrderbook>,

    #[account(
        mut,
        seeds = [b"long-orderbook", market.key().as_ref()],
        bump
    )]
    pub long_orderbook: AccountLoader<'info, LongOrderbook>,
}
