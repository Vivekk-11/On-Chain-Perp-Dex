use anchor_lang::prelude::*;

use crate::state::global_config::MAX_REQUEST_QUEUE;

#[account]
#[derive(InitSpace)]
pub struct RequestQueue {
    pub header: RequestQueueHeader,
    pub items: [RequestItem; MAX_REQUEST_QUEUE],
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace)]
pub struct RequestQueueHeader {
    pub next_sequence_number: u64,
    pub count: u16,
    pub head: u16,
    pub tail: u16,
    pub capacity: u16,
}

#[account]
#[derive(InitSpace)]
pub struct EventQueue {
    head: u16,
    tail: u16,
    capacity: u16,
    items: [RequestItem; MAX_REQUEST_QUEUE], //TODO: need to change the item type, it's not same as request queue item
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize, InitSpace, Copy, Default)]
pub enum Side {
    #[default]
    Buy,
    Sell,
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize, InitSpace, Copy, Default)]
pub enum Type {
    #[default]
    Limit,
    Market,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace)]
pub struct RequestItem {
    pub order_id: u128,
    pub side: Side,
    pub order_type: Type,
    pub initial_margin: u64,
    pub leverage: u64,
    pub owner: Pubkey,
}
