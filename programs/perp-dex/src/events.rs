use anchor_lang::prelude::*;

#[event]
pub struct PlaceOrderEvent {
    pub order_id: u128,
    pub market: Pubkey,
    pub user: Pubkey,
    // TODO: might add something else too...
}
