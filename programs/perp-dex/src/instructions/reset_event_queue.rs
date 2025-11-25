use anchor_lang::prelude::*;

use crate::contexts::reset_event_queue::ResetEventQueue;

pub fn handler(ctx: Context<ResetEventQueue>) -> Result<()> {
    let event_queue = &mut ctx.accounts.event_queue.load_mut()?;

    event_queue.header.head = 0;
    event_queue.header.tail = 0;
    event_queue.header.count = 0;

    Ok(())
}
