use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Transfer};

use crate::{
    contexts::cancel_order::{CancelOrder, CancelOrderParams},
    errors::ErrorCode,
    state::{queue::Side, user::OrderStatus},
};

pub fn handler(ctx: Context<CancelOrder>, params: CancelOrderParams) -> Result<()> {
    let short_orderbook = &mut ctx.accounts.short_orderbook.load_mut()?;
    let long_orderbook = &mut ctx.accounts.long_orderbook.load_mut()?;
    let user_positions = &mut ctx.accounts.user_positions.load_mut()?;
    let user = &mut ctx.accounts.user;

    let (order_idx, user_margin) = match params.side {
        Side::Long => {
            let idx = long_orderbook
                .find_by_order_id(params.order_id)
                .ok_or(ErrorCode::OrderIdMismatch)?;

            let node = long_orderbook.node(idx);

            require_keys_eq!(node.owner, user.key(), ErrorCode::UserPubkeyMismatch);

            (idx, node.margin)
        }
        Side::Short => {
            let idx = short_orderbook
                .find_by_order_id(params.order_id)
                .ok_or(ErrorCode::OrderIdMismatch)?;

            let node = short_orderbook.node(idx);

            require_keys_eq!(node.owner, user.key(), ErrorCode::UserPubkeyMismatch);

            (idx, node.margin)
        }
    };

    let transfer_accounts = Transfer {
        from: ctx.accounts.margin_pool.to_account_info(),
        to: ctx.accounts.user_ata.to_account_info(),
        authority: ctx.accounts.global_config.to_account_info(),
    };

    let seeds = &[b"global-config".as_ref(), &[ctx.bumps.global_config]];
    let signer_seeds = &[&seeds[..]];

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
        signer_seeds,
    );

    transfer(cpi_ctx, user_margin)?;

    user.locked_balance = user
        .locked_balance
        .checked_sub(user_margin)
        .ok_or(ErrorCode::InvalidCalculation)?;
    user.balance = user
        .balance
        .checked_add(user_margin)
        .ok_or(ErrorCode::InvalidCalculation)?;

    match params.side {
        Side::Long => long_orderbook.remove_node(order_idx)?,
        Side::Short => short_orderbook.remove_node(order_idx)?,
    };

    let mut order_found = false;
    for order in user_positions.orders.iter_mut() {
        if order.order_id == params.order_id {
            order.status = OrderStatus::Cancelled;
            order_found = true;
            break;
        }
    }

    if !order_found {
        msg!("Order was not in history (never matched)");
    }

    msg!(
        "Order {} cancelled. Refunded {} margin",
        params.order_id,
        user_margin,
    );

    Ok(())
}
