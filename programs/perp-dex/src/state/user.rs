use crate::state::queue::{Side, Type};
use anchor_lang::prelude::*;

pub const MAX_ORDERS_IN_POSITION: usize = 1024;

#[account]
#[derive(InitSpace)]
pub struct User {
    #[max_len(100)]
    pub name: String,
    pub user_ata: Pubkey,
    pub balance: u64,
    pub locked_balance: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub orders: [Order; MAX_ORDERS_IN_POSITION],
    pub next_order_idx: u8,
    pub total_orders_placed: u64,
    pub net_size: i64,
    pub average_entry_price: u64,
    pub total_margin: u64,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace, Copy, Default)]
pub struct Order {
    pub order_id: u128,
    pub qty: u64,
    pub price: u64,
    pub ts: i64,
    pub side: Side,
    pub order_type: Type,
    pub status: OrderStatus,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace, Copy, Default, PartialEq, Eq)]
pub enum OrderStatus {
    #[default]
    Success,
    PartialFill,
    Pending,
    Failed,
    Cancelled,
}
