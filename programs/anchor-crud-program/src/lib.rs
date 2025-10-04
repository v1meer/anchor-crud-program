pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("7gPVqUvH64aCjg7D1jKQUewT3gtjarmPHWWfFxDxRMvE");

#[program]
pub mod anchor_crud_program {
    use super::*;

    pub fn create_journal_entry(
        ctx: Context<CreateJournalEntry>,
        title: String,
        message: String,
    ) -> Result<()> {
        create_journal_entry::handler(
            ctx,
            title,
            message,
        )
    }

    pub fn update_journal_entry(
        ctx: Context<UpdateJournalEntry>,
        title: String,
        message: String,
    ) -> Result<()> {
        update_journal_entry::handler(
            ctx,
            title,
            message,
        )
    }

    pub fn delete_journal_entry(
        ctx: Context<DeleteJournalEntry>,
        title: String,
    ) -> Result<()> {
        delete_journal_entry::handler(
            ctx,
            title,
        )
    }
}
