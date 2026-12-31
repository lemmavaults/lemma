use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use serde_json::{json, Value};

pub struct Rpc {
    url: String,
    client: reqwest::blocking::Client,
}

pub struct Confirmation {
    pub slot: u64,
    pub status: String,
}

impl Rpc {
    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            client: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(45))
                .build()
                .expect("http client"),
        }
    }

    fn call(&self, method: &str, params: Value) -> Result<Value> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        });
        let response = self
            .client
            .post(&self.url)
            .json(&body)
            .send()
            .with_context(|| format!("rpc {method} to {}", self.url))?;
        let status = response.status();
        let value: Value = response.json().context("rpc json")?;
        if !status.is_success() {
            bail!("rpc {method} http {status}: {value}");
        }
        if let Some(err) = value.get("error") {
            bail!("{}", format_rpc_error(method, err));
        }
        value
            .get("result")
            .cloned()
            .ok_or_else(|| anyhow!("rpc {method} returned no result"))
    }

    pub fn latest_blockhash(&self) -> Result<String> {
        let result = self.call(
            "getLatestBlockhash",
            json!([{"commitment": "confirmed"}]),
        )?;
        result["value"]["blockhash"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow!("missing blockhash"))
    }

    pub fn send_transaction(&self, tx: &[u8]) -> Result<String> {
        let encoded = base64::engine::general_purpose::STANDARD.encode(tx);
        let result = self.call(
            "sendTransaction",
            json!([
                encoded,
                {
                    "encoding": "base64",
                    "preflightCommitment": "confirmed",
                    "skipPreflight": false
                }
            ]),
        )?;
        result
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow!("sendTransaction did not return a signature"))
    }

    pub fn confirm(&self, signature: &str) -> Result<Confirmation> {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let result = self.call(
                "getSignatureStatuses",
                json!([[signature], {"searchTransactionHistory": true}]),
            )?;
            let status = &result["value"][0];
            if !status.is_null() {
                if let Some(err) = status.get("err").filter(|v| !v.is_null()) {
                    bail!("transaction {signature} failed: {err}");
                }
                let confirmation = status["confirmationStatus"].as_str().unwrap_or("");
                if confirmation == "confirmed" || confirmation == "finalized" {
                    return Ok(Confirmation {
                        slot: status["slot"].as_u64().unwrap_or(0),
                        status: confirmation.to_string(),
                    });
                }
            }
            if Instant::now() > deadline {
                bail!("timed out waiting for {signature}");
            }
            std::thread::sleep(Duration::from_millis(800));
        }
    }

    pub fn account_data(&self, address: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.account(address)?.map(|a| a.data))
    }

    pub fn account(&self, address: &str) -> Result<Option<Account>> {
        let result = self.call(
            "getAccountInfo",
            json!([address, {"encoding": "base64", "commitment": "confirmed"}]),
        )?;
        if result["value"].is_null() {
            return Ok(None);
        }
        let encoded = result["value"]["data"][0]
            .as_str()
            .ok_or_else(|| anyhow!("account data missing"))?;
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded)?;
        let owner = result["value"]["owner"]
            .as_str()
            .unwrap_or("")
            .to_string();
        Ok(Some(Account { owner, data: bytes }))
    }

    pub fn balance(&self, address: &str) -> Result<u64> {
        let result = self.call("getBalance", json!([address, {"commitment": "confirmed"}]))?;
        result["value"]
            .as_u64()
            .ok_or_else(|| anyhow!("missing balance"))
    }
}

pub struct Account {
    pub owner: String,
    pub data: Vec<u8>,
}

fn format_rpc_error(method: &str, err: &Value) -> String {
    let message = err["message"].as_str().unwrap_or("rpc error");
    let logs = err["data"]["logs"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let mapped = map_program_error(message, &logs);
    if logs.is_empty() {
        format!("rpc {method}: {mapped}")
    } else {
        format!("rpc {method}: {mapped}\n{logs}")
    }
}

fn map_program_error(message: &str, logs: &str) -> String {
    let haystack = format!("{message}\n{logs}");
    if let Some(code) = custom_error_code(&haystack) {
        if let Some(name) = vault_error_name(code) {
            return format!("{name} (custom program error {code})");
        }
    }
    message.to_string()
}

fn custom_error_code(text: &str) -> Option<u32> {
    let marker = "custom program error: ";
    let idx = text.find(marker)?;
    let rest = text[idx + marker.len()..].trim();
    let token = rest.split_whitespace().next()?;
    if let Some(hex) = token.strip_prefix("0x") {
        u32::from_str_radix(hex, 16).ok()
    } else {
        token.parse().ok()
    }
}

fn vault_error_name(code: u32) -> Option<&'static str> {
    Some(match code {
        0 => "invalid instruction",
        1 => "vault already initialized",
        2 => "vault is not initialized",
        3 => "invalid program address",
        4 => "invalid account owner",
        5 => "invalid mint",
        6 => "invalid token account",
        7 => "amount must be greater than zero",
        8 => "share amount must be greater than zero",
        9 => "insufficient shares",
        10 => "insufficient vault assets",
        11 => "share math overflow",
        12 => "signer is not the harvest authority",
        13 => "faucet cooldown is still active",
        14 => "invalid program account",
        15 => "required account did not sign",
        16 => "required account is not writable",
        _ => return None,
    })
}
