use crate::errors::ErrorCode;
use crate::state::user::User;
use crate::state::{
    queue::{FillEvent, Side},
    user::Position,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, TokenAccount, Transfer};
const PRECISION: i128 = 1_000_000;

// TODO: calculate fee and add to the fee_vault!
// TODO: Add price precision

pub fn handle_fresh_position<'a>(position: &mut Position, fill_event: &FillEvent) -> Result<()> {
    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    position.average_entry_price = fill_event.price;
    position.net_size = signed_qty;
    position.total_margin = fill_event.taker_margin;

    let net_size = position.net_size;
    let entry_price = position.average_entry_price;
    let margin = position.total_margin;

    msg!(
        "Fresh position opened: net_size={}, entry_price={}, margin={}",
        net_size,
        entry_price,
        margin
    );

    Ok(())
}

pub fn handle_add_to_position<'a>(position: &mut Position, fill_event: &FillEvent) -> Result<()> {
    let old_size = position.net_size.abs() as u64;
    let new_qty = fill_event.qty;
    let new_price = fill_event.price;

    let old_total_cost = (position.average_entry_price as u128)
        .checked_mul(old_size as u128)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let new_total_cost = (new_price as u128)
        .checked_mul(new_qty as u128)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let combined_cost = old_total_cost
        .checked_add(new_total_cost)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let total_size = (old_size as u128)
        .checked_add(new_qty as u128)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let new_avg = combined_cost
        .checked_div(total_size)
        .ok_or(ErrorCode::InvalidCalculation)?;

    position.average_entry_price =
        u64::try_from(new_avg).map_err(|_| ErrorCode::InvalidCalculation)?;

    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    position.net_size = position
        .net_size
        .checked_add(signed_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let transfer_amount = fill_event.taker_margin;

    position.total_margin = position
        .total_margin
        .checked_add(transfer_amount)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let net_size = position.net_size;
    let entry_price = position.average_entry_price;
    let margin = position.total_margin;

    msg!(
        "Flipped to new position: net_size={}, entry_price={}, margin={}",
        net_size,
        entry_price,
        margin
    );

    Ok(())
}

pub fn handle_partial_close<'a>(
    position: &mut Position,
    fill_event: &FillEvent,
    token_program: AccountInfo<'a>,
    global_config: AccountInfo<'a>,
    margin_pool: AccountInfo<'a>,
    insurance_fund: Account<'a, TokenAccount>,
    taker: &mut User,
    taker_ata: AccountInfo<'a>,
    global_config_bump: u8,
) -> Result<()> {
    require!(position.net_size != 0, ErrorCode::InvalidCalculation);

    // Quantity being closed (always positive here)
    let closing_abs = fill_event.qty as i128;
    require!(closing_abs > 0, ErrorCode::InvalidCalculation);

    let original_signed = position.net_size as i128;
    let original_abs = original_signed.abs();

    // Must be closing in opposite direction, but *not* fully (that’s handled by full_close)
    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    require!(
        (position.net_size > 0 && signed_qty < 0) || (position.net_size < 0 && signed_qty > 0),
        ErrorCode::InvalidCalculation
    );

    let new_net_size = position
        .net_size
        .checked_add(signed_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    // Sanity: partial close means we reduced abs size but kept same sign
    require!(new_net_size != 0, ErrorCode::InvalidCalculation);
    require!(
        (original_signed > 0 && new_net_size > 0) || (original_signed < 0 && new_net_size < 0),
        ErrorCode::InvalidCalculation
    );

    let avg_entry_price = position.average_entry_price as i128;
    let fill_price = fill_event.price as i128;
    let original_total_margin = position.total_margin as i128;

    // PnL only on the closed portion (closing_abs)
    let pnl: i128 = if original_signed > 0 {
        // Closing part of a long
        fill_price
            .checked_sub(avg_entry_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(PRECISION)
            .ok_or(ErrorCode::InvalidCalculation)?
    } else {
        // Closing part of a short
        avg_entry_price
            .checked_sub(fill_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(PRECISION)
            .ok_or(ErrorCode::InvalidCalculation)?
    };

    // 🔹 Portion of the *existing* position margin being released
    //    proportional to the size we closed.
    let margin_to_release: i128 = original_total_margin
        .checked_mul(closing_abs)
        .ok_or(ErrorCode::InvalidCalculation)?
        .checked_div(original_abs)
        .ok_or(ErrorCode::InvalidCalculation)?;

    // 🔹 Extra margin user paid for THIS closing fill (from place_order)
    let extra_margin_from_this_fill = fill_event.taker_margin as i128;

    // Total margin we should unlock back to the user in this partial close cycle
    let total_margin_for_this_fill = margin_to_release
        .checked_add(extra_margin_from_this_fill)
        .ok_or(ErrorCode::InvalidCalculation)?;

    // Cash result of this partial close: unlocked margin + PnL on closed slice
    let final_amount_i128 = total_margin_for_this_fill
        .checked_add(pnl)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if final_amount_i128 > 0 {
        let final_amount: u64 = final_amount_i128
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

        // Ledger: user now has this much more free balance
        taker.balance = taker
            .balance
            .checked_add(final_amount)
            .ok_or(ErrorCode::InvalidCalculation)?;

        // Tokens: pay from margin_pool back to user ATA
        let transfer_accounts = Transfer {
            from: margin_pool.to_account_info(),
            to: taker_ata.to_account_info(),
            authority: global_config.to_account_info(),
        };
        let seeds = &[b"global-config".as_ref(), &[global_config_bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            transfer_accounts,
            signer_seeds,
        );

        transfer(cpi_ctx, final_amount)?;
    } else if final_amount_i128 == 0 {
        msg!("No funds to transfer");
    } else {
        // Loss on this partial close exceeded the margin we intended to unlock
        let debt = -final_amount_i128;
        cover_shortfall_from_insurance(
            token_program,
            insurance_fund,
            margin_pool,
            global_config,
            global_config_bump,
            debt,
        )?;
    }

    msg!("Partial close PnL: {}", pnl);

    // 🔹 Only the *old* position margin shrinks.
    //    Extra margin from this fill never belonged to the remaining position.
    position.total_margin = (position.total_margin as i128)
        .checked_sub(margin_to_release)
        .ok_or(ErrorCode::InvalidCalculation)?
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;

    position.net_size = new_net_size;

    Ok(())
}

pub fn handle_full_close<'a>(
    position: &mut Position,
    fill_event: &FillEvent,
    token_program: AccountInfo<'a>,
    global_config: AccountInfo<'a>,
    margin_pool: AccountInfo<'a>,
    insurance_fund: Account<'a, TokenAccount>,
    taker: &mut User,
    taker_ata: AccountInfo<'a>,
    global_config_bump: u8,
) -> Result<()> {
    require!(position.net_size != 0, ErrorCode::InvalidCalculation);

    let closing_abs = fill_event.qty as i128;
    let original_signed = position.net_size as i128;
    let original_abs = original_signed.abs();

    // This ensures it's really a *full* close:
    require!(closing_abs == original_abs, ErrorCode::InvalidQuantity);

    let avg_entry_price = position.average_entry_price as i128;
    let fill_price = fill_event.price as i128;
    let original_total_margin = position.total_margin as i128;

    let pnl: i128 = if original_signed > 0 {
        fill_price
            .checked_sub(avg_entry_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(PRECISION)
            .ok_or(ErrorCode::InvalidCalculation)?
    } else {
        avg_entry_price
            .checked_sub(fill_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(PRECISION)
            .ok_or(ErrorCode::InvalidCalculation)?
    };

    // 👉 extra margin charged when user placed this *closing* order
    let extra_margin_from_this_fill = fill_event.taker_margin as i128;

    // 👉 total margin user actually paid for this open+close cycle
    let total_margin_for_cycle = original_total_margin
        .checked_add(extra_margin_from_this_fill)
        .ok_or(ErrorCode::InvalidCalculation)?;

    // 👉 final realized cash: all margin from this cycle + PnL
    let final_amount_i128 = total_margin_for_cycle
        .checked_add(pnl)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if final_amount_i128 > 0 {
        let final_amount: u64 = final_amount_i128
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

        // Ledger
        taker.balance = taker
            .balance
            .checked_add(final_amount)
            .ok_or(ErrorCode::InvalidCalculation)?;

        // Tokens: pay from margin_pool back to user
        let transfer_accounts = Transfer {
            from: margin_pool.to_account_info(),
            to: taker_ata.to_account_info(),
            authority: global_config.to_account_info(),
        };

        let seeds = &[b"global-config".as_ref(), &[global_config_bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            transfer_accounts,
            signer_seeds,
        );

        transfer(cpi_ctx, final_amount)?;
    } else if final_amount_i128 == 0 {
        msg!("No funds to transfer");
    } else {
        let debt = -final_amount_i128;
        cover_shortfall_from_insurance(
            token_program,
            insurance_fund,
            margin_pool,
            global_config,
            global_config_bump,
            debt,
        )?;
    }

    msg!("Full close PnL: {}", pnl);

    position.net_size = 0;
    position.average_entry_price = 0;
    position.total_margin = 0;

    msg!("Position fully closed");

    Ok(())
}

pub fn handle_close_and_flip<'a>(
    position: &mut Position,
    fill_event: &FillEvent,
    token_program: AccountInfo<'a>,
    global_config: AccountInfo<'a>,
    margin_pool: AccountInfo<'a>,
    insurance_fund: Account<'a, TokenAccount>,
    taker: &mut User,
    taker_ata: AccountInfo<'a>,
    global_config_bump: u8,
) -> Result<()> {
    require!(position.net_size != 0, ErrorCode::InvalidCalculation);

    let original_signed = position.net_size as i128;
    let original_abs = original_signed.abs();
    let total_qty = fill_event.qty as i128;

    // We assume this branch is only entered when total_qty > original_abs
    // (i.e. we've already determined it's a close-and-flip in settle_order)
    let closing_qty = original_abs;
    let opening_qty = total_qty
        .checked_sub(closing_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    require!(opening_qty > 0, ErrorCode::InvalidQuantity);

    let avg_entry_price = position.average_entry_price as i128;
    let fill_price = fill_event.price as i128;
    let original_margin = position.total_margin as i128;

    // Extra margin deposited for THIS fill (for the entire total_qty)
    let total_margin_deposited = fill_event.taker_margin as i128;

    // Split the NEW margin between the closing and opening parts
    // proportional to qty
    let margin_from_new_for_closing = total_margin_deposited
        .checked_mul(closing_qty)
        .ok_or(ErrorCode::InvalidCalculation)?
        .checked_div(total_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let margin_for_opening = total_margin_deposited
        .checked_sub(margin_from_new_for_closing)
        .ok_or(ErrorCode::InvalidCalculation)?;

    // PnL on the CLOSING portion (closing_qty)
    let pnl: i128 = if original_signed > 0 {
        // Closing a long
        fill_price
            .checked_sub(avg_entry_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_qty)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(PRECISION)
            .ok_or(ErrorCode::InvalidCalculation)?
    } else {
        // Closing a short
        avg_entry_price
            .checked_sub(fill_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_qty)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_div(PRECISION)
            .ok_or(ErrorCode::InvalidCalculation)?
    };

    // 🔹 Total margin that should be considered for this closing cycle:
    //     - the old position margin
    //     - plus the "closing" slice of the newly deposited margin
    let closing_margin_cycle = original_margin
        .checked_add(margin_from_new_for_closing)
        .ok_or(ErrorCode::InvalidCalculation)?;

    // 🔹 Cash result of the *closing* leg:
    //     (all closing margin) + PnL on the closed qty
    let final_close_amount_i128 = closing_margin_cycle
        .checked_add(pnl)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if final_close_amount_i128 > 0 {
        let final_amount: u64 = final_close_amount_i128
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

        // Ledger: user gets this much free balance
        taker.balance = taker
            .balance
            .checked_add(final_amount)
            .ok_or(ErrorCode::InvalidCalculation)?;

        // Tokens: pay out from margin_pool → taker_ata
        let transfer_accounts = Transfer {
            from: margin_pool.to_account_info(),
            to: taker_ata.to_account_info(),
            authority: global_config.to_account_info(),
        };

        let seeds = &[b"global-config".as_ref(), &[global_config_bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            transfer_accounts,
            signer_seeds,
        );

        transfer(cpi_ctx, final_amount)?;
    } else if final_close_amount_i128 == 0 {
        msg!("No funds to transfer from closed position");
    } else {
        let debt = -final_close_amount_i128;
        cover_shortfall_from_insurance(
            token_program,
            insurance_fund,
            margin_pool,
            global_config,
            global_config_bump,
            debt,
        )?;
    }

    msg!("Close and flip - PnL from closing: {}", pnl);

    // 🔹 Now set up the NEW flipped position
    let new_signed_qty = match fill_event.side {
        // Remember: fill_event.side is the taker side *for this fill*,
        // which is the direction of the NEW net position after flip.
        Side::Long => opening_qty as i64,
        Side::Short => -(opening_qty as i64),
    };

    position.net_size = new_signed_qty;
    position.average_entry_price = fill_event.price;

    let margin_for_opening_u64: u64 = margin_for_opening
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;
    position.total_margin = margin_for_opening_u64;

    Ok(())
}

pub fn cover_shortfall_from_insurance<'a>(
    token_program: AccountInfo<'a>,
    insurance_fund: Account<'a, TokenAccount>,
    margin_pool: AccountInfo<'a>,
    global_config: AccountInfo<'a>,
    global_config_bump: u8,
    debt_i128: i128,
) -> Result<()> {
    require!(debt_i128 > 0, ErrorCode::InvalidQuantity);

    let debt_u64: u64 = debt_i128
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;

    let insurance_balance_u64 = insurance_fund.amount;
    require!(
        (insurance_balance_u64 as u128) >= (debt_u64 as u128),
        ErrorCode::InsufficientInsurance
    );

    let transfer_accounts = Transfer {
        from: insurance_fund.to_account_info(),
        to: margin_pool.to_account_info(),
        authority: global_config.to_account_info(),
    };

    let seeds = &[b"global-config".as_ref(), &[global_config_bump]];
    let signer_seeds = &[&seeds[..]];

    let cpi_ctx = CpiContext::new_with_signer(
        token_program.to_account_info(),
        transfer_accounts,
        signer_seeds,
    );

    transfer(cpi_ctx, debt_u64)?;

    msg!("Insurance used: {} to cover shortfall for user", debt_u64);

    Ok(())
}
