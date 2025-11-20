use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Transfer};

use crate::contexts::user_deposit::UserDeposit;

pub fn handler(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
    let user = &mut ctx.accounts.user;

    let transfer_accounts = Transfer {
        from: ctx.accounts.user_wallet_ata.to_account_info(),
        to: ctx.accounts.user_ata.to_account_info(),
        authority: ctx.accounts.signer.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );

    transfer(cpi_ctx, amount)?;

    user.balance += amount;

    Ok(())
}
