use crate::state::queue::EventQueue;
use anchor_lang::prelude::*;

#[derive(Accounts, AnchorDeserialize, AnchorSerialize)]
pub struct ResetEventQueue<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"event-queue"],
        bump
    )]
    pub event_queue: AccountLoader<'info, EventQueue>,
}
