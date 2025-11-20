use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::state::{
    global_config::GlobalConfig,
    queue::{EventQueue, RequestQueue},
};

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct InitializeGlobalConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub token_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        seeds = [b"global-config"],
        bump,
        space = 8 + GlobalConfig::INIT_SPACE
    )]
    pub global_config: Account<'info, GlobalConfig>,

    #[account(
        init,
        payer = admin,
        token::mint = token_mint,
        token::authority = global_config,
        seeds = [b"margin-pool", global_config.key().as_ref()],
        bump
    )]
    pub margin_pool: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = admin,
        token::mint = token_mint,
        token::authority = global_config,
        seeds = [b"insurance-fund", global_config.key().as_ref()],
        bump
    )]
    pub insurance_fund: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = admin,
        token::mint = token_mint,
        token::authority = global_config,
        seeds = [b"fee-vault", global_config.key().as_ref()],
        bump
    )]
    pub fee_vault: Account<'info, TokenAccount>,

    // TODO: Maybe change from initializing to mutating? Cant create an account with huge bytes (more than 10 kb) from CPI!
    #[account(
        init,
        payer = admin,
        seeds = [b"request-queue"],
        bump,
        space = 8 + std::mem::size_of::<RequestQueue>()
    )]
    pub request_queue: AccountLoader<'info, RequestQueue>,

    // TODO: Maybe change from initializing to mutating? Cant create an account with huge bytes (more than 10 kb) from CPI!
    #[account(
        init,
        payer = admin,
        seeds = [b"event-queue"],
        bump,
        space = 8 + std::mem::size_of::<EventQueue>()
    )]
    pub event_queue: AccountLoader<'info, EventQueue>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
