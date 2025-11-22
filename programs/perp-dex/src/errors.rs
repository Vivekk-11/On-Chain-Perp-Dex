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

    #[msg("Request Queue is empty")]
    RequestQueueIsEmpty,

    #[msg("Event Queue is full")]
    EventQueueIsFull,

    #[msg("Event Queue is empty")]
    EventQueueIsEmpty,

    #[msg("Slab is full")]
    SlabFull,

    #[msg("Order Id Should be Equal!")]
    OrderIdMismatch,

    #[msg("User Pubkey Should be Equal!")]
    UserPubkeyMismatch,

    #[msg("Side in params does not match side in request queue item")]
    SideMismatch,

    #[msg("Order type in params does not match type in request queue item")]
    OrderTypeMismatch,

    #[msg("User has too many orders!")]
    TooManyOrders,

    #[msg("Insurance fund doesn't have enough balance!")]
    InsufficientInsurance,

    #[msg("User didn't have enough locked balance!")]
    InsufficientLockedBalance,

    #[msg("Invalid Maker!")]
    InvalidMaker,
}
