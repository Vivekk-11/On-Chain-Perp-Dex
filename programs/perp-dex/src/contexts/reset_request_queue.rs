
use anchor_lang::prelude::*;
use crate::state::queue::RequestQueue;

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct ResetRequestQueue<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"request-queue"],
        bump
    )]
    pub request_queue: AccountLoader<'info, RequestQueue>,
}
