//! Wire format shared by the program, the CLI, and the tests.

#![no_std]

pub use lemma_math::{
    convert_to_assets, convert_to_shares, shares_for_assets, DECIMALS, VIRTUAL_ASSETS,
    VIRTUAL_SHARES,
};

pub const VAULT_SEED: &[u8] = b"vault";
pub const ASSET_MINT_SEED: &[u8] = b"asset_mint";
pub const SHARE_MINT_SEED: &[u8] = b"share_mint";
pub const VAULT_TOKEN_SEED: &[u8] = b"vault_token";
pub const FAUCET_SEED: &[u8] = b"faucet";

pub const IX_INITIALIZE: u8 = 0;
pub const IX_FAUCET: u8 = 1;
pub const IX_DEPOSIT: u8 = 2;
pub const IX_REDEEM: u8 = 3;
pub const IX_WITHDRAW: u8 = 4;
pub const IX_ACCRUE_YIELD: u8 = 5;
pub const IX_SET_HARVEST_AUTHORITY: u8 = 6;

/// 1,000.000000 lUSD per faucet claim.
pub const FAUCET_AMOUNT: u64 = 1_000_000_000;

/// Seconds between faucet claims for one wallet.
pub const FAUCET_COOLDOWN_SECS: i64 = 3_600;

pub const VAULT_STATE_LEN: usize = 8 + 1 + 1 + 1 + 1 + 32 + 32 + 32 + 32;
pub const FAUCET_RECEIPT_LEN: usize = 8 + 8;

pub const VAULT_DISCRIMINATOR: [u8; 8] = *b"lemmaV1\0";
pub const FAUCET_DISCRIMINATOR: [u8; 8] = *b"lemmaF1\0";

pub const ASSET_SYMBOL: &str = "lUSD";
pub const SHARE_SYMBOL: &str = "lmaUSD";

/// Pack a tag-only instruction.
pub fn pack_tag(tag: u8) -> [u8; 1] {
    [tag]
}

/// Pack a tag plus a little-endian `u64`.
pub fn pack_u64(tag: u8, amount: u64) -> [u8; 9] {
    let mut out = [0u8; 9];
    out[0] = tag;
    out[1..9].copy_from_slice(&amount.to_le_bytes());
    out
}

/// Pack a tag plus a 32-byte address.
pub fn pack_pubkey(tag: u8, key: &[u8; 32]) -> [u8; 33] {
    let mut out = [0u8; 33];
    out[0] = tag;
    out[1..33].copy_from_slice(key);
    out
}

pub fn read_u64(data: &[u8]) -> Option<u64> {
    if data.len() < 8 {
        return None;
    }
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&data[..8]);
    Some(u64::from_le_bytes(buf))
}
