use crate::errors::ErrorCode;
use crate::{
    contexts::place_order::PlaceOrder,
    events::PlaceOrderEvent,
    state::queue::{RequestItem, Side, Type},
};
use anchor_lang::prelude::*;
use anchor_spl::token;

pub fn handler(
    ctx: Context<PlaceOrder>,
    leverage: u64,
    margin: u64,
    market_symbol: String,
    limit_price: Option<u64>,
    side: Side,
    order_type: Type,
) -> Result<()> {
    let market = &ctx.accounts.market;
    let user = &mut ctx.accounts.user;
    let request_queue = &mut ctx.accounts.request_queue.load_mut()?;
    let signer = &ctx.accounts.signer.key();

    // TODO: check tick size, step size and min order notional!
    // TODO: re-think about should we just lock the margin (and cut the margin from the balance) or not!

    let position_size = margin
        .checked_mul(leverage)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let margin_percentage = margin
        .checked_mul(10000)
        .ok_or(ErrorCode::InvalidCalculation)?
        .checked_div(position_size)
        .ok_or(ErrorCode::InvalidCalculation)?;

    require!(user.balance >= margin, ErrorCode::BalanceTooLow);

    require!(
        margin_percentage >= market.required_im,
        ErrorCode::InsufficientMargin
    );

    let seq = request_queue.header.next_sequence_number as u128;

    let order_id = match order_type {
        Type::Limit => encode_order_id(limit_price.ok_or(ErrorCode::InvalidAmount)? as u128, seq),
        Type::Market => encode_order_id(0 as u128, seq),
    };

    let clock = Clock::get()?;
    let ts = clock.epoch;

    let bytes = market_symbol.as_bytes();
    let mut dst = [0u8; 16];
    let len = bytes.len().min(16);
    dst[..len].copy_from_slice(&bytes[..len]);

    let request_item = RequestItem {
        owner: ctx.accounts.signer.key(),
        initial_margin: margin,
        order_id,
        side,
        order_type,
        leverage,
        market_symbol: dst,
        ts,
    };

    let tail_index = request_queue.header.tail as usize;

    let next_tail = (request_queue.header.tail + 1) % request_queue.header.capacity;

    require!(
        next_tail != request_queue.header.head,
        ErrorCode::RequestQueueIsFull
    );

    request_queue.items[tail_index] = request_item;

    request_queue.header.tail = (request_queue.header.tail + 1) % request_queue.header.capacity;

    request_queue.header.count += 1;
    request_queue.header.next_sequence_number += 1;

    user.balance -= margin;

    let user_seeds = &[b"user", signer.as_ref(), &[ctx.bumps.user]];

    let signer_seeds = &[&user_seeds[..]];

    let transfer_accounts = token::Transfer {
        from: ctx.accounts.user_ata.to_account_info(),
        to: ctx.accounts.margin_pool.to_account_info(),
        authority: user.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
        signer_seeds,
    );
    token::transfer(cpi_ctx, margin)?;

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
