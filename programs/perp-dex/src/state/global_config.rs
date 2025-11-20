use anchor_lang::prelude::*;

pub const MAX_REQUEST_QUEUE: usize = 50; // TODO: change this!
pub const MAX_ORDERS: usize = 50; // TODO: change this!

#[account]
#[derive(InitSpace)]
pub struct GlobalConfig {
    pub admin: Pubkey,
    pub trading_paused: bool,
    pub taker_fee_bps: u16,         // e.g., 6 bps
    pub maker_rebate_bps: u16,      // 0 for MVP
    pub liq_penalty_bps: u16,       // e.g., 150
    pub oracle_band_bps: u16,       // e.g., 200 (±2%)
    pub funding_interval_secs: u32, // 3600 (1h)
}
