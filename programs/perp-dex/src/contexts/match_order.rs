use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
    queue::{EventQueue, RequestQueue, Side, Type},
    user::{Position, User},
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
#[instruction(params: MatchOrderParams)]
pub struct MatchOrder<'info> {
    pub off_chain_cranker: Signer<'info>,

    #[account(
        mut,
        seeds = [b"market", params.market_symbol.as_bytes()],
        bump
    )]
    pub market: Account<'info, Market>,

    #[account(mut)]
    pub token_mint: Account<'info, Mint>,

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
        seeds = [b"user", params.user_pubkey.as_ref()],
        bump
    )]
    pub user: Account<'info, User>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
    )]
    pub user_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"user-position", user.key().as_ref(), market.key().as_ref()],
        bump
    )]
    pub user_positions: AccountLoader<'info, Position>,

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

    #[account(
        mut,
        seeds = [b"request-queue"],
        bump
    )]
    pub request_queue: AccountLoader<'info, RequestQueue>,

    #[account(
        mut,
        seeds = [b"event-queue"],
        bump
    )]
    pub event_queue: AccountLoader<'info, EventQueue>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct MatchOrderParams {
    pub market_symbol: String,
    pub user_pubkey: Pubkey,
    pub order_id: u128,
    pub side: Side,
    pub order_type: Type,
    pub position_size: u128,
    pub ts: u64,
}
