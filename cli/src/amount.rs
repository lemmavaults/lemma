use anyhow::{bail, Result};
use lemma_interface::DECIMALS;

pub fn parse_amount(input: &str) -> Result<u64> {
    let input = input.trim();
    if input.is_empty() {
        bail!("amount is empty");
    }
    let (whole, frac) = match input.split_once('.') {
        Some((w, f)) => (w, f),
        None => (input, ""),
    };
    if whole.is_empty() && frac.is_empty() {
        bail!("amount must be a decimal number");
    }
    if !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        bail!("amount must be a decimal number");
    }
    if frac.len() > DECIMALS as usize {
        bail!("amount has more than {DECIMALS} decimal places");
    }
    let whole: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse()?
    };
    let mut frac_padded = frac.to_string();
    while frac_padded.len() < DECIMALS as usize {
        frac_padded.push('0');
    }
    let frac_val: u64 = if frac_padded.is_empty() {
        0
    } else {
        frac_padded.parse()?
    };
    let scale = 10u64.pow(DECIMALS as u32);
    whole
        .checked_mul(scale)
        .and_then(|v| v.checked_add(frac_val))
        .ok_or_else(|| anyhow::anyhow!("amount overflow"))
}

pub fn format_amount(raw: u64) -> String {
    let scale = 10u64.pow(DECIMALS as u32);
    let whole = raw / scale;
    let frac = raw % scale;
    format!("{whole}.{frac:0width$}", width = DECIMALS as usize)
}

/// lUSD per one lmaUSD, 12 decimal places, rounded down.
pub fn format_price(tvl: u64, shares: u64) -> String {
    let scale = 1_000_000_000_000u128;
    let num = (tvl as u128 + lemma_math::VIRTUAL_ASSETS) * scale;
    let den = shares as u128 + lemma_math::VIRTUAL_SHARES;
    let scaled = num / den;
    let whole = scaled / scale;
    let frac = scaled % scale;
    format!("{whole}.{frac:012}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_whole_and_fraction() {
        assert_eq!(parse_amount("10").unwrap(), 10_000_000);
        assert_eq!(parse_amount("10.5").unwrap(), 10_500_000);
        assert_eq!(parse_amount("0.000001").unwrap(), 1);
        assert_eq!(parse_amount(".5").unwrap(), 500_000);
    }

    #[test]
    fn rejects_too_many_decimals() {
        assert!(parse_amount("1.0000001").is_err());
    }

    #[test]
    fn formats_six_decimals() {
        assert_eq!(format_amount(1_000_000_000), "1000.000000");
        assert_eq!(format_amount(1), "0.000001");
    }

    #[test]
    fn share_price_shows_harvest() {
        let shares = lemma_math::convert_to_shares(100_000_000, 0, 0).unwrap();
        let before = format_price(100_000_000, shares);
        let after = format_price(110_000_000, shares);
        assert_eq!(before, "0.000001000000");
        assert!(after > before);
    }
}
