use std::{fs, path::Path};

use anyhow::{anyhow, bail, Context, Result};
use lemma_interface::{
    pack_tag, pack_u64, ASSET_MINT_SEED, FAUCET_SEED, IX_ACCRUE_YIELD, IX_DEPOSIT, IX_FAUCET,
    IX_INITIALIZE, IX_REDEEM, IX_WITHDRAW, SHARE_MINT_SEED, VAULT_DISCRIMINATOR, VAULT_SEED,
    VAULT_STATE_LEN, VAULT_TOKEN_SEED,
};
use lemma_math::convert_to_assets;
use serde::Serialize;
use solana_address::Address;
use solana_hash::Hash;
use solana_instruction::{account_meta::AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_program_pack::Pack;
use solana_signer::Signer;
use solana_transaction::Transaction;
use spl_associated_token_account_interface::{
    address::get_associated_token_address,
    instruction::create_associated_token_account,
};
use spl_token_interface::{
    state::{Account as TokenAccount, Mint},
    ID as TOKEN_PROGRAM_ID,
};

use crate::{
    amount::format_price,
    config::Config,
    rpc::{Confirmation, Rpc},
};

const SYSTEM_PROGRAM: Address = solana_address::address!("11111111111111111111111111111111");
const BPF_LOADER: &str = "BPFLoaderUpgradeab1e11111111111111111111111";
const MIN_FEE_LAMPORTS: u64 = 10_000_000;

pub struct Client {
    pub cfg: Config,
    pub rpc: Rpc,
    pub payer: Keypair,
    pub program_id: Address,
}

#[derive(Serialize)]
pub struct TxResult {
    pub signature: String,
    pub slot: u64,
    pub confirmation: String,
    pub explorer: String,
}

#[derive(Serialize)]
pub struct Status {
    pub cluster: String,
    pub program_id: String,
    pub vault: String,
    pub asset_mint: String,
    pub share_mint: String,
    pub harvest_authority: String,
    pub tvl: u64,
    pub tvl_display: String,
    pub share_supply: u64,
    pub share_supply_display: String,
    pub share_price: String,
    pub wallet: String,
    pub wallet_sol_lamports: u64,
    pub wallet_assets: u64,
    pub wallet_assets_display: String,
    pub wallet_shares: u64,
    pub wallet_shares_display: String,
    pub position_assets: u64,
    pub position_display: String,
}

impl Client {
    pub fn connect(path: &Path) -> Result<Self> {
        let cfg = Config::load(path)?;
        let payer = load_keypair(&cfg.keypair)?;
        let program_id: Address = cfg
            .program_id
            .parse()
            .map_err(|_| anyhow!("invalid program id"))?;
        let client = Self {
            rpc: Rpc::new(&cfg.rpc_url),
            cfg,
            payer,
            program_id,
        };
        client.require_program()?;
        Ok(client)
    }

    pub fn explorer(&self, signature: &str) -> String {
        let cluster = if self.cfg.cluster == "devnet" || self.cfg.cluster == "testnet" {
            format!("?cluster={}", self.cfg.cluster)
        } else {
            String::new()
        };
        format!("https://explorer.solana.com/tx/{signature}{cluster}")
    }

    fn pda(&self, seeds: &[&[u8]]) -> Address {
        Address::find_program_address(seeds, &self.program_id).0
    }

    fn require_program(&self) -> Result<()> {
        match self.rpc.account(&self.program_id.to_string())? {
            Some(account) if account.owner == BPF_LOADER => Ok(()),
            Some(account) => bail!(
                "account {} is not an upgradeable program (owner {})",
                self.program_id,
                account.owner
            ),
            None => bail!(
                "program {} is not deployed on {}",
                self.program_id,
                self.cfg.cluster
            ),
        }
    }

    fn require_vault(&self) -> Result<VaultView> {
        let vault = self.pda(&[VAULT_SEED]);
        let account = self
            .rpc
            .account(&vault.to_string())?
            .ok_or_else(|| anyhow!("vault is not initialized. Run lemma initialize-vault."))?;
        if account.owner != self.program_id.to_string() {
            bail!("vault is not initialized. Run lemma initialize-vault.");
        }
        VaultView::unpack(&account.data)
    }

    fn require_fee_balance(&self) -> Result<()> {
        let lamports = self.rpc.balance(&self.payer.pubkey().to_string())?;
        if lamports < MIN_FEE_LAMPORTS {
            bail!(
                "wallet {} has {} lamports. Fund it with SOL for fees and rent.",
                self.payer.pubkey(),
                lamports
            );
        }
        Ok(())
    }

    fn send(&self, ixs: &[Instruction]) -> Result<TxResult> {
        self.require_fee_balance()?;
        let blockhash = self.rpc.latest_blockhash()?;
        let hash: Hash = blockhash.parse().map_err(|_| anyhow!("bad blockhash"))?;
        let mut tx = Transaction::new_with_payer(ixs, Some(&self.payer.pubkey()));
        tx.sign(&[&self.payer], hash);
        let bytes = bincode_tx(&tx)?;
        let signature = self.rpc.send_transaction(&bytes)?;
        let Confirmation { slot, status } = self.rpc.confirm(&signature)?;
        Ok(TxResult {
            explorer: self.explorer(&signature),
            signature,
            slot,
            confirmation: status,
        })
    }

    fn ensure_ata(&self, mint: &Address) -> Result<Vec<Instruction>> {
        let ata = get_associated_token_address(&self.payer.pubkey(), mint);
        if self.rpc.account_data(&ata.to_string())?.is_none() {
            Ok(vec![create_associated_token_account(
                &self.payer.pubkey(),
                &self.payer.pubkey(),
                mint,
                &TOKEN_PROGRAM_ID,
            )])
        } else {
            Ok(vec![])
        }
    }

    pub fn initialize_vault(&self) -> Result<TxResult> {
        if self.require_vault().is_ok() {
            bail!("vault is already initialized");
        }
        let vault = self.pda(&[VAULT_SEED]);
        let asset = self.pda(&[ASSET_MINT_SEED]);
        let share = self.pda(&[SHARE_MINT_SEED]);
        let token = self.pda(&[VAULT_TOKEN_SEED]);
        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(self.payer.pubkey(), true),
                AccountMeta::new(vault, false),
                AccountMeta::new(asset, false),
                AccountMeta::new(share, false),
                AccountMeta::new(token, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_tag(IX_INITIALIZE).to_vec(),
        };
        self.send(&[ix])
    }

    pub fn faucet(&self) -> Result<TxResult> {
        self.require_vault()?;
        let asset = self.pda(&[ASSET_MINT_SEED]);
        let vault = self.pda(&[VAULT_SEED]);
        let user_asset = get_associated_token_address(&self.payer.pubkey(), &asset);
        let (receipt, _) =
            Address::find_program_address(&[FAUCET_SEED, self.payer.pubkey().as_ref()], &self.program_id);
        let mut ixs = self.ensure_ata(&asset)?;
        ixs.push(Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(self.payer.pubkey(), true),
                AccountMeta::new_readonly(vault, false),
                AccountMeta::new(asset, false),
                AccountMeta::new(user_asset, false),
                AccountMeta::new(receipt, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_tag(IX_FAUCET).to_vec(),
        });
        self.send(&ixs)
    }

    pub fn deposit(&self, amount: u64) -> Result<(TxResult, u64)> {
        if amount == 0 {
            bail!("deposit amount must be greater than zero");
        }
        self.require_vault()?;
        let before = self.token_amount(&self.share_ata()?)?.unwrap_or(0);
        let tx = self.token_op(IX_DEPOSIT, amount)?;
        let after = self.token_amount(&self.share_ata()?)?.unwrap_or(0);
        Ok((tx, after.saturating_sub(before)))
    }

    pub fn redeem(&self, shares: u64) -> Result<(TxResult, u64)> {
        if shares == 0 {
            bail!("redeem amount must be greater than zero");
        }
        self.require_vault()?;
        let before = self.token_amount(&self.asset_ata()?)?.unwrap_or(0);
        let tx = self.token_op(IX_REDEEM, shares)?;
        let after = self.token_amount(&self.asset_ata()?)?.unwrap_or(0);
        Ok((tx, after.saturating_sub(before)))
    }

    pub fn withdraw(&self, amount: u64) -> Result<(TxResult, u64)> {
        if amount == 0 {
            bail!("withdraw amount must be greater than zero");
        }
        self.require_vault()?;
        let before = self.token_amount(&self.share_ata()?)?.unwrap_or(0);
        let tx = self.token_op(IX_WITHDRAW, amount)?;
        let after = self.token_amount(&self.share_ata()?)?.unwrap_or(0);
        Ok((tx, before.saturating_sub(after)))
    }

    pub fn harvest(&self, amount: u64) -> Result<TxResult> {
        if amount == 0 {
            bail!("harvest amount must be greater than zero");
        }
        let vault = self.require_vault()?;
        if vault.harvest_authority != self.payer.pubkey().to_string() {
            bail!(
                "wallet {} is not the harvest authority {}",
                self.payer.pubkey(),
                vault.harvest_authority
            );
        }
        let token = self.pda(&[VAULT_TOKEN_SEED]);
        let source = self.asset_ata()?;
        let available = self.token_amount(&source)?.unwrap_or(0);
        if available < amount {
            bail!(
                "harvest needs {} lUSD in the authority wallet, found {}",
                crate::amount::format_amount(amount),
                crate::amount::format_amount(available)
            );
        }
        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(self.payer.pubkey(), true),
                AccountMeta::new_readonly(self.pda(&[VAULT_SEED]), false),
                AccountMeta::new(source, false),
                AccountMeta::new(token, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_u64(IX_ACCRUE_YIELD, amount).to_vec(),
        };
        self.send(&[ix])
    }

    pub fn status(&self) -> Result<Status> {
        let vault_view = self.require_vault()?;
        let vault = self.pda(&[VAULT_SEED]);
        let asset = self.pda(&[ASSET_MINT_SEED]);
        let share = self.pda(&[SHARE_MINT_SEED]);
        let token = self.pda(&[VAULT_TOKEN_SEED]);
        let tvl = self.token_amount(&token)?.unwrap_or(0);
        let share_supply = self
            .rpc
            .account_data(&share.to_string())?
            .map(|data| Mint::unpack(&data).map(|m| m.supply).unwrap_or(0))
            .unwrap_or(0);
        let wallet_assets = self.token_amount(&self.asset_ata()?)?.unwrap_or(0);
        let wallet_shares = self.token_amount(&self.share_ata()?)?.unwrap_or(0);
        let position = convert_to_assets(wallet_shares, tvl, share_supply).unwrap_or(0);
        let wallet_sol = self.rpc.balance(&self.payer.pubkey().to_string())?;
        Ok(Status {
            cluster: self.cfg.cluster.clone(),
            program_id: self.program_id.to_string(),
            vault: vault.to_string(),
            asset_mint: asset.to_string(),
            share_mint: share.to_string(),
            harvest_authority: vault_view.harvest_authority,
            tvl,
            tvl_display: crate::amount::format_amount(tvl),
            share_supply,
            share_supply_display: crate::amount::format_amount(share_supply),
            share_price: format_price(tvl, share_supply),
            wallet: self.payer.pubkey().to_string(),
            wallet_sol_lamports: wallet_sol,
            wallet_assets,
            wallet_assets_display: crate::amount::format_amount(wallet_assets),
            wallet_shares,
            wallet_shares_display: crate::amount::format_amount(wallet_shares),
            position_assets: position,
            position_display: crate::amount::format_amount(position),
        })
    }

    fn asset_ata(&self) -> Result<Address> {
        Ok(get_associated_token_address(
            &self.payer.pubkey(),
            &self.pda(&[ASSET_MINT_SEED]),
        ))
    }

    fn share_ata(&self) -> Result<Address> {
        Ok(get_associated_token_address(
            &self.payer.pubkey(),
            &self.pda(&[SHARE_MINT_SEED]),
        ))
    }

    fn token_op(&self, tag: u8, amount: u64) -> Result<TxResult> {
        let asset = self.pda(&[ASSET_MINT_SEED]);
        let share = self.pda(&[SHARE_MINT_SEED]);
        let vault = self.pda(&[VAULT_SEED]);
        let token = self.pda(&[VAULT_TOKEN_SEED]);
        let user_asset = get_associated_token_address(&self.payer.pubkey(), &asset);
        let user_share = get_associated_token_address(&self.payer.pubkey(), &share);
        let mut ixs = self.ensure_ata(&asset)?;
        ixs.extend(self.ensure_ata(&share)?);
        ixs.push(Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(self.payer.pubkey(), true),
                AccountMeta::new_readonly(vault, false),
                AccountMeta::new(user_asset, false),
                AccountMeta::new(token, false),
                AccountMeta::new(share, false),
                AccountMeta::new(user_share, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_u64(tag, amount).to_vec(),
        });
        self.send(&ixs)
    }

    fn token_amount(&self, account: &Address) -> Result<Option<u64>> {
        match self.rpc.account_data(&account.to_string())? {
            None => Ok(None),
            Some(data) => Ok(Some(TokenAccount::unpack(&data).map(|a| a.amount).unwrap_or(0))),
        }
    }
}

struct VaultView {
    harvest_authority: String,
}

impl VaultView {
    fn unpack(data: &[u8]) -> Result<Self> {
        if data.len() < VAULT_STATE_LEN || data[..8] != VAULT_DISCRIMINATOR {
            bail!("vault is not initialized. Run lemma initialize-vault.");
        }
        let harvest = Address::new_from_array(data[12..44].try_into().unwrap());
        Ok(Self {
            harvest_authority: harvest.to_string(),
        })
    }
}

fn load_keypair(path: &str) -> Result<Keypair> {
    let text = fs::read_to_string(path).with_context(|| format!("read keypair {path}"))?;
    let bytes: Vec<u8> = serde_json::from_str(&text).context("keypair json")?;
    Keypair::try_from(bytes.as_slice()).map_err(|_| anyhow!("keypair must be 64 bytes"))
}

fn bincode_tx(tx: &Transaction) -> Result<Vec<u8>> {
    bincode::serialize(tx).context("serialize transaction")
}
