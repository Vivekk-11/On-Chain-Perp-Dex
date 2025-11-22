use crate::errors::ErrorCode;
use crate::events::SettleOrderEvent;
use crate::state::{global_config::MAX_REQUEST_QUEUE, user::OrderStatus};
use anchor_lang::prelude::*;
use bytemuck::{Pod, Zeroable};

#[zero_copy]
#[repr(C)]
pub struct RequestQueueHeader {
    pub next_sequence_number: u64,
    pub count: u16,
    pub head: u16,
    pub tail: u16,
    pub capacity: u16,
}

#[zero_copy]
#[repr(C)]
pub struct EventQueueHeader {
    pub count: u16,
    pub head: u16,
    pub tail: u16,
    pub capacity: u16,
}

#[derive(Clone, Copy, Default, AnchorSerialize, AnchorDeserialize, Debug, PartialEq)]
#[repr(u8)]
pub enum Side {
    #[default]
    Long = 0,
    Short = 1,
}

unsafe impl Pod for Side {}
unsafe impl Zeroable for Side {}

#[derive(Clone, Copy, Default, AnchorSerialize, AnchorDeserialize, Debug, PartialEq)]
#[repr(u8)]
pub enum Type {
    #[default]
    Limit = 0,
    Market = 1,
}

unsafe impl Pod for Type {}
unsafe impl Zeroable for Type {}

#[repr(C, packed)]
#[zero_copy]
pub struct RequestItem {
    pub order_id: u128,
    pub owner: Pubkey,
    pub initial_margin: u64,
    pub leverage: u64,
    pub ts: u64,
    pub side: Side,
    pub order_type: Type,
    pub market_symbol: [u8; 16],
}

#[repr(C, packed)]
#[zero_copy]
pub struct FillEvent {
    pub taker_order_id: u128,
    pub maker_order_id: u128,

    pub taker: Pubkey,
    pub maker: Pubkey,

    pub price: u64,
    pub qty: u64,
    pub taker_margin: u64,
    pub taker_leverage: u64,
    pub maker_margin: u64,
    pub maker_leverage: u64,

    pub taker_order_status: OrderStatus,
    pub maker_order_status: OrderStatus,
    pub side: Side,
    pub order_type: Type,
    pub market_symbol: [u8; 16],
    pub has_maker: u8,
}

#[account(zero_copy)]
#[repr(C, packed)]
pub struct RequestQueue {
    pub header: RequestQueueHeader,
    pub items: [RequestItem; MAX_REQUEST_QUEUE],
}

#[account(zero_copy)]
#[repr(C, packed)]
pub struct EventQueue {
    pub header: EventQueueHeader,
    pub items: [FillEvent; MAX_REQUEST_QUEUE],
}

impl EventQueue {
    pub fn add_fill(&mut self, fill_event: FillEvent, market_symbol: &[u8; 16]) -> Result<()> {
        require!(
            self.header.count < self.header.capacity,
            ErrorCode::EventQueueIsFull
        );

        let tail_index = self.header.tail as usize;
        self.items[tail_index] = fill_event;

        self.header.tail = (self.header.tail + 1) % self.header.capacity;
        self.header.count += 1;

        emit!(SettleOrderEvent {
            market_symbol: *market_symbol,
            taker_order_id: fill_event.taker_order_id,
            taker: fill_event.taker,
            maker_order_id: if fill_event.has_maker == 1 {
                Some(fill_event.maker_order_id)
            } else {
                None
            },
            maker: if fill_event.has_maker == 1 {
                Some(fill_event.maker)
            } else {
                None
            },
            side: fill_event.side,
            taker_order_status: fill_event.taker_order_status,
            maker_order_status: if fill_event.has_maker == 1 {
                Some(fill_event.maker_order_status)
            } else {
                None
            },
        });

        Ok(())
    }
}
