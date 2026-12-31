use std::path::PathBuf;

use lemma_interface::{
    pack_u64, ASSET_MINT_SEED, FAUCET_SEED, IX_ACCRUE_YIELD, IX_DEPOSIT, IX_FAUCET, IX_INITIALIZE,
    IX_REDEEM, IX_WITHDRAW, SHARE_MINT_SEED, VAULT_SEED, VAULT_TOKEN_SEED,
};
use lemma_math::{convert_to_assets, convert_to_shares};
use litesvm::LiteSVM;
use solana_address::Address;
use solana_instruction::{account_meta::AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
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

const PROGRAM_ID: Address =
    solana_address::address!("HnR8tE1mxiUjyJNirDmEFDvMrwCfacx46kxLDZYhajHe");
const SYSTEM_PROGRAM: Address = solana_address::address!("11111111111111111111111111111111");

fn program_bytes() -> Vec<u8> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop();
    path.push("programs/lemma-vault/target/deploy/lemma_vault.so");
    std::fs::read(&path).unwrap_or_else(|_| {
        panic!("build the program first: cargo-build-sbf --manifest-path programs/lemma-vault/Cargo.toml")
    })
}

fn pda(seeds: &[&[u8]]) -> (Address, u8) {
    Address::find_program_address(seeds, &PROGRAM_ID)
}

struct Env {
    svm: LiteSVM,
    payer: Keypair,
    vault: Address,
    asset_mint: Address,
    share_mint: Address,
    vault_token: Address,
}

impl Env {
    fn new() -> Self {
        let mut svm = LiteSVM::new();
        svm.add_program(PROGRAM_ID, &program_bytes()).unwrap();
        let payer = Keypair::new();
        svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
        let (vault, _) = pda(&[VAULT_SEED]);
        let (asset_mint, _) = pda(&[ASSET_MINT_SEED]);
        let (share_mint, _) = pda(&[SHARE_MINT_SEED]);
        let (vault_token, _) = pda(&[VAULT_TOKEN_SEED]);
        let mut env = Self {
            svm,
            payer,
            vault,
            asset_mint,
            share_mint,
            vault_token,
        };
        env.initialize();
        env
    }

    fn send(&mut self, ixs: &[Instruction], signers: &[&Keypair]) -> Result<(), String> {
        let tx = Transaction::new(
            signers,
            Message::new(ixs, Some(&signers[0].pubkey())),
            self.svm.latest_blockhash(),
        );
        self.svm
            .send_transaction(tx)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }

    fn initialize(&mut self) {
        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(self.payer.pubkey(), true),
                AccountMeta::new(self.vault, false),
                AccountMeta::new(self.asset_mint, false),
                AccountMeta::new(self.share_mint, false),
                AccountMeta::new(self.vault_token, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: vec![IX_INITIALIZE],
        };
        let payer = self.payer.insecure_clone();
        self.send(&[ix], &[&payer]).expect("initialize");
    }

    fn ata(&self, owner: &Address, mint: &Address) -> Address {
        get_associated_token_address(owner, mint)
    }

    fn ensure_ata(&mut self, owner: &Keypair, mint: &Address) -> Address {
        let ata = self.ata(&owner.pubkey(), mint);
        if self.svm.get_account(&ata).is_none() {
            let ix = create_associated_token_account(
                &self.payer.pubkey(),
                &owner.pubkey(),
                mint,
                &TOKEN_PROGRAM_ID,
            );
            let payer = self.payer.insecure_clone();
            self.send(&[ix], &[&payer]).expect("create ata");
        }
        ata
    }

    fn token_balance(&self, account: &Address) -> u64 {
        let data = self.svm.get_account(account).unwrap().data;
        TokenAccount::unpack(&data).unwrap().amount
    }

    fn mint_supply(&self, mint: &Address) -> u64 {
        let data = self.svm.get_account(mint).unwrap().data;
        Mint::unpack(&data).unwrap().supply
    }

    fn faucet(&mut self, user: &Keypair) {
        let user_asset = self.ensure_ata(user, &self.asset_mint.clone());
        let (receipt, _) = pda(&[FAUCET_SEED, user.pubkey().as_ref()]);
        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(user.pubkey(), true),
                AccountMeta::new_readonly(self.vault, false),
                AccountMeta::new(self.asset_mint, false),
                AccountMeta::new(user_asset, false),
                AccountMeta::new(receipt, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: vec![IX_FAUCET],
        };
        self.send(&[ix], &[user]).expect("faucet");
    }

    fn deposit(&mut self, user: &Keypair, amount: u64) -> Result<(), String> {
        let user_asset = self.ensure_ata(user, &self.asset_mint.clone());
        let user_share = self.ensure_ata(user, &self.share_mint.clone());
        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new_readonly(user.pubkey(), true),
                AccountMeta::new_readonly(self.vault, false),
                AccountMeta::new(user_asset, false),
                AccountMeta::new(self.vault_token, false),
                AccountMeta::new(self.share_mint, false),
                AccountMeta::new(user_share, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_u64(IX_DEPOSIT, amount).to_vec(),
        };
        self.send(&[ix], &[user])
    }

    fn redeem(&mut self, user: &Keypair, shares: u64) -> Result<(), String> {
        self.exit(user, IX_REDEEM, shares)
    }

    fn withdraw(&mut self, user: &Keypair, assets: u64) -> Result<(), String> {
        self.exit(user, IX_WITHDRAW, assets)
    }

    fn exit(&mut self, user: &Keypair, tag: u8, amount: u64) -> Result<(), String> {
        let user_asset = self.ata(&user.pubkey(), &self.asset_mint);
        let user_share = self.ata(&user.pubkey(), &self.share_mint);
        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new_readonly(user.pubkey(), true),
                AccountMeta::new_readonly(self.vault, false),
                AccountMeta::new(user_asset, false),
                AccountMeta::new(self.vault_token, false),
                AccountMeta::new(self.share_mint, false),
                AccountMeta::new(user_share, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_u64(tag, amount).to_vec(),
        };
        self.send(&[ix], &[user])
    }

    fn harvest(&mut self, amount: u64) -> Result<(), String> {
        let source = self.ata(&self.payer.pubkey(), &self.asset_mint);
        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new_readonly(self.payer.pubkey(), true),
                AccountMeta::new_readonly(self.vault, false),
                AccountMeta::new(source, false),
                AccountMeta::new(self.vault_token, false),
                AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            ],
            data: pack_u64(IX_ACCRUE_YIELD, amount).to_vec(),
        };
        let payer = self.payer.insecure_clone();
        self.send(&[ix], &[&payer])
    }
}

#[test]
fn faucet_deposit_redeem_round_trip() {
    let mut env = Env::new();
    let user = Keypair::new();
    env.svm.airdrop(&user.pubkey(), 1_000_000_000).unwrap();
    env.faucet(&user);
    let asset = env.ata(&user.pubkey(), &env.asset_mint);
    assert_eq!(env.token_balance(&asset), lemma_interface::FAUCET_AMOUNT);

    let deposit = 100_000_000;
    env.deposit(&user, deposit).unwrap();
    let shares = env.token_balance(&env.ata(&user.pubkey(), &env.share_mint));
    let expected = convert_to_shares(deposit, 0, 0).unwrap();
    assert_eq!(shares, expected);

    env.redeem(&user, shares).unwrap();
    let back = env.token_balance(&asset);
    assert!(back <= lemma_interface::FAUCET_AMOUNT);
    assert!(back + deposit >= lemma_interface::FAUCET_AMOUNT);
    assert_eq!(env.mint_supply(&env.share_mint), 0);
    assert_eq!(env.token_balance(&env.vault_token), 0);
}

#[test]
fn harvest_raises_share_price() {
    let mut env = Env::new();
    env.faucet(&env.payer.insecure_clone());
    env.deposit(&env.payer.insecure_clone(), 200_000_000).unwrap();
    let shares = env.mint_supply(&env.share_mint);
    let assets_before = env.token_balance(&env.vault_token);
    let claim_before = convert_to_assets(shares, assets_before, shares).unwrap();
    env.harvest(50_000_000).unwrap();
    let assets_after = env.token_balance(&env.vault_token);
    let claim_after = convert_to_assets(shares, assets_after, shares).unwrap();
    assert_eq!(assets_after, assets_before + 50_000_000);
    assert!(claim_after > claim_before);
}

#[test]
fn zero_deposit_rejected() {
    let mut env = Env::new();
    env.faucet(&env.payer.insecure_clone());
    let err = env.deposit(&env.payer.insecure_clone(), 0).unwrap_err();
    assert!(err.contains("Custom") || err.contains("0x"));
}

#[test]
fn inflation_attack_does_not_wipe_victim() {
    let mut env = Env::new();
    let attacker = Keypair::new();
    let victim = Keypair::new();
    env.svm.airdrop(&attacker.pubkey(), 1_000_000_000).unwrap();
    env.svm.airdrop(&victim.pubkey(), 1_000_000_000).unwrap();
    env.faucet(&attacker);
    env.faucet(&victim);

    env.deposit(&attacker, 1).unwrap();
    // Donate a large balance straight into the vault token account.
    let attacker_asset = env.ata(&attacker.pubkey(), &env.asset_mint);
    let donation = 400_000_000;
    let ix = spl_token_interface::instruction::transfer(
        &TOKEN_PROGRAM_ID,
        &attacker_asset,
        &env.vault_token,
        &attacker.pubkey(),
        &[],
        donation,
    )
    .unwrap();
    env.send(&[ix], &[&attacker]).unwrap();

    let victim_deposit = 400_000_000;
    env.deposit(&victim, victim_deposit).unwrap();
    let victim_shares = env.token_balance(&env.ata(&victim.pubkey(), &env.share_mint));
    assert!(victim_shares > 0);
    env.redeem(&victim, victim_shares).unwrap();
    let victim_back = env.token_balance(&env.ata(&victim.pubkey(), &env.asset_mint));
    // Victim started with FAUCET_AMOUNT and spent victim_deposit.
    let recovered = victim_back + victim_deposit - lemma_interface::FAUCET_AMOUNT;
    assert!(recovered > victim_deposit / 2);
}

#[test]
fn withdraw_exact_assets() {
    let mut env = Env::new();
    env.faucet(&env.payer.insecure_clone());
    env.deposit(&env.payer.insecure_clone(), 50_000_000).unwrap();
    let before = env.token_balance(&env.ata(&env.payer.pubkey(), &env.asset_mint));
    env.withdraw(&env.payer.insecure_clone(), 10_000_000).unwrap();
    let after = env.token_balance(&env.ata(&env.payer.pubkey(), &env.asset_mint));
    assert_eq!(after, before + 10_000_000);
}

#[test]
fn unauthorized_harvest_rejected() {
    let mut env = Env::new();
    let stranger = Keypair::new();
    env.svm.airdrop(&stranger.pubkey(), 1_000_000_000).unwrap();
    env.faucet(&stranger);
    let source = env.ata(&stranger.pubkey(), &env.asset_mint);
    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new_readonly(stranger.pubkey(), true),
            AccountMeta::new_readonly(env.vault, false),
            AccountMeta::new(source, false),
            AccountMeta::new(env.vault_token, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        ],
        data: pack_u64(IX_ACCRUE_YIELD, 1).to_vec(),
    };
    assert!(env.send(&[ix], &[&stranger]).is_err());
}

#[test]
fn property_round_trip_matches_math() {
    let mut env = Env::new();
    env.faucet(&env.payer.insecure_clone());
    for amount in [1_000u64, 50_000, 1_000_000, 7_777_777] {
        let assets = env.token_balance(&env.vault_token);
        let shares = env.mint_supply(&env.share_mint);
        let minted = convert_to_shares(amount, assets, shares).unwrap();
        env.deposit(&env.payer.insecure_clone(), amount).unwrap();
        let out_shares = env.token_balance(&env.ata(&env.payer.pubkey(), &env.share_mint));
        env.redeem(&env.payer.insecure_clone(), minted).unwrap();
        assert!(out_shares >= minted);
    }
}
