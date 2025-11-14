use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid ATA")]
    InvalidATA,

    #[msg("Invalid Amount")]
    InvalidAmount,

    #[msg("Invalid Quantity")]
    InvalidQuantity,

    #[msg("Invalid Calculation")]
    InvalidCalculation,

    #[msg("Please Update Your Balance")]
    BalanceTooLow,

    #[msg("Please Update the margin")]
    InsufficientMargin,

    #[msg("Request Queue is full")]
    RequestQueueIsFull,

    #[msg("Event Queue is full")]
    EventQueueIsFull,

    #[msg("Slab is full")]
    SlabFull,

    #[msg("Order Id Should be Equal!")]
    OrderIdMismatch,

    #[msg("User Pubkey Should be Equal!")]
    UserPubkeyMismatch,
}
