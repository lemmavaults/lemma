//! Share conversion for the Lemma vault.
//!
//! Virtual assets and virtual shares follow the ERC-4626 offset pattern.
//! Deposit and redeem round down. Withdraw rounds the share burn up.
//! Every remainder stays in the vault.

#![cfg_attr(not(test), no_std)]

/// One virtual asset unit. Paired with [`VIRTUAL_SHARES`].
pub const VIRTUAL_ASSETS: u128 = 1;

/// Virtual shares locked in the conversion. Equal to `10^DECIMALS`.
pub const VIRTUAL_SHARES: u128 = 1_000_000;

/// Decimals of the asset mint and the share mint.
pub const DECIMALS: u8 = 6;

/// Floor of `a * b / d`. Returns `None` on overflow or division by zero.
pub fn mul_div_floor(a: u128, b: u128, d: u128) -> Option<u128> {
    if d == 0 {
        return None;
    }
    a.checked_mul(b)?.checked_div(d)
}

/// Ceiling of `a * b / d`. Returns `None` on overflow or division by zero.
pub fn mul_div_ceil(a: u128, b: u128, d: u128) -> Option<u128> {
    if d == 0 {
        return None;
    }
    let prod = a.checked_mul(b)?;
    let q = prod / d;
    if prod % d == 0 {
        Some(q)
    } else {
        q.checked_add(1)
    }
}

fn wide(x: u64) -> u128 {
    x as u128
}

/// Shares minted for a deposit. Rounds down.
pub fn convert_to_shares(assets: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    let num_shares = wide(total_shares).checked_add(VIRTUAL_SHARES)?;
    let den_assets = wide(total_assets).checked_add(VIRTUAL_ASSETS)?;
    let shares = mul_div_floor(wide(assets), num_shares, den_assets)?;
    u64::try_from(shares).ok()
}

/// Assets returned for a share burn. Rounds down.
pub fn convert_to_assets(shares: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    let num_assets = wide(total_assets).checked_add(VIRTUAL_ASSETS)?;
    let den_shares = wide(total_shares).checked_add(VIRTUAL_SHARES)?;
    let assets = mul_div_floor(wide(shares), num_assets, den_shares)?;
    u64::try_from(assets).ok()
}

/// Shares that must be burned to withdraw `assets`. Rounds up.
pub fn shares_for_assets(assets: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    let num_shares = wide(total_shares).checked_add(VIRTUAL_SHARES)?;
    let den_assets = wide(total_assets).checked_add(VIRTUAL_ASSETS)?;
    let shares = mul_div_ceil(wide(assets), num_shares, den_assets)?;
    u64::try_from(shares).ok()
}

/// `true` when `total_shares <= total_assets * VIRTUAL_SHARES`.
///
/// With `VIRTUAL_ASSETS = 1`, this is the solvency precondition used by the
/// Lean model: redeeming every share cannot exceed vault assets.
pub fn share_bound_holds(total_assets: u64, total_shares: u64) -> bool {
    wide(total_shares) <= wide(total_assets).saturating_mul(VIRTUAL_SHARES)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn first_deposit_mints_decimal_shares() {
        let shares = convert_to_shares(1_000_000, 0, 0).unwrap();
        assert_eq!(shares, 1_000_000_000_000);
        let back = convert_to_assets(shares, 1_000_000, shares).unwrap();
        assert_eq!(back, 1_000_000);
    }

    #[test]
    fn deposit_then_redeem_cannot_profit() {
        let deposit = 5_000_000u64;
        let shares = convert_to_shares(deposit, 0, 0).unwrap();
        let back = convert_to_assets(shares, deposit, shares).unwrap();
        assert!(back <= deposit);
    }

    #[test]
    fn inflation_donation_does_not_zero_the_victim() {
        let attacker_deposit = 1u64;
        let attacker_shares = convert_to_shares(attacker_deposit, 0, 0).unwrap();
        let donation = 1_000_000_000_000u64;
        let assets = attacker_deposit + donation;
        let victim = 1_000_000_000_000u64;
        let victim_shares = convert_to_shares(victim, assets, attacker_shares).unwrap();
        assert!(victim_shares > 0);
        let assets_after = assets + victim;
        let shares_after = attacker_shares + victim_shares;
        let victim_out = convert_to_assets(victim_shares, assets_after, shares_after).unwrap();
        assert!(victim_out > victim / 2);
    }

    #[test]
    fn harvest_raises_assets_per_share() {
        let shares = convert_to_shares(10_000_000, 0, 0).unwrap();
        let before = convert_to_assets(shares, 10_000_000, shares).unwrap();
        let after = convert_to_assets(shares, 11_000_000, shares).unwrap();
        assert!(after > before);
    }

    #[test]
    fn withdraw_rounds_shares_up() {
        let shares = convert_to_shares(1_000_000, 0, 0).unwrap();
        let need = shares_for_assets(1, 1_000_000, shares).unwrap();
        let got = convert_to_assets(need, 1_000_000, shares).unwrap();
        assert!(got >= 1);
        if need > 0 {
            let less = convert_to_assets(need - 1, 1_000_000, shares).unwrap();
            assert!(less < 1 || need == 0);
        }
    }

    proptest! {
        #[test]
        fn round_trip_never_pays_more_than_deposit(
            deposit in 1u64..1_000_000_000,
            assets in 0u64..1_000_000_000,
            shares in 0u64..1_000_000_000_000,
        ) {
            prop_assume!(share_bound_holds(assets, shares));
            let minted = convert_to_shares(deposit, assets, shares).unwrap();
            prop_assume!(minted > 0);
            let new_assets = assets + deposit;
            let new_shares = shares + minted;
            let back = convert_to_assets(minted, new_assets, new_shares).unwrap();
            prop_assert!(back <= deposit);
        }

        #[test]
        fn redeem_never_exceeds_vault(
            shares_in in 1u64..1_000_000_000,
            assets in 1u64..1_000_000_000,
            total_shares in 1u64..1_000_000_000_000,
        ) {
            prop_assume!(share_bound_holds(assets, total_shares));
            prop_assume!(shares_in <= total_shares);
            let out = convert_to_assets(shares_in, assets, total_shares).unwrap();
            prop_assert!(out <= assets);
        }

        #[test]
        fn harvest_is_monotone(
            user_shares in 1u64..1_000_000_000,
            assets in 1u64..1_000_000_000,
            total_shares in 1u64..1_000_000_000_000,
            yield_amt in 1u64..1_000_000,
        ) {
            prop_assume!(share_bound_holds(assets, total_shares));
            prop_assume!(user_shares <= total_shares);
            let before = convert_to_assets(user_shares, assets, total_shares).unwrap();
            let after = convert_to_assets(user_shares, assets + yield_amt, total_shares).unwrap();
            prop_assert!(after >= before);
        }

        #[test]
        fn deposit_preserves_share_bound(
            deposit in 1u64..1_000_000,
            assets in 0u64..1_000_000_000,
            shares in 0u64..1_000_000_000_000,
        ) {
            prop_assume!(share_bound_holds(assets, shares));
            let minted = convert_to_shares(deposit, assets, shares).unwrap();
            prop_assert!(share_bound_holds(assets + deposit, shares + minted));
        }
    }
}
