use crate::contexts::initialize_user::InitializeUser;
use anchor_lang::prelude::*;

pub fn handler(ctx: Context<InitializeUser>, name: String) -> Result<()> {
    let user = &mut ctx.accounts.user;
    user.name = name;
    user.user_ata = ctx.accounts.user_ata.key();
    user.balance = 0;
    user.owner = ctx.accounts.signer.key();
    Ok(())
}
