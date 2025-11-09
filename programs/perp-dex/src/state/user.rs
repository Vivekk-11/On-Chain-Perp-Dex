use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct User {
    #[max_len(100)]
    pub name: String,
    pub user_ata: Pubkey,
    pub balance: u64,
}
