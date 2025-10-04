use anchor_lang::prelude::*;

use crate::state::JournalEntry;

pub fn handler(
    _ctx: Context<DeleteJournalEntry>,
    _title: String,
) -> Result<()> {
    Ok(())
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct DeleteJournalEntry<'info> {
    #[account(
        mut,
        close = owner,
        seeds = [owner.key().as_ref(), title.as_bytes()],
        bump = journal_entry.bump,
    )]
    pub journal_entry: Account<'info, JournalEntry>,
    #[account(mut)]
    pub owner: Signer<'info>,
}