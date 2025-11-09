use anchor_lang::prelude::*;

use crate::state::global_config::MAX_REQUEST_QUEUE;

#[account]
#[derive(InitSpace)]
pub struct RequestQueue {
    head: u16,
    tail: u16,
    capacity: u16,
    items: [RequestItem; MAX_REQUEST_QUEUE],
}

#[account]
#[derive(InitSpace)]
pub struct EventQueue {
    head: u16,
    tail: u16,
    capacity: u16,
    items: [RequestItem; MAX_REQUEST_QUEUE], //TODO: need to change the item type, it's not same as request queue item
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize, InitSpace)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize, InitSpace)]
pub enum Type {
    Limit,
    Market,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace)]
pub struct RequestItem {
    #[max_len(32)]
    order_id: String,
    side: Side,
    order_type: Type,
    initial_margin: u64,
    leverage: u8,
    quantity: u8,
}
