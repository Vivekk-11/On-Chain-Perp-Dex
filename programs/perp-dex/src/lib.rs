#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;
mod accounts;
mod instructions;
mod state;
mod errors;
use crate::accounts::{initialize_config::InitializeGlobalConfig, initialize_user::InitializeUser, user_deposit::UserDeposit};

declare_id!("BjFRKRUVJjtv8BsaLW8rnJtMt7pus7LzK2ARBdsuEo8H");

pub mod perp_dex {

    use super::*;

    pub fn initialize_global(
        ctx: Context<InitializeGlobalConfig>,
        trading_paused: bool,
        taker_fee_bps: u16,
        maker_rebate_bps: u16,
        liq_penalty_bps: u16,
        oracle_band_bps: u16,
        funding_interval_secs: u32,
    ) -> Result<()> {
        instructions::initialize_global::handler(
            ctx,
            trading_paused,
            taker_fee_bps,
            maker_rebate_bps,
            liq_penalty_bps,
            oracle_band_bps,
            funding_interval_secs,
        )
    }

    pub fn initialize_user(ctx: Context<InitializeUser>, name: String) -> Result<()> {
        instructions::initialize_user::handler(ctx, name)
    }

    pub fn deposit(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
        instructions::user_deposit::handler(ctx, amount)
    }
}
