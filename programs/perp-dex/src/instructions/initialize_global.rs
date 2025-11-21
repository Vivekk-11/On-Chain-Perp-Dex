use anchor_lang::prelude::*;

use crate::contexts::initialize_config::InitializeGlobalConfig;

pub fn handler(
    ctx: Context<InitializeGlobalConfig>,
    trading_paused: bool,
    taker_fee_bps: u16,
    maker_rebate_bps: u16,
    liq_penalty_bps: u16,
    oracle_band_bps: u16,
    funding_interval_secs: u32,
) -> Result<()> {
    let global_config = &mut ctx.accounts.global_config;
    let request_queue = &mut ctx.accounts.request_queue.load_init()?;
    let event_queue = &mut ctx.accounts.event_queue.load_init()?;

    global_config.admin = ctx.accounts.admin.key();
    request_queue.header.capacity = 1000;
    request_queue.header.count = 0;
    request_queue.header.head = 0;
    request_queue.header.tail = 0;
    request_queue.header.next_sequence_number = 0;

    event_queue.header.capacity = 1000;
    event_queue.header.count = 0;
    event_queue.header.head = 0;
    event_queue.header.tail = 0;

    global_config.trading_paused = trading_paused;
    global_config.taker_fee_bps = taker_fee_bps;
    global_config.maker_rebate_bps = maker_rebate_bps;
    global_config.liq_penalty_bps = liq_penalty_bps;
    global_config.oracle_band_bps = oracle_band_bps;
    global_config.funding_interval_secs = funding_interval_secs;

    Ok(())
}
