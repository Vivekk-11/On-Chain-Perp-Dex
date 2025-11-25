use crate::errors::ErrorCode;
use crate::state::user::Order;
use crate::{
    contexts::match_order::{MatchOrder, MatchOrderParams},
    state::{
        queue::{FillEvent, Side, Type},
        user::OrderStatus,
    },
};
use anchor_lang::prelude::*;
use anchor_spl::token;

pub fn handler(ctx: Context<MatchOrder>, match_order_params: MatchOrderParams) -> Result<()> {
    let request_queue = &mut ctx.accounts.request_queue.load_mut()?;
    let event_queue = &mut ctx.accounts.event_queue.load_mut()?;
    let margin_pool = &ctx.accounts.margin_pool;

    let init_user_positions = &mut ctx.accounts.user_positions.load_init();
    let mut_user_positions = &mut ctx.accounts.user_positions.load_mut()?;

    let user_position = match init_user_positions {
        Ok(pos) => pos,
        Err(_) => {
            let pos = mut_user_positions;
            pos.owner = ctx.accounts.user.key();
            pos.market = ctx.accounts.market.key();
            pos
        }
    };

    let bytes = match_order_params.market_symbol.as_bytes();
    let mut dst = [0u8; 16];
    let len = bytes.len().min(16);
    dst[..len].copy_from_slice(&bytes[..len]);

    require!(
        request_queue.header.count > 0,
        ErrorCode::RequestQueueIsEmpty
    );

    let head_index = request_queue.header.head as usize;
    let order = request_queue.items[head_index];

    require!(
        order.order_id == match_order_params.order_id,
        ErrorCode::OrderIdMismatch
    );
    require!(
        order.owner == match_order_params.user_pubkey,
        ErrorCode::UserPubkeyMismatch
    );

    require!(
        order.side == match_order_params.side,
        ErrorCode::SideMismatch
    );

    require!(
        order.order_type == match_order_params.order_type,
        ErrorCode::OrderTypeMismatch
    );

    request_queue.header.head = (request_queue.header.head + 1) % request_queue.header.capacity;
    request_queue.header.count -= 1;

    let position_size = order
        .initial_margin
        .checked_mul(order.leverage)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let price_limit = match order.order_type {
        Type::Limit => (order.order_id >> 64) as u64,
        Type::Market => match order.side {
            Side::Long => u64::MAX,
            Side::Short => 0,
        },
    };

    let fills = match order.side {
        Side::Long => {
            let short_orderbook = &mut ctx.accounts.short_orderbook.load_mut()?;
            let result = short_orderbook.match_up_to_price(price_limit, position_size)?;
            result
        }
        Side::Short => {
            let long_orderbook = &mut ctx.accounts.long_orderbook.load_mut()?;
            let result = long_orderbook.match_down_to_price(price_limit, position_size)?;
            result
        }
    };

    let total_filled: u64 = fills.iter().map(|(_, _, qty, _)| qty).sum();
    let remaining = position_size - total_filled;

    let status = if fills.is_empty() {
        match order.order_type {
            Type::Limit => OrderStatus::Pending,
            Type::Market => OrderStatus::Failed,
        }
    } else if total_filled == position_size {
        OrderStatus::Success
    } else {
        OrderStatus::PartialFill
    };

    for (idx, price, qty, maker) in fills.iter() {
        let (maker_order_id, maker_total_margin, maker_total_qty, maker_leverage) = match order.side
        {
            Side::Long => {
                let short_orderbook = &mut ctx.accounts.short_orderbook.load_mut()?;
                let node = short_orderbook.node(*idx);
                (node.order_id, node.margin, node.qty, node.leverage)
            }
            Side::Short => {
                let long_orderbook = &mut ctx.accounts.long_orderbook.load_mut()?;
                let node = long_orderbook.node(*idx);
                (node.order_id, node.margin, node.qty, node.leverage)
            }
        };

        let maker_margin_for_fill = (maker_total_margin as u128)
            .checked_mul(*qty as u128)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(maker_total_qty as u128)
            .ok_or(ErrorCode::InvalidCalculation)? as u64;

        let taker_margin_for_fill = (order.initial_margin as u128)
            .checked_mul(*qty as u128)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(position_size as u128)
            .ok_or(ErrorCode::InvalidCalculation)? as u64;

        let maker_fully_filled = match order.side {
            Side::Long => {
                let short_orderbook = &mut ctx.accounts.short_orderbook.load_mut()?;
                short_orderbook.reduce_qty(*idx, *qty)?
            }
            Side::Short => {
                let long_orderbook = &mut ctx.accounts.long_orderbook.load_mut()?;
                long_orderbook.reduce_qty(*idx, *qty)?
            }
        };

        let maker_status = if maker_fully_filled {
            OrderStatus::Success
        } else {
            OrderStatus::PartialFill
        };

        event_queue.add_fill(
            FillEvent {
                taker: order.owner,
                taker_order_id: order.order_id,
                maker: *maker,
                maker_order_id,
                price: *price,
                qty: *qty,
                side: order.side,
                taker_margin: taker_margin_for_fill,
                taker_leverage: order.leverage,
                taker_order_status: status,
                maker_order_status: maker_status,
                order_type: order.order_type,
                maker_margin: maker_margin_for_fill,
                maker_leverage,
                market_symbol: dst,
            },
            &dst,
        )?;
    }

    if fills.is_empty() {
        match order.order_type {
            Type::Limit => {
                let price = (order.order_id >> 64) as u64;
                let order_idx = user_position.next_order_idx as usize;

                user_position.orders[order_idx] = Order {
                    order_id: order.order_id,
                    order_type: order.order_type,
                    ts: Clock::get()?.unix_timestamp,
                    side: order.side,
                    status: OrderStatus::Pending,
                    qty: position_size,
                    price,
                };

                user_position.next_order_idx += 1;
                user_position.total_orders_placed += 1;
            }
            Type::Market => {
                let order_idx = user_position.next_order_idx as usize;

                user_position.orders[order_idx] = Order {
                    order_id: order.order_id,
                    order_type: order.order_type,
                    ts: Clock::get()?.unix_timestamp,
                    side: order.side,
                    status: OrderStatus::Failed,
                    price: 0,
                    qty: position_size,
                };

                user_position.next_order_idx += 1;
                user_position.total_orders_placed += 1;

                let transfer_accounts = token::Transfer {
                    from: margin_pool.to_account_info(),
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

                token::transfer(cpi_ctx, order.initial_margin)?;

                ctx.accounts.user.balance = ctx
                    .accounts
                    .user
                    .balance
                    .checked_add(order.initial_margin)
                    .ok_or(ErrorCode::InvalidCalculation)?;

                return Ok(());
            }
        };
    }

    if remaining > 0 && matches!(order.order_type, Type::Limit) {
        let price = (order.order_id >> 64) as u64;
        let remaining_margin = (order.initial_margin as u128)
            .checked_mul(remaining as u128)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(position_size as u128)
            .ok_or(ErrorCode::InvalidCalculation)? as u64;

        match order.side {
            Side::Long => {
                let long_orderbook = &mut ctx.accounts.long_orderbook.load_mut()?;
                let idx = long_orderbook.allocate_node()?;
                let node = long_orderbook.node_mut(idx);
                node.price = price;
                node.qty = remaining;
                node.owner = order.owner;
                node.order_id = order.order_id;
                node.margin = remaining_margin;
                node.leverage = order.leverage;

                long_orderbook.insert_node(idx)?;
            }
            Side::Short => {
                let short_orderbook = &mut ctx.accounts.short_orderbook.load_mut()?;
                let idx = short_orderbook.allocate_node()?;
                let node = short_orderbook.node_mut(idx);
                node.price = price;
                node.qty = remaining;
                node.owner = order.owner;
                node.order_id = order.order_id;
                node.margin = remaining_margin;
                node.leverage = order.leverage;

                short_orderbook.insert_node(idx)?;
            }
        }
    }

    Ok(())
}
