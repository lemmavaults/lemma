use lemma_interface::{FAUCET_DISCRIMINATOR, FAUCET_RECEIPT_LEN, VAULT_DISCRIMINATOR, VAULT_STATE_LEN};
use solana_program::{program_error::ProgramError, pubkey::Pubkey};

use crate::error::VaultError;

#[derive(Clone, Copy, Debug)]
pub struct VaultState {
    pub vault_bump: u8,
    pub asset_mint_bump: u8,
    pub share_mint_bump: u8,
    pub vault_token_bump: u8,
    pub harvest_authority: Pubkey,
    pub asset_mint: Pubkey,
    pub share_mint: Pubkey,
    pub vault_token: Pubkey,
}

impl VaultState {
    pub fn pack(&self, dst: &mut [u8]) -> Result<(), ProgramError> {
        if dst.len() < VAULT_STATE_LEN {
            return Err(VaultError::Uninitialized.into());
        }
        dst[..8].copy_from_slice(&VAULT_DISCRIMINATOR);
        dst[8] = self.vault_bump;
        dst[9] = self.asset_mint_bump;
        dst[10] = self.share_mint_bump;
        dst[11] = self.vault_token_bump;
        dst[12..44].copy_from_slice(self.harvest_authority.as_ref());
        dst[44..76].copy_from_slice(self.asset_mint.as_ref());
        dst[76..108].copy_from_slice(self.share_mint.as_ref());
        dst[108..140].copy_from_slice(self.vault_token.as_ref());
        Ok(())
    }

    pub fn unpack(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() < VAULT_STATE_LEN || src[..8] != VAULT_DISCRIMINATOR {
            return Err(VaultError::Uninitialized.into());
        }
        Ok(Self {
            vault_bump: src[8],
            asset_mint_bump: src[9],
            share_mint_bump: src[10],
            vault_token_bump: src[11],
            harvest_authority: Pubkey::new_from_array(src[12..44].try_into().unwrap()),
            asset_mint: Pubkey::new_from_array(src[44..76].try_into().unwrap()),
            share_mint: Pubkey::new_from_array(src[76..108].try_into().unwrap()),
            vault_token: Pubkey::new_from_array(src[108..140].try_into().unwrap()),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FaucetReceipt {
    pub last_claim_unix: i64,
}

impl FaucetReceipt {
    pub fn pack(&self, dst: &mut [u8]) -> Result<(), ProgramError> {
        if dst.len() < FAUCET_RECEIPT_LEN {
            return Err(VaultError::Uninitialized.into());
        }
        dst[..8].copy_from_slice(&FAUCET_DISCRIMINATOR);
        dst[8..16].copy_from_slice(&self.last_claim_unix.to_le_bytes());
        Ok(())
    }

    pub fn unpack(src: &[u8]) -> Result<Self, ProgramError> {
        if src.len() < FAUCET_RECEIPT_LEN || src[..8] != FAUCET_DISCRIMINATOR {
            return Err(VaultError::Uninitialized.into());
        }
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&src[8..16]);
        Ok(Self {
            last_claim_unix: i64::from_le_bytes(buf),
        })
    }

    pub fn is_initialized(src: &[u8]) -> bool {
        src.len() >= FAUCET_RECEIPT_LEN && src[..8] == FAUCET_DISCRIMINATOR
    }
}
