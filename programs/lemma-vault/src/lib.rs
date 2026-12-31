//! Lemma vault program.
//!
//! Share math lives in `lemma-math` and is the same conversion the Lean
//! model proves. Total assets are the vault token account balance.
//! Total shares are the share mint supply.

pub mod error;
pub mod processor;
pub mod state;

use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, pubkey::Pubkey,
};

solana_program::declare_id!("HnR8tE1mxiUjyJNirDmEFDvMrwCfacx46kxLDZYhajHe");

#[cfg(not(feature = "no-entrypoint"))]
solana_program::entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    processor::process(program_id, accounts, instruction_data)
}
