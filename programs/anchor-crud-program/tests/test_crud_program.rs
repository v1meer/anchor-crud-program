use mollusk_svm::{Mollusk, result::Check};

use anchor_lang::{AnchorSerialize, InstructionData, ToAccountMetas};

use solana_sdk::{
    signature::{Signer, Keypair},
    pubkey::Pubkey,
    instruction::Instruction,
    system_program::ID as system_program,
    native_token::LAMPORTS_PER_SOL,
    native_loader::ID as native_loader,
    account::Account,
};

use anchor_crud_program::state::JournalEntry;

#[test]
fn test_crud_program() {
    let program_id = anchor_crud_program::id();

    let mollusk = Mollusk::new(&program_id, "anchor_crud_program");

    let title = String::from("Morning notes");
    let message = String::from("Woke at 07:10. Coffee, wrote TODOs.");
    let updated_message = String::from("Woke at 07:10. Coffee, wrote TODOs. Planning to refactor poll handler today");

    let owner = Keypair::new().pubkey();
    let (journal_entry, journal_entry_bump) = Pubkey::find_program_address(
        &[owner.as_ref(), title.as_bytes()], 
        &program_id,
    );

    let create_journal_entry_ix = Instruction::new_with_bytes(
        program_id, 
        &anchor_crud_program::instruction::CreateJournalEntry {
            title: title.clone(),
            message: message.clone(),
        }.data(), 
        anchor_crud_program::accounts::CreateJournalEntry {
            journal_entry,
            owner,
            system_program
        }.to_account_metas(None),
    );

    let expected_journal_entry_state = JournalEntry {
        owner,
        title: title.clone(),
        message: message.clone(),
        bump: journal_entry_bump,
    }.try_to_vec().unwrap();

    let create_journal_entry_ix_checks = [
        Check::success(),
        Check::account(&journal_entry)
            .data_slice(8, &expected_journal_entry_state)
            .build(),
    ];

    let update_journal_entry_ix = Instruction::new_with_bytes(
        program_id, 
        &anchor_crud_program::instruction::UpdateJournalEntry{
            title: title.clone(),
            message: updated_message.clone(),
        }.data(), 
        anchor_crud_program::accounts::UpdateJournalEntry{
            journal_entry,
            owner,
            system_program,
        }.to_account_metas(None),
    );

    let expected_journal_entry_state = JournalEntry {
        owner,
        title: title.clone(),
        message: updated_message.clone(),
        bump: journal_entry_bump
    }.try_to_vec().unwrap();

    let update_journal_entry_ix_checks = [
        Check::success(),
        Check::account(&journal_entry)
            .data_slice(8, &expected_journal_entry_state)
            .build(),
    ];

    let delete_journal_entry_ix = Instruction::new_with_bytes(
        program_id, 
        &anchor_crud_program::instruction::DeleteJournalEntry {
            title: title.clone(),
        }.data(), 
        anchor_crud_program::accounts::DeleteJournalEntry {
            journal_entry,
            owner,
        }.to_account_metas(None),
    );

    let delete_journal_entry_ix_checks = [
        Check::success(),
        Check::account(&journal_entry)
            .closed()
            .build(),
    ];

    mollusk.process_and_validate_instruction_chain(
        &[
            (&create_journal_entry_ix, &create_journal_entry_ix_checks),
            (&update_journal_entry_ix, &update_journal_entry_ix_checks),
            (&delete_journal_entry_ix, &delete_journal_entry_ix_checks),
        ], 
        &[
            (owner, Account::new(LAMPORTS_PER_SOL, 0, &system_program)),
            (journal_entry, Account::new(0, 0, &system_program)),
            (system_program, Account {lamports: 0, data: vec![], owner: native_loader, executable: true, rent_epoch: 0}),
        ],
    );
}
