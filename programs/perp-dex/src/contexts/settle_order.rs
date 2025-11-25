use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
    queue::{EventQueue, Side},
    user::{OrderStatus, Position, User},
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
#[instruction(params: SettleOrderParams)]
pub struct SettleOrder<'info> {
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"market", params.market_symbol.as_bytes()],
        bump
    )]
    pub market: Account<'info, Market>,

    pub token_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"user", params.taker.as_ref()],
        bump
    )]
    pub taker: Account<'info, User>,

    #[account(
        mut,
        seeds = [b"user-position", taker.key().as_ref(), market.key().as_ref()],
        bump
    )]
    pub taker_positions: AccountLoader<'info, Position>,

    /// CHECK: I've to use UncheckedAccount because of 4 KB stack limit on BPF :(
    #[account(mut)]
    pub taker_ata: UncheckedAccount<'info>,

    /// CHECK: I've to use UncheckedAccount because of 4 KB stack limit on BPF :(
    #[account(mut)]
    pub maker: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = maker
    )]
    pub maker_ata: Account<'info, TokenAccount>,

    /// CHECK: I've to use UncheckedAccount because of 4 KB stack limit on BPF :(
    #[account(mut)]
    pub maker_positions: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"event-queue"],
        bump
    )]
    pub event_queue: AccountLoader<'info, EventQueue>,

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

    #[account(
        mut,
        token::mint = token_mint,
        token::authority = global_config,
        seeds = [b"insurance-fund", global_config.key().as_ref()],
        bump
    )]
    pub insurance_fund: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct SettleOrderParams {
    pub market_symbol: String,
    pub taker: Pubkey,
    pub taker_order_id: u128,
    pub maker: Pubkey,
    pub maker_order_id: u128,
    pub side: Side,
    pub taker_order_status: OrderStatus,
    pub maker_order_status: OrderStatus,
}
