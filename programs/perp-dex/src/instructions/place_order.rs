use crate::errors::ErrorCode;
use crate::{
    contexts::place_order::PlaceOrder,
    events::PlaceOrderEvent,
    state::queue::{RequestItem, Side, Type},
};
use anchor_lang::prelude::*;
use anchor_spl::associated_token::get_associated_token_address;

pub fn handler(
    ctx: Context<PlaceOrder>,
    leverage: u64,
    margin: u64,
    market_symbol: u8,
    limit_price: Option<u64>,
    side: Side,
    order_type: Type,
) -> Result<()> {
    let market = &ctx.accounts.market;
    let user = &mut ctx.accounts.user;
    let request_queue = &mut ctx.accounts.request_queue.load_mut()?;

    // TODO: check tick size, step size and min order notional!
    // TODO: re-think about should we just lock the margin (and cut the margin from the balance) or not!

    let expected_ata = get_associated_token_address(&ctx.accounts.token_mint.key(), &user.key());

    let position_size = margin
        .checked_mul(leverage)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let margin_percentage = margin
        .checked_mul(10000)
        .ok_or(ErrorCode::InvalidCalculation)?
        .checked_div(position_size)
        .ok_or(ErrorCode::InvalidCalculation)?;

    require!(
        ctx.accounts.user_ata.key() == expected_ata,
        ErrorCode::InvalidATA
    );

    require!(user.balance >= margin, ErrorCode::BalanceTooLow);

    require!(
        margin_percentage >= market.required_im,
        ErrorCode::InsufficientMargin
    );

    let seq = request_queue.header.next_sequence_number as u128;

    let order_id = match order_type {
        Type::Limit => encode_order_id(limit_price.ok_or(ErrorCode::InvalidAmount)? as u128, seq),
        Type::Market => seq as u128,
    };

    let clock = Clock::get()?;
    let ts = clock.epoch;

    let request_item = RequestItem {
        owner: user.key(),
        initial_margin: margin,
        order_id,
        side,
        order_type,
        leverage,
        market_symbol,
        ts,
    };

    let tail_index = request_queue.header.tail as usize;

    require!(
        request_queue.header.count < request_queue.header.capacity,
        ErrorCode::RequestQueueIsFull
    );

    request_queue.items[tail_index] = request_item;

    request_queue.header.tail = (request_queue.header.tail + 1) % request_queue.header.capacity;

    request_queue.header.count += 1;
    request_queue.header.next_sequence_number += 1;

    user.locked_balance += margin;
    user.balance -= margin;

    emit!(PlaceOrderEvent {
        order_id,
        user: user.key(),
        market: market.key()
    });

    Ok(())
}

fn encode_order_id(price: u128, seq: u128) -> u128 {
    (price << 64) | seq
}
