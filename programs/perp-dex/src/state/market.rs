use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Market {
    #[max_len(10)]
    pub symbol: String,
    pub oracle_pubkey: Pubkey,
    pub oracle_last_price: u64,
    pub oracle_last_updated_ts: u64,
    pub long: Pubkey,
    pub short: Pubkey,
    pub required_im: u64,
    pub maintenance_margin: u64,
    pub cum_funding_long: u64,
    pub cum_funding_short: u64,
    pub tick_size: u64,
    pub step_size: u64,
    pub min_order_notional: u64,
}

#[account]
#[derive(InitSpace)]
pub struct LongOrderbook {
    // TODO: add slab tree
}

#[account]
#[derive(InitSpace)]
pub struct ShortOrderbook {
    // TODO: add slab tree
} 
