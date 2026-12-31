use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use solana_address::Address;

pub const DEFAULT_PROGRAM_ID: &str = "HnR8tE1mxiUjyJNirDmEFDvMrwCfacx46kxLDZYhajHe";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub cluster: String,
    pub rpc_url: String,
    pub keypair: String,
    pub program_id: String,
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("lemma")
        .join("config.toml")
}

impl Config {
    pub fn init(
        path: &Path,
        cluster: &str,
        url: Option<String>,
        keypair: Option<PathBuf>,
        program_id: Option<String>,
    ) -> Result<Self> {
        let cluster = cluster.trim();
        if cluster.is_empty() {
            return Err(anyhow!("cluster is empty"));
        }
        let rpc_url = url.unwrap_or_else(|| default_rpc(cluster));
        if rpc_url.trim().is_empty() {
            return Err(anyhow!("rpc url is empty"));
        }
        let keypair = keypair.unwrap_or_else(default_keypair);
        if !keypair.exists() {
            return Err(anyhow!(
                "keypair not found at {}. Pass --keypair with a Solana JSON keypair.",
                keypair.display()
            ));
        }
        let program_id = program_id.unwrap_or_else(|| DEFAULT_PROGRAM_ID.to_string());
        program_id
            .parse::<Address>()
            .map_err(|_| anyhow!("invalid program id {program_id}"))?;
        let cfg = Self {
            cluster: cluster.to_string(),
            rpc_url,
            keypair: keypair.display().to_string(),
            program_id,
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, toml::to_string_pretty(&cfg)?)?;
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("missing config at {}. Run lemma init.", path.display()))?;
        let cfg: Self = toml::from_str(&text).context("config file is not valid TOML")?;
        cfg.program_id
            .parse::<Address>()
            .map_err(|_| anyhow!("invalid program id {}", cfg.program_id))?;
        if cfg.rpc_url.trim().is_empty() {
            return Err(anyhow!("rpc url is empty"));
        }
        Ok(cfg)
    }
}

fn default_rpc(cluster: &str) -> String {
    match cluster {
        "devnet" => "https://api.devnet.solana.com".to_string(),
        "testnet" => "https://api.testnet.solana.com".to_string(),
        "localhost" | "localnet" => "http://127.0.0.1:8899".to_string(),
        other => other.to_string(),
    }
}

fn default_keypair() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/solana/id.json")
}
