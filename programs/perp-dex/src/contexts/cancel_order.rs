use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
    queue::Side,
    user::{Position, User},
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
#[instruction(params: CancelOrderParams)]
pub struct CancelOrder<'info> {
    pub signer: Signer<'info>,
    pub token_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"user", signer.key().as_ref()],
        bump
    )]
    pub user: Account<'info, User>,

    #[account(
        mut,
        seeds = [b"user-position", user.key().as_ref(), market.key().as_ref()],
        bump
    )]
    pub user_positions: AccountLoader<'info, Position>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
    )]
    pub user_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"market", params.market_symbol.as_bytes()],
        bump
    )]
    pub market: Account<'info, Market>,

    #[account(
        mut,
        seeds = [b"long-orderbook", market.key().as_ref()],
        bump
    )]
    pub long_orderbook: AccountLoader<'info, LongOrderbook>,

    #[account(
        mut,
        seeds = [b"short-orderbook", market.key().as_ref()],
        bump
    )]
    pub short_orderbook: AccountLoader<'info, ShortOrderbook>,

    #[account(
        mut,
        seeds = [b"global-config"],
        bump
    )]
    pub global_config: Account<'info, GlobalConfig>,

    #[account(
        mut,
        token::mint = token_mint,
        token::authority = global_config,
        seeds = [b"margin-pool", global_config.key().as_ref()],
        bump
    )]
    pub margin_pool: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct CancelOrderParams {
    pub market_symbol: String,
    pub order_id: u128,
    pub side: Side,
}
