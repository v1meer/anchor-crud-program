use anchor_lang::prelude::*;

use crate::state::JournalEntry;

pub fn handler(
    ctx: Context<CreateJournalEntry>,
    title: String,
    message: String,
) -> Result<()> {
    let journal_entry = &mut ctx.accounts.journal_entry;

    journal_entry.set_inner(
        JournalEntry { 
            owner: ctx.accounts.owner.key(), 
            title, 
            message,
            bump: ctx.bumps.journal_entry,
        }
    );

    Ok(())
}

#[derive(Accounts)]
#[instruction(title: String, message: String)]
pub struct CreateJournalEntry<'info> {
    #[account(
        init,
        space = JournalEntry::space(&title, &message),
        payer = owner,
        seeds = [owner.key().as_ref(), title.as_bytes()],
        bump,
    )]
    pub journal_entry: Account<'info, JournalEntry>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}