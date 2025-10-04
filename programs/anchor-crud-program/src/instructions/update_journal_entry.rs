use anchor_lang::prelude::*;

use crate::state::JournalEntry;


pub fn handler(
    ctx: Context<UpdateJournalEntry>,
    _title: String,
    message: String,
) -> Result<()> {
    let journal_entry = &mut ctx.accounts.journal_entry;

    journal_entry.message = message;

    Ok(())
}

#[derive(Accounts)]
#[instruction(title: String, message: String)]
pub struct UpdateJournalEntry<'info> {
    #[account(
        mut,
        seeds = [owner.key().as_ref(), title.as_bytes()],
        bump = journal_entry.bump,
        realloc = JournalEntry::space(&title, &message),
        realloc::payer = owner,
        realloc::zero = false,
    )]
    pub journal_entry: Account<'info, JournalEntry>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}