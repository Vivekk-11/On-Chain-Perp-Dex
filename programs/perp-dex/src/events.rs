use anchor_lang::prelude::*;

use crate::state::{queue::Side, user::OrderStatus};

#[event]
pub struct PlaceOrderEvent {
    pub order_id: u128,
    pub market: Pubkey,
    pub user: Pubkey,
}

#[event]
pub struct SettleOrderEvent {
    pub market_symbol: [u8; 16],
    pub taker: Pubkey,
    pub taker_order_id: u128,
    pub maker: Option<Pubkey>,
    pub maker_order_id: Option<u128>,
    pub side: Side,
    pub taker_order_status: OrderStatus,
    pub maker_order_status: Option<OrderStatus>,
}
