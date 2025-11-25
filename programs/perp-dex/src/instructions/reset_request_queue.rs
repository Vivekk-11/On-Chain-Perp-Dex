use anchor_lang::prelude::*;

use crate::contexts::reset_request_queue::ResetRequestQueue;

pub fn handler(ctx: Context<ResetRequestQueue>) -> Result<()> {
    let request_queue = &mut ctx.accounts.request_queue.load_mut()?;

    request_queue.header.head = 0;
    request_queue.header.tail = 0;
    request_queue.header.count = 0;
    request_queue.header.next_sequence_number = 0;

    Ok(())
}
