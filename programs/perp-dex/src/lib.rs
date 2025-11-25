#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;
mod contexts;
mod errors;
mod events;
mod helpers;
mod instructions;
mod state;
use contexts::cancel_order::*;
use contexts::initialize_config::*;
use contexts::initialize_market::*;
use contexts::initialize_user::*;
use contexts::match_order::*;
use contexts::place_order::*;
use contexts::reset_event_queue::*;
use contexts::reset_orderbooks::*;
use contexts::reset_request_queue::*;
use contexts::settle_order::*;
use contexts::user_deposit::*;

use crate::state::queue::{Side, Type};

declare_id!("BjFRKRUVJjtv8BsaLW8rnJtMt7pus7LzK2ARBdsuEo8H");

#[program]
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

    //TODO: should we add an update global config instruction too?

    pub fn initialize_user(ctx: Context<InitializeUser>, name: String) -> Result<()> {
        instructions::initialize_user::handler(ctx, name)
    }

    pub fn deposit(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
        instructions::user_deposit::handler(ctx, amount)
    }

    pub fn initialize_market(
        ctx: Context<InitializeMarket>,
        symbol: String,
        oracle_pubkey: Pubkey,
        oracle_last_price: u64,
        oracle_last_updated_ts: u64,
        required_im: u64,
        maintenance_margin: u64,
        cum_funding_long: u64,
        cum_funding_short: u64,
        tick_size: u64,
        step_size: u64,
        min_order_notional: u64,
    ) -> Result<()> {
        instructions::initialize_market::handler(
            ctx,
            symbol,
            oracle_pubkey,
            oracle_last_price,
            oracle_last_updated_ts,
            required_im,
            maintenance_margin,
            cum_funding_long,
            cum_funding_short,
            tick_size,
            step_size,
            min_order_notional,
        )
    }

    pub fn place_order(
        ctx: Context<PlaceOrder>,
        leverage: u64,
        margin: u64,
        market_symbol: String,
        limit_price: Option<u64>,
        side: Side,
        order_type: Type,
    ) -> Result<()> {
        instructions::place_order::handler(
            ctx,
            leverage,
            margin,
            market_symbol,
            limit_price,
            side,
            order_type,
        )
    }

    pub fn match_order(
        ctx: Context<MatchOrder>,
        match_order_params: MatchOrderParams,
    ) -> Result<()> {
        instructions::match_order::handler(ctx, match_order_params)
    }

    pub fn settle_order(
        ctx: Context<SettleOrder>,
        settle_order_params: SettleOrderParams,
    ) -> Result<()> {
        instructions::settle_order::handler(ctx, settle_order_params)
    }

    pub fn cancel_order(ctx: Context<CancelOrder>, params: CancelOrderParams) -> Result<()> {
        instructions::cancel_order::handler(ctx, params)
    }

    pub fn reset_request_queue(ctx: Context<ResetRequestQueue>) -> Result<()> {
        instructions::reset_request_queue::handler(ctx)
    }

    pub fn reset_event_queue(ctx: Context<ResetEventQueue>) -> Result<()> {
        instructions::reset_event_queue::handler(ctx)
    }

    pub fn reset_orderbooks(ctx: Context<ResetOrderBooks>, market_symbol: String) -> Result<()> {
        instructions::reset_orderbooks::handler(ctx, market_symbol)
    }

    // TODO: update market, only last oracle price and last oracle updated ts
}
