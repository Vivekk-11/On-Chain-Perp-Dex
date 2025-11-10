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
    QueueIsFull,
}
