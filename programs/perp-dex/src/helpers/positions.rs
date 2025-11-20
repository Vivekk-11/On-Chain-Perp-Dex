use crate::errors::ErrorCode;
use crate::state::user::User;
use crate::state::{
    queue::{FillEvent, Side},
    user::Position,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, TokenAccount, Transfer};

// TODO: calculate fee and add to the fee_vault!
// TODO: Add price precision

pub fn handle_fresh_position<'a>(
    position: &mut Position,
    fill_event: &FillEvent,
    token_program: AccountInfo<'a>,
    margin_pool: AccountInfo<'a>,
    taker_ata: AccountInfo<'a>,
    taker: &mut User,
    taker_account_info: AccountInfo<'a>,
) -> Result<()> {
    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    position.average_entry_price = fill_event.price;
    position.net_size = signed_qty;
    position.total_margin = fill_event.taker_margin;

    let transfer_amount = fill_event.taker_margin;

    let transfer_accounts = Transfer {
        from: taker_ata.to_account_info(),
        to: margin_pool.to_account_info(),
        authority: taker_account_info,
    };

    let cpi_ctx = CpiContext::new(token_program.to_account_info(), transfer_accounts);

    transfer(cpi_ctx, transfer_amount)?;

    taker.locked_balance = taker
        .locked_balance
        .checked_sub(transfer_amount)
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

pub fn handle_add_to_position<'a>(
    position: &mut Position,
    fill_event: &FillEvent,
    token_program: AccountInfo<'a>,
    margin_pool: AccountInfo<'a>,
    taker_ata: AccountInfo<'a>,
    taker: &mut User,
    taker_account_info: AccountInfo<'a>,
) -> Result<()> {
    let old_size = position.net_size.abs() as u64;
    let new_qty = fill_event.qty;
    let new_price = fill_event.price;

    let old_total_cost = position
        .average_entry_price
        .checked_mul(old_size)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let new_total_cost = new_price
        .checked_mul(new_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let combined_cost = old_total_cost
        .checked_add(new_total_cost)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let total_size = old_size
        .checked_add(new_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    position.average_entry_price = combined_cost / total_size;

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

    let transfer_accounts = Transfer {
        from: taker_ata.to_account_info(),
        to: margin_pool.to_account_info(),
        authority: taker_account_info,
    };

    let cpi_ctx = CpiContext::new(token_program.to_account_info(), transfer_accounts);

    transfer(cpi_ctx, transfer_amount)?;

    taker.locked_balance = taker
        .locked_balance
        .checked_sub(transfer_amount)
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

    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    require!(
        (position.net_size > 0 && signed_qty < 0) || (position.net_size < 0 && signed_qty > 0),
        ErrorCode::InvalidCalculation
    );

    let closing_abs = fill_event.qty as i128;
    require!(closing_abs > 0, ErrorCode::InvalidCalculation);

    let original_signed = position.net_size as i128;
    let original_abs = original_signed.abs();

    let avg_entry_price = position.average_entry_price as i128;
    let fill_price = fill_event.price as i128;
    let original_total_margin = position.total_margin as i128;

    let pnl: i128 = if original_signed > 0 {
        fill_price
            .checked_sub(avg_entry_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
    } else {
        avg_entry_price
            .checked_sub(fill_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
    };

    let signed_qty = match fill_event.side {
        Side::Long => fill_event.qty as i64,
        Side::Short => -(fill_event.qty as i64),
    };

    let new_net_size = position
        .net_size
        .checked_add(signed_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let margin_to_release: i128 = original_total_margin
        .checked_mul(closing_abs)
        .ok_or(ErrorCode::InvalidCalculation)?
        .checked_div(original_abs)
        .ok_or(ErrorCode::InvalidCalculation)?;

    let final_amount_i128 = margin_to_release
        .checked_add(pnl)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if final_amount_i128 > 0 {
        let final_amount: u64 = final_amount_i128
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

        let transfer_accounts = Transfer {
            from: margin_pool.to_account_info(),
            to: taker_ata.to_account_info(),
            authority: global_config.to_account_info(),
        };
        let seeds = &[b"global-config".as_ref(), &[global_config_bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_ctx =
            CpiContext::new_with_signer(token_program.clone(), transfer_accounts, signer_seeds);

        transfer(cpi_ctx, final_amount)?;
    } else if final_amount_i128 == 0 {
        msg!("No funds to transfer")
    } else {
        let debt = (-final_amount_i128) as i128;
        cover_shortfall_from_insurance(
            token_program,
            insurance_fund,
            margin_pool,
            global_config,
            global_config_bump,
            debt,
        )?;
    }

    let margin_to_unlock: u64 = margin_to_release
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;

    taker.locked_balance = taker
        .locked_balance
        .checked_sub(margin_to_unlock)
        .ok_or(ErrorCode::InvalidCalculation)?;

    taker.balance = taker
        .balance
        .checked_add(margin_to_unlock)
        .ok_or(ErrorCode::InvalidCalculation)?;

    msg!("Partial close PnL: {}", pnl);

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
    } else {
        avg_entry_price
            .checked_sub(fill_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_abs)
            .ok_or(ErrorCode::InvalidCalculation)?
    };

    let final_amount_i128 = original_total_margin
        .checked_add(pnl)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if final_amount_i128 > 0 {
        let final_amount: u64 = final_amount_i128
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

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

    let margin_to_unlock: u64 = original_total_margin
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;

    taker.locked_balance = taker
        .locked_balance
        .checked_sub(margin_to_unlock)
        .ok_or(ErrorCode::InvalidCalculation)?;

    taker.balance = taker
        .balance
        .checked_add(margin_to_unlock)
        .ok_or(ErrorCode::InvalidCalculation)?;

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
    taker_account_info: AccountInfo<'a>,
) -> Result<()> {
    require!(position.net_size != 0, ErrorCode::InvalidCalculation);

    let original_signed = position.net_size as i128;
    let original_abs = original_signed.abs();
    let total_qty = fill_event.qty as i128;

    let closing_qty = original_abs;
    let opening_qty = total_qty
        .checked_sub(closing_qty)
        .ok_or(ErrorCode::InvalidCalculation)?;

    require!(opening_qty > 0, ErrorCode::InvalidQuantity);

    let avg_entry_price = position.average_entry_price as i128;
    let fill_price = fill_event.price as i128;
    let original_margin = position.total_margin as i128;

    let total_margin_deposited = fill_event.taker_margin as i128;
    let margin_for_closing = (total_margin_deposited * closing_qty) / total_qty;
    let margin_for_opening = total_margin_deposited - margin_for_closing;
    let total_margin_deposited_u64: u64 = total_margin_deposited
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;

    require!(
        taker.locked_balance >= total_margin_deposited_u64,
        ErrorCode::InsufficientLockedBalance
    );

    taker.locked_balance = taker
        .locked_balance
        .checked_sub(total_margin_deposited_u64)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if margin_for_opening > 0 {
        let margin_open_u64: u64 = margin_for_opening
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;
        let transfer_accounts = Transfer {
            from: taker_ata.to_account_info(),
            to: margin_pool.to_account_info(),
            authority: taker_account_info,
        };
        let cpi_ctx = CpiContext::new(token_program.to_account_info(), transfer_accounts);
        transfer(cpi_ctx, margin_open_u64)?;
    }

    let pnl: i128 = if original_signed > 0 {
        fill_price
            .checked_sub(avg_entry_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_qty)
            .ok_or(ErrorCode::InvalidCalculation)?
    } else {
        avg_entry_price
            .checked_sub(fill_price)
            .ok_or(ErrorCode::InvalidCalculation)?
            .checked_mul(closing_qty)
            .ok_or(ErrorCode::InvalidCalculation)?
    };

    let final_amount_i128 = original_margin
        .checked_add(pnl)
        .ok_or(ErrorCode::InvalidCalculation)?;

    if final_amount_i128 > 0 {
        let final_amount: u64 = final_amount_i128
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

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
        msg!("No funds to transfer from closed position");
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

    if margin_for_closing > 0 {
        let margin_closing_u64: u64 = margin_for_closing
            .try_into()
            .map_err(|_| ErrorCode::InvalidCalculation)?;

        taker.balance = taker
            .balance
            .checked_add(margin_closing_u64)
            .ok_or(ErrorCode::InvalidCalculation)?;
    }

    msg!("Close and flip - PnL from closing: {}", pnl);

    let new_signed_qty = match fill_event.side {
        Side::Long => opening_qty as i64,
        Side::Short => -(opening_qty as i64),
    };

    position.net_size = new_signed_qty;
    position.average_entry_price = fill_event.price;
    position.total_margin = margin_for_opening
        .try_into()
        .map_err(|_| ErrorCode::InvalidCalculation)?;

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
