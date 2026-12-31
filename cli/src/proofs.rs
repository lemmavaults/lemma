use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
pub struct Theorem {
    pub name: &'static str,
    pub status: String,
    pub statement: &'static str,
}

#[derive(Serialize)]
pub struct ProofReport {
    pub lean: String,
    pub build: String,
    pub sorry: String,
    pub theorems: Vec<Theorem>,
}

const THEOREMS: &[(&str, &str)] = &[
    (
        "convertToAssets_le_assets",
        "A redeem of at most the outstanding shares cannot exceed vault assets when the share bound holds.",
    ),
    (
        "solvency",
        "Redeeming every outstanding share cannot exceed vault assets.",
    ),
    (
        "deposit_assets",
        "A successful deposit increases vault assets by the deposited amount.",
    ),
    (
        "deposit_shares",
        "A successful deposit increases share supply by the minted shares.",
    ),
    (
        "deposit_mints_positive",
        "A successful deposit mints a positive share amount.",
    ),
    (
        "redeem_conservation",
        "A successful redeem decreases assets by the payout and shares by the burn.",
    ),
    (
        "roundTrip_no_profit",
        "Depositing, then redeeming the minted shares, returns at most the deposit.",
    ),
    (
        "harvest_ok",
        "A successful harvest increases assets and leaves share balances unchanged.",
    ),
    (
        "harvest_monotone_claim",
        "Increasing vault assets does not reduce a holder claim.",
    ),
    (
        "harvest_monotone_price",
        "A successful harvest does not reduce any holder claim.",
    ),
    (
        "deposit_does_not_reduce_other_claim",
        "A deposit by one holder does not reduce the other holder redeemable assets.",
    ),
    (
        "proRata_equal_shares",
        "Equal share balances redeem equal asset amounts.",
    ),
    (
        "sole_holder_claim",
        "A holder of every share can redeem the vault-wide claim.",
    ),
    (
        "deposit_preserves_share_bound",
        "A successful deposit preserves shares <= assets * VIRTUAL_SHARES.",
    ),
    (
        "no_extract_beyond_vault",
        "A redeem cannot pay out more assets than the vault holds.",
    ),
    (
        "inflation_zero_share_wipe_rejected",
        "A deposit that would mint zero shares is rejected.",
    ),
    (
        "inflation_numeric_bound",
        "After a 1-unit first deposit and a 1e12 donation, a 1e12 victim deposit recovers more than half.",
    ),
];

pub fn report() -> Result<ProofReport> {
    let proofs = find_proofs_dir();
    let (lean, build, sorry, status) = match proofs {
        Some(dir) => inspect(&dir),
        None => (
            "unknown".to_string(),
            "proofs directory not found".to_string(),
            "unknown".to_string(),
            "listed".to_string(),
        ),
    };
    Ok(ProofReport {
        lean,
        build,
        sorry,
        theorems: THEOREMS
            .iter()
            .map(|(name, statement)| Theorem {
                name,
                status: status.clone(),
                statement,
            })
            .collect(),
    })
}

fn inspect(dir: &Path) -> (String, String, String, String) {
    let lean = fs::read_to_string(dir.join("lean-toolchain"))
        .ok()
        .map(|s| {
            s.trim()
                .trim_start_matches("leanprover/lean4:")
                .trim_start_matches('v')
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string());
    let sorry = scan_sorry(dir);
    let output = Command::new("lake").arg("build").current_dir(dir).output();
    match output {
        Ok(out) if out.status.success() && sorry == "none" => {
            (lean, "passed".to_string(), sorry, "proved".to_string())
        }
        Ok(out) if out.status.success() => (
            lean,
            "passed".to_string(),
            sorry,
            "unverified".to_string(),
        ),
        Ok(out) => (
            lean,
            format!("failed: {}", String::from_utf8_lossy(&out.stderr).trim()),
            sorry,
            "unverified".to_string(),
        ),
        Err(_) => (
            "not installed".to_string(),
            "lake not found".to_string(),
            sorry,
            "listed".to_string(),
        ),
    }
}

fn scan_sorry(dir: &Path) -> String {
    let mut hits = Vec::new();
    let roots = [dir.join("Lemma.lean"), dir.join("Lemma")];
    for root in roots {
        collect_sorry(&root, &mut hits);
    }
    if hits.is_empty() {
        "none".to_string()
    } else {
        hits.join(", ")
    }
}

fn collect_sorry(path: &Path, hits: &mut Vec<String>) {
    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                collect_sorry(&entry.path(), hits);
            }
        }
        return;
    }
    if path.extension().and_then(|s| s.to_str()) != Some("lean") {
        return;
    }
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("--") {
            continue;
        }
        if trimmed.contains("sorry") || trimmed.starts_with("axiom ") {
            hits.push(format!("{}:{}", path.display(), i + 1));
        }
    }
}

fn find_proofs_dir() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("LEMMA_PROOFS") {
        let path = PathBuf::from(explicit);
        if path.join("lakefile.toml").exists() {
            return Some(path);
        }
    }
    let mut dir = std::env::current_dir().ok()?;
    for _ in 0..6 {
        let candidate = dir.join("proofs");
        if candidate.join("lakefile.toml").exists() {
            return Some(candidate);
        }
        if !dir.pop() {
            break;
        }
    }
    None
}
