mod amount;
mod chain;
mod config;
mod proofs;
mod rpc;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{
    amount::{format_amount, parse_amount},
    chain::{Client, TxResult},
    config::{config_path, Config},
};

#[derive(Parser)]
#[command(
    name = "lemma",
    version,
    about = "Lemma vault client. Share accounting is proved in Lean 4.",
    after_help = "Examples:\n  lemma init --cluster devnet --keypair ~/.config/solana/id.json\n  lemma initialize-vault\n  lemma faucet\n  lemma deposit 100\n  lemma status\n  lemma harvest 10\n  lemma withdraw 25\n  lemma redeem 10\n  lemma proofs\n  lemma --json status",
    disable_help_subcommand = true
)]
struct Args {
    /// Print machine-readable JSON.
    #[arg(long, global = true)]
    json: bool,
    /// Config file. Defaults to ~/.config/lemma/config.toml.
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write cluster, RPC URL, keypair path, and program id.
    Init {
        /// Cluster name: devnet, testnet, localhost, or a custom RPC URL label.
        #[arg(long, default_value = "devnet")]
        cluster: String,
        /// RPC URL. Defaults from the cluster name.
        #[arg(long)]
        url: Option<String>,
        /// Fee payer keypair JSON.
        #[arg(long)]
        keypair: Option<PathBuf>,
        /// Vault program id.
        #[arg(long)]
        program_id: Option<String>,
    },
    /// Show the loaded config.
    Config,
    /// Create the vault, mints, and vault token account. Run once.
    InitializeVault,
    /// Mint 1,000 lUSD to the configured wallet. One claim per hour.
    Faucet,
    /// Deposit lUSD and receive vault shares.
    Deposit {
        /// Amount in lUSD, for example 10 or 10.5.
        amount: String,
    },
    /// Burn shares and receive lUSD. Rounds down.
    Redeem {
        /// Share amount, for example 10 or 10.5.
        shares: String,
    },
    /// Withdraw an exact lUSD amount. Burns enough shares, rounded up.
    Withdraw {
        /// Amount in lUSD, for example 10 or 10.5.
        amount: String,
    },
    /// Accrue simulated yield. Harvest authority only. Devnet stand-in, not a strategy.
    #[command(alias = "accrue")]
    Harvest {
        /// Amount in lUSD to move from the authority into the vault.
        amount: String,
    },
    /// Show vault TVL, share price, and the configured wallet position.
    #[command(alias = "stats")]
    Status,
    /// List Lean theorems and whether the local proof build succeeded.
    Proofs,
}

fn main() {
    let args = Args::parse();
    if let Err(err) = run(&args) {
        if args.json {
            println!("{}", json!({ "error": format!("{err:#}") }));
        } else {
            eprintln!("error: {err:#}");
        }
        std::process::exit(1);
    }
}

fn run(args: &Args) -> Result<()> {
    let path = args.config.clone().unwrap_or_else(config_path);
    match &args.command {
        Command::Init {
            cluster,
            url,
            keypair,
            program_id,
        } => {
            let cfg = Config::init(&path, cluster, url.clone(), keypair.clone(), program_id.clone())?;
            emit(args.json, json!(cfg), || {
                println!("wrote {}", path.display());
                print_config(&cfg);
            });
        }
        Command::Config => {
            let cfg = Config::load(&path)?;
            emit(args.json, json!(cfg), || print_config(&cfg));
        }
        Command::InitializeVault => {
            let client = Client::connect(&path)?;
            let tx = client.initialize_vault()?;
            emit_tx(args.json, &tx, "initialized vault");
        }
        Command::Faucet => {
            let client = Client::connect(&path)?;
            let tx = client.faucet()?;
            emit(
                args.json,
                json!({
                    "signature": tx.signature,
                    "slot": tx.slot,
                    "confirmation": tx.confirmation,
                    "amount": lemma_interface::FAUCET_AMOUNT,
                    "amount_display": format_amount(lemma_interface::FAUCET_AMOUNT),
                    "symbol": lemma_interface::ASSET_SYMBOL,
                    "explorer": tx.explorer
                }),
                || {
                    println!(
                        "minted {} {}",
                        format_amount(lemma_interface::FAUCET_AMOUNT),
                        lemma_interface::ASSET_SYMBOL
                    );
                    print_tx(&tx);
                },
            );
        }
        Command::Deposit { amount } => {
            let raw = parse_amount(amount)?;
            let client = Client::connect(&path)?;
            let (tx, minted) = client.deposit(raw)?;
            emit(
                args.json,
                json!({
                    "signature": tx.signature,
                    "slot": tx.slot,
                    "confirmation": tx.confirmation,
                    "deposited": raw,
                    "deposited_display": format_amount(raw),
                    "shares_minted": minted,
                    "shares_minted_display": format_amount(minted),
                    "explorer": tx.explorer
                }),
                || {
                    println!(
                        "deposited {} {}",
                        format_amount(raw),
                        lemma_interface::ASSET_SYMBOL
                    );
                    println!(
                        "minted    {} {}",
                        format_amount(minted),
                        lemma_interface::SHARE_SYMBOL
                    );
                    print_tx(&tx);
                },
            );
        }
        Command::Redeem { shares } => {
            let raw = parse_amount(shares)?;
            let client = Client::connect(&path)?;
            let (tx, assets) = client.redeem(raw)?;
            emit(
                args.json,
                json!({
                    "signature": tx.signature,
                    "slot": tx.slot,
                    "confirmation": tx.confirmation,
                    "shares_burned": raw,
                    "shares_burned_display": format_amount(raw),
                    "assets_out": assets,
                    "assets_out_display": format_amount(assets),
                    "explorer": tx.explorer
                }),
                || {
                    println!(
                        "redeemed {} {}",
                        format_amount(raw),
                        lemma_interface::SHARE_SYMBOL
                    );
                    println!(
                        "received {} {}",
                        format_amount(assets),
                        lemma_interface::ASSET_SYMBOL
                    );
                    print_tx(&tx);
                },
            );
        }
        Command::Withdraw { amount } => {
            let raw = parse_amount(amount)?;
            let client = Client::connect(&path)?;
            let (tx, burned) = client.withdraw(raw)?;
            emit(
                args.json,
                json!({
                    "signature": tx.signature,
                    "slot": tx.slot,
                    "confirmation": tx.confirmation,
                    "assets_out": raw,
                    "assets_out_display": format_amount(raw),
                    "shares_burned": burned,
                    "shares_burned_display": format_amount(burned),
                    "explorer": tx.explorer
                }),
                || {
                    println!(
                        "withdrew {} {}",
                        format_amount(raw),
                        lemma_interface::ASSET_SYMBOL
                    );
                    println!(
                        "burned   {} {}",
                        format_amount(burned),
                        lemma_interface::SHARE_SYMBOL
                    );
                    print_tx(&tx);
                },
            );
        }
        Command::Harvest { amount } => {
            let raw = parse_amount(amount)?;
            let client = Client::connect(&path)?;
            let tx = client.harvest(raw)?;
            emit(
                args.json,
                json!({
                    "signature": tx.signature,
                    "slot": tx.slot,
                    "confirmation": tx.confirmation,
                    "yield_assets": raw,
                    "yield_assets_display": format_amount(raw),
                    "note": "simulated yield on this cluster",
                    "explorer": tx.explorer
                }),
                || {
                    println!(
                        "accrued {} {} as simulated yield",
                        format_amount(raw),
                        lemma_interface::ASSET_SYMBOL
                    );
                    print_tx(&tx);
                },
            );
        }
        Command::Status => {
            let client = Client::connect(&path)?;
            let status = client.status()?;
            emit(args.json, json!(status), || {
                println!("cluster            {}", status.cluster);
                println!("program            {}", status.program_id);
                println!("vault              {}", status.vault);
                println!("asset mint         {}", status.asset_mint);
                println!("share mint         {}", status.share_mint);
                println!("harvest authority  {}", status.harvest_authority);
                println!(
                    "tvl                {} {}",
                    status.tvl_display,
                    lemma_interface::ASSET_SYMBOL
                );
                println!(
                    "share supply       {} {}",
                    status.share_supply_display,
                    lemma_interface::SHARE_SYMBOL
                );
                println!(
                    "share price        {} {} per {}",
                    status.share_price,
                    lemma_interface::ASSET_SYMBOL,
                    lemma_interface::SHARE_SYMBOL
                );
                println!("wallet             {}", status.wallet);
                println!(
                    "wallet SOL         {:.9}",
                    status.wallet_sol_lamports as f64 / 1_000_000_000.0
                );
                println!(
                    "wallet lUSD        {}",
                    status.wallet_assets_display
                );
                println!(
                    "wallet shares      {}",
                    status.wallet_shares_display
                );
                println!(
                    "position           {} {}",
                    status.position_display,
                    lemma_interface::ASSET_SYMBOL
                );
            });
        }
        Command::Proofs => {
            let report = proofs::report()?;
            emit(args.json, json!(report), || {
                println!("lean     {}", report.lean);
                println!("build    {}", report.build);
                println!("sorry    {}", report.sorry);
                println!();
                for theorem in &report.theorems {
                    println!("{:<40} {}", theorem.name, theorem.status);
                    println!("  {}", theorem.statement);
                }
            });
        }
    }
    Ok(())
}

fn print_config(cfg: &Config) {
    println!("cluster     {}", cfg.cluster);
    println!("rpc         {}", cfg.rpc_url);
    println!("keypair     {}", cfg.keypair);
    println!("program id  {}", cfg.program_id);
}

fn emit_tx(json_mode: bool, tx: &TxResult, headline: &str) {
    emit(
        json_mode,
        json!({
            "signature": tx.signature,
            "slot": tx.slot,
            "confirmation": tx.confirmation,
            "explorer": tx.explorer
        }),
        || {
            println!("{headline}");
            print_tx(tx);
        },
    );
}

fn print_tx(tx: &TxResult) {
    println!("signature     {}", tx.signature);
    println!("slot          {}", tx.slot);
    println!("confirmation  {}", tx.confirmation);
    println!("explorer      {}", tx.explorer);
}

fn emit(json_mode: bool, value: serde_json::Value, text: impl FnOnce()) {
    if json_mode {
        println!("{}", serde_json::to_string_pretty(&value).unwrap());
    } else {
        text();
    }
}
