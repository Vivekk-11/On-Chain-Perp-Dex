use crate::state::queue::{Side, Type};
use anchor_lang::prelude::*;
use bytemuck::{Pod, Zeroable};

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

#[repr(C, packed)]
pub struct Order {
    pub order_id: u128,
    pub qty: u64,
    pub price: u64,
    pub ts: i64,
    pub side: Side,
    pub order_type: Type,
    pub status: OrderStatus,
}

impl Copy for Order {}
impl Clone for Order {
    fn clone(&self) -> Self {
        *self
    }
}

unsafe impl Pod for Order {}
unsafe impl Zeroable for Order {}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace, Copy, Default, PartialEq, Eq)]
pub enum OrderStatus {
    #[default]
    Success,
    PartialFill,
    Pending,
    Failed,
    Cancelled,
}
