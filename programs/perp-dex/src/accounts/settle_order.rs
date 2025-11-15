use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::state::{
    global_config::GlobalConfig,
    market::{LongOrderbook, Market, ShortOrderbook},
    queue::{EventQueue, Side},
    user::{OrderStatus, Position, User},
};

#[derive(Accounts)]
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
    pub taker_positions: Account<'info, Position>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = taker
    )]
    pub taker_ata: Account<'info, TokenAccount>,

    #[account(mut)]
    pub maker: UncheckedAccount<'info>,

    #[account(mut)]
    pub maker_ata: UncheckedAccount<'info>,

    #[account(mut)]
    pub maker_positions: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"event-queue"],
        bump
    )]
    pub event_queue: Account<'info, EventQueue>,

    #[account(
        mut,
        seeds = [b"long-orderbook", market.key().as_ref()],
        bump
    )]
    pub long_orderbook: Account<'info, LongOrderbook>,

    #[account(
        mut,
        seeds = [b"short-orderbook", market.key().as_ref()],
        bump
    )]
    pub short_orderbook: Account<'info, ShortOrderbook>,

    #[account(
        mut,
        seeds = [b"global-config"],
        bump  
    )]
    pub global_config: Account<'info, GlobalConfig>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token:: authority = global_config,
    )]
    pub margin_pool: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = global_config
    )]
    pub insurance_fund: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct SettleOrderParams {
    pub market_symbol: String,
    pub taker: Pubkey,
    pub taker_order_id: u128,
    pub maker: Option<Pubkey>,
    pub maker_order_id: Option<u128>,
    pub side: Side,
    pub taker_order_status: OrderStatus,
    pub maker_order_status: Option<OrderStatus>,
    pub is_close_position: bool,
}
