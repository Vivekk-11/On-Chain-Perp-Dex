use anchor_lang::prelude::*;
use anchor_spl::{associated_token::get_associated_token_address, token::{Transfer, transfer}};
use crate::{accounts::place_order::PlaceOrder, events::PlaceOrderEvent, state::{global_config::MAX_REQUEST_QUEUE, queue::{RequestItem, Side, Type}}};
use crate::errors::ErrorCode;

pub fn handler(
    ctx: Context<PlaceOrder>,
    leverage: u64,
    margin: u64,
    _market_symbol: String,
    limit_price: Option<u64>,
    side: Side,
    order_type: Type,
) -> Result<()> {
    let market = &ctx.accounts.market;
    let user = &mut ctx.accounts.user;
    let request_queue = &mut ctx.accounts.request_queue; 

    // TODO: check tick size, step size and min order notional!

    let expected_ata = get_associated_token_address(
        &ctx.accounts.token_mint.key(),
        &user.key()
    );

    let position_size = margin.checked_mul(leverage)
    .ok_or(ErrorCode::InvalidCalculation)?;

    let margin_percentage = margin
        .checked_mul(10000)
        .ok_or(ErrorCode::InvalidCalculation)?
        .checked_div(position_size)
        .ok_or(ErrorCode::InvalidCalculation)?;

    require!(ctx.accounts.user_ata.key() == expected_ata, ErrorCode::InvalidATA);

    require!(user.balance >= margin, ErrorCode::BalanceTooLow);

    require!(
        margin_percentage >= market.required_im,
        ErrorCode::InsufficientMargin
    );

    let seq = request_queue.header.next_sequence_number as u128;

    let order_id = match order_type {
        Type::Limit => encode_order_id(
            limit_price.ok_or(ErrorCode::InvalidAmount)? as u128, 
            seq
        ),
        Type::Market => seq as u128,
    };

    let request_item = RequestItem {
        owner: user.key(),
        initial_margin: margin,
        order_id,
        side,
        order_type,
        leverage
    };

    let current_index = request_queue.header.count as usize;

    require!(current_index < MAX_REQUEST_QUEUE, ErrorCode::QueueIsFull);
    
    request_queue.items[current_index] = request_item;
    
    request_queue.header.count += 1;
    request_queue.header.next_sequence_number += 1;

    let transfer_accounts = Transfer {
        from: ctx.accounts.user_ata.to_account_info(),
        to: ctx.accounts.global_config.to_account_info(),
        authority: user.to_account_info()
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(), 
        transfer_accounts
    );

    transfer(cpi_ctx, margin)?;
    user.balance -= margin;
    
    emit!(
        PlaceOrderEvent {
            order_id,
            user: user.key(),
            market: market.key()
        }
    );

    Ok(())
}

fn encode_order_id(price: u128, seq: u128) -> u128 {
    (price << 64) | seq
}
