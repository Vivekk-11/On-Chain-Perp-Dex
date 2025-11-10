use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::state::{
    global_config::GlobalConfig,
    queue::{EventQueue, RequestQueue},
};

#[derive(Accounts)]
pub struct InitializeGlobalConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub token_mint: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = token_mint,
        associated_token::authority = global_config,
    )]
    pub margin_pool: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = token_mint,
        associated_token::authority = global_config
    )]
    pub insurance_fund: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = token_mint,
        associated_token::authority = global_config
    )]
    pub fee_vault: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"global-config"],
        bump,
        space = GlobalConfig::INIT_SPACE
    )]
    pub global_config: Account<'info, GlobalConfig>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"request-queue"],
        bump,
        space = RequestQueue::INIT_SPACE
    )]
    pub request_queue: Account<'info, RequestQueue>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"request-queue"],
        bump,
        space = EventQueue::INIT_SPACE
    )]
    pub event_queue: Account<'info, EventQueue>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
