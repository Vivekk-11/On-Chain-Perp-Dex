use crate::state::queue::{Side, Type};
use anchor_lang::prelude::*;
use bytemuck::{Pod, Zeroable};

pub const MAX_ORDERS_IN_POSITION: usize = 50; // TODO: change this!

#[account]
#[derive(InitSpace)]
pub struct User {
    #[max_len(100)]
    pub name: String,
    pub user_ata: Pubkey,
    pub balance: u64,
    pub locked_balance: u64,
    pub owner: Pubkey,
}

#[repr(C, packed)]
#[zero_copy]
pub struct Order {
    pub order_id: u128,
    pub qty: u64,
    pub price: u64,
    pub ts: i64,
    pub side: Side,
    pub order_type: Type,
    pub status: OrderStatus,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum OrderStatus {
    #[default]
    Success = 0,
    PartialFill = 1,
    Pending = 2,
    Failed = 3,
    Cancelled = 4,
}

unsafe impl Pod for OrderStatus {}
unsafe impl Zeroable for OrderStatus {}

#[account(zero_copy)]
#[repr(C, packed)]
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
