use anchor_lang::prelude::*;
use crate::accounts::initialize_user::InitializeUser;

pub fn handler(ctx: Context<InitializeUser>, name: String) -> Result<()> {
    let user = &mut ctx.accounts.user;
    user.name = name;
    user.user_ata = ctx.accounts.user_ata.key();
    user.balance = 0;
    Ok(())
}
