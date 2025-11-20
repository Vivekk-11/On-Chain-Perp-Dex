use crate::accounts::settle_order::{SettleOrder, SettleOrderParams};
use crate::errors::ErrorCode;
use crate::helpers::positions::{
    handle_add_to_position, handle_close_and_flip, handle_fresh_position, handle_full_close,
    handle_partial_close,
};
use crate::state::queue::{FillEvent, Side};
use crate::state::user::{Order, Position, User, MAX_ORDERS_IN_POSITION};
use anchor_lang::prelude::*;
use anchor_spl::associated_token::get_associated_token_address;

pub fn handler(ctx: Context<SettleOrder>, params: SettleOrderParams) -> Result<()> {
    let event_queue = &mut ctx.accounts.event_queue;
    let taker_positions = &mut ctx.accounts.taker_positions;
    let order_idx = taker_positions.next_order_idx as usize;

    require!(event_queue.header.count > 0, ErrorCode::EventQueueIsEmpty);

    let head_index = event_queue.header.head;
    let fill_event = event_queue.items[head_index as usize];

    require!(
        fill_event.taker == params.taker,
        ErrorCode::UserPubkeyMismatch
    );
    require!(
        fill_event.taker_order_id == params.taker_order_id,
        ErrorCode::OrderIdMismatch
    );

    event_queue.header.head = (event_queue.header.head + 1) % event_queue.header.capacity;
    event_queue.header.count -= 1;

    require!(order_idx < MAX_ORDERS_IN_POSITION, ErrorCode::TooManyOrders); // TODO: think about this, should we remove the previous orders?

    taker_positions.orders[order_idx] = Order {
        order_id: fill_event.taker_order_id,
        qty: fill_event.qty,
        price: fill_event.price,
        ts: Clock::get()?.unix_timestamp,
        side: fill_event.side,
        order_type: fill_event.order_type,
        status: fill_event.taker_order_status,
    };

    taker_positions.total_orders_placed += 1;
    taker_positions.next_order_idx += 1;

    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    let new_net_size = taker_positions.net_size + signed_qty;
    let taker_account_info = ctx.accounts.taker.to_account_info();

    if taker_positions.net_size == 0 {
        msg!("Opening fresh position!");
        handle_fresh_position(
            taker_positions,
            &fill_event,
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.margin_pool.to_account_info(),
            ctx.accounts.taker_ata.to_account_info(),
            &mut ctx.accounts.taker,
            taker_account_info,
        )?;
    } else if (taker_positions.net_size > 0 && signed_qty > 0)
        || (taker_positions.net_size < 0 && signed_qty < 0)
    {
        msg!("Adding to the existing position!");
        handle_add_to_position(
            taker_positions,
            &fill_event,
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.margin_pool.to_account_info(),
            ctx.accounts.taker_ata.to_account_info(),
            &mut ctx.accounts.taker,
            taker_account_info,
        )?;
    } else if (taker_positions.net_size > 0 && signed_qty < 0 && new_net_size > 0)
        || (taker_positions.net_size < 0 && signed_qty > 0 && new_net_size < 0)
    {
        msg!("Partial close");
        handle_partial_close(
            taker_positions,
            &fill_event,
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.global_config.to_account_info(),
            ctx.accounts.margin_pool.to_account_info(),
            ctx.accounts.insurance_fund.clone(),
            &mut ctx.accounts.taker,
            ctx.accounts.taker_ata.to_account_info(),
            ctx.bumps.global_config,
        )?;
    } else if new_net_size == 0 {
        msg!("Full close");
        handle_full_close(
            taker_positions,
            &fill_event,
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.global_config.to_account_info(),
            ctx.accounts.margin_pool.to_account_info(),
            ctx.accounts.insurance_fund.clone(),
            &mut ctx.accounts.taker,
            ctx.accounts.taker_ata.to_account_info(),
            ctx.bumps.global_config,
        )?;
    } else {
        msg!("Close and flip");
        handle_close_and_flip(
            taker_positions,
            &fill_event,
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.global_config.to_account_info(),
            ctx.accounts.margin_pool.to_account_info(),
            ctx.accounts.insurance_fund.clone(),
            &mut ctx.accounts.taker,
            ctx.accounts.taker_ata.to_account_info(),
            ctx.bumps.global_config,
            taker_account_info,
        )?;
    }

    if let Some(maker_pubkey) = params.maker {
        if let Some(maker_order_status) = params.maker_order_status {
            let maker_position_account = &mut ctx.accounts.maker_positions;

            let mut data = maker_position_account.try_borrow_mut_data()?;
            let mut maker_position = Position::try_deserialize(&mut data.as_ref())?;

            let maker_order_idx = maker_position.next_order_idx as usize;
            require!(
                maker_order_idx < MAX_ORDERS_IN_POSITION,
                ErrorCode::TooManyOrders
            );

            require_keys_eq!(
                maker_position.owner,
                maker_pubkey,
                ErrorCode::UserPubkeyMismatch
            );

            let maker_side = match fill_event.side {
                Side::Long => Side::Short,
                Side::Short => Side::Long,
            };

            maker_position.orders[maker_order_idx] = Order {
                order_id: fill_event.maker_order_id.unwrap(),
                qty: fill_event.qty,
                price: fill_event.price,
                ts: Clock::get()?.unix_timestamp,
                side: maker_side,
                order_type: fill_event.order_type,
                status: maker_order_status,
            };

            maker_position.total_orders_placed += 1;
            maker_position.next_order_idx += 1;

            let maker_fill_event = FillEvent {
                taker: fill_event.maker.unwrap(),
                taker_order_id: fill_event.maker_order_id.unwrap(),
                side: maker_side,
                qty: fill_event.qty,
                price: fill_event.price,
                taker_margin: fill_event.maker_margin.unwrap(),
                taker_leverage: fill_event.maker_leverage.unwrap(),
                taker_order_status: fill_event.maker_order_status.unwrap(),
                order_type: fill_event.order_type,
                maker: Some(fill_event.taker),
                maker_leverage: Some(fill_event.taker_leverage),
                maker_order_id: Some(fill_event.taker_order_id),
                maker_margin: Some(fill_event.taker_margin),
                maker_order_status: Some(fill_event.taker_order_status),
                market_symbol: fill_event.market_symbol,
            };

            let maker_ata_info = ctx.accounts.maker_ata.to_account_info();

            let expected_maker_ata =
                get_associated_token_address(&maker_pubkey, &ctx.accounts.token_mint.key());

            require_keys_eq!(
                maker_ata_info.key(),
                expected_maker_ata,
                ErrorCode::InvalidATA
            );

            let maker_signed_qty = match maker_side {
                Side::Long => fill_event.qty as i64,
                Side::Short => -(fill_event.qty as i64),
            };

            let maker_new_net_size = maker_position.net_size + maker_signed_qty;

            let maker_account_info = ctx.accounts.maker.to_account_info();
            let maker_data = maker_account_info.try_borrow_data()?;

            // Deserialize the User account (skip the 8-byte discriminator)
            let mut maker_user: User = User::try_deserialize(&mut &maker_data[8..])?;
            drop(maker_data);

            if maker_position.net_size == 0 {
                msg!("Maker: Opening fresh position!");
                handle_fresh_position(
                    &mut maker_position,
                    &maker_fill_event,
                    ctx.accounts.token_program.to_account_info(),
                    ctx.accounts.margin_pool.to_account_info(),
                    maker_ata_info,
                    &mut maker_user,
                    ctx.accounts.maker.to_account_info(),
                )?;
            } else if (maker_position.net_size > 0 && maker_signed_qty > 0)
                || (maker_position.net_size < 0 && maker_signed_qty < 0)
            {
                msg!("Maker: Adding to position!");
                handle_add_to_position(
                    &mut maker_position,
                    &maker_fill_event,
                    ctx.accounts.token_program.to_account_info(),
                    ctx.accounts.margin_pool.to_account_info(),
                    maker_ata_info,
                    &mut maker_user,
                    ctx.accounts.maker.to_account_info(),
                )?;
            } else if (maker_position.net_size > 0
                && maker_signed_qty < 0
                && maker_new_net_size > 0)
                || (maker_position.net_size < 0 && maker_signed_qty > 0 && maker_new_net_size < 0)
            {
                msg!("Maker: Partial close");
                handle_partial_close(
                    &mut maker_position,
                    &maker_fill_event,
                    ctx.accounts.token_program.to_account_info(),
                    ctx.accounts.global_config.to_account_info(),
                    ctx.accounts.margin_pool.to_account_info(),
                    ctx.accounts.insurance_fund.clone(),
                    &mut maker_user,
                    maker_ata_info,
                    ctx.bumps.global_config,
                )?;
            } else if maker_new_net_size == 0 {
                msg!("Maker: Full close");
                handle_full_close(
                    &mut maker_position,
                    &maker_fill_event,
                    ctx.accounts.token_program.to_account_info(),
                    ctx.accounts.global_config.to_account_info(),
                    ctx.accounts.margin_pool.to_account_info(),
                    ctx.accounts.insurance_fund.clone(),
                    &mut maker_user,
                    maker_ata_info,
                    ctx.bumps.global_config,
                )?;
            } else {
                msg!("Maker: Close and flip");
                handle_close_and_flip(
                    &mut maker_position,
                    &maker_fill_event,
                    ctx.accounts.token_program.to_account_info(),
                    ctx.accounts.global_config.to_account_info(),
                    ctx.accounts.margin_pool.to_account_info(),
                    ctx.accounts.insurance_fund.clone(),
                    &mut maker_user,
                    maker_ata_info,
                    ctx.bumps.global_config,
                    ctx.accounts.maker.to_account_info(),
                )?;
            }

            let mut writer = &mut data[8..];
            maker_position.try_serialize(&mut writer)?;

            let mut maker_account_data = ctx.accounts.maker.try_borrow_mut_data()?;
            let mut writer = &mut maker_account_data[8..];
            maker_user.try_serialize(&mut writer)?;
        }
    }

    Ok(())
}
