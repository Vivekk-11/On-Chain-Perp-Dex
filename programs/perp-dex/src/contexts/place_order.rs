use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::state::{
    global_config::GlobalConfig,
    market::Market,
    queue::RequestQueue,
    user::{Position, User},
};

#[derive(Accounts)]
#[instruction(leverage: u64, margin: u64, market_symbol: String)]
pub struct PlaceOrder<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    pub token_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"user", signer.key().as_ref()],
        bump
    )]
    pub user: Account<'info, User>,

    #[account(
        seeds = [b"market", market_symbol.as_bytes()],
        bump
    )]
    pub market: Account<'info, Market>,

    #[account(
        mut,
        seeds = [b"request-queue"],
        bump
    )]
    pub request_queue: AccountLoader<'info, RequestQueue>,

    #[account(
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

    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"user-position", user.key().as_ref(), market.key().as_ref()],
        space = 8 + std::mem::size_of::<Position>(),
        bump
    )]
    pub user_positions: AccountLoader<'info, Position>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
    )]
    pub user_ata: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
