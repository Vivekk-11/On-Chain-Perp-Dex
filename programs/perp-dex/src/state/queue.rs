use crate::errors::ErrorCode;
use crate::events::SettleOrderEvent;
use crate::state::{global_config::MAX_REQUEST_QUEUE, user::OrderStatus};
use anchor_lang::prelude::*;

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
    pub header: EventQueueHeader,
    pub items: [FillEvent; MAX_REQUEST_QUEUE],
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize, InitSpace, Copy, Default)]
pub enum Side {
    #[default]
    Long,
    Short,
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize, InitSpace, Copy, Default)]
pub enum Type {
    #[default]
    Limit,
    Market,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace, Copy)]
pub struct RequestItem {
    pub order_id: u128,
    pub side: Side,
    pub order_type: Type,
    pub initial_margin: u64,
    pub leverage: u64,
    pub owner: Pubkey,
    pub market_symbol: u8,
    pub ts: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace)]
pub struct FillEvent {
    pub taker: Pubkey,
    pub taker_order_id: u128,
    pub maker: Option<Pubkey>,
    pub maker_order_id: Option<u128>,
    pub price: u64,
    pub qty: u64,
    pub side: Side,
    pub order_type: Type,
    pub taker_margin: u64,
    pub taker_leverage: u64,
    pub taker_order_status: OrderStatus,
    pub maker_order_status: Option<OrderStatus>,
    pub maker_margin: Option<u64>,
    pub maker_leverage: Option<u64>,
    pub market_symbol: u8,
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, InitSpace)]
pub struct EventQueueHeader {
    pub count: u16,
    pub head: u16,
    pub tail: u16,
    pub capacity: u16,
}

impl EventQueue {
    pub fn add_fill(&mut self, fill_event: FillEvent, market_symbol: &u8) -> Result<()> {
        require!(
            self.header.count < self.header.capacity,
            ErrorCode::EventQueueIsFull
        );

        let tail_index = self.header.tail as usize;
        self.items[tail_index] = fill_event;

        self.header.tail = (self.header.tail + 1) % self.header.capacity;
        self.header.count += 1;

        emit!(SettleOrderEvent {
            market_symbol: market_symbol.to_string(),
            taker_order_id: fill_event.taker_order_id,
            taker: fill_event.taker,
            maker_order_id: fill_event.maker_order_id,
            maker: fill_event.maker,
            side: fill_event.side,
            taker_order_status: fill_event.taker_order_status,
            maker_order_status: fill_event.maker_order_status,
        });

        Ok(())
    }
}
