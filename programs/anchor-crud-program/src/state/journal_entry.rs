use anchor_lang::prelude::*;

use crate::constants::{
    ANCHOR_DISCRIMINATOR_SIZE,
    PUBKEY_SIZE,
    STRING_LENGTH_PREFIX,
    ANCHOR_BUMP_SIZE,
};

#[account]
pub struct JournalEntry {
    pub owner: Pubkey,
    pub title: String,
    pub message: String,
    pub bump: u8,
}

impl JournalEntry {
    pub fn space(title: &str, message: &str) -> usize {
        ANCHOR_DISCRIMINATOR_SIZE +
        PUBKEY_SIZE +
        STRING_LENGTH_PREFIX +
        title.len() +
        STRING_LENGTH_PREFIX +
        message.len() +
        ANCHOR_BUMP_SIZE
    }
}