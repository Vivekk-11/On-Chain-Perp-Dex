use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
    queue::{EventQueue, RequestQueue, Side, Type},
    user::{Position, User},
};
use anchor_lang::prelude::*;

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
