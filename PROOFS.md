# Proofs

The Lean 4 model in `proofs/` proves share accounting for the Lemma vault. The conversion functions match `crates/lemma-math/src/lib.rs`. Amounts in Lean are natural numbers. The on-chain program uses `u64` and rejects overflow.

Build the proofs from the repository root:

```
cd proofs
lake build
```

`lemma proofs` runs the same build and lists each theorem. A theorem is marked `proved` only when `lake build` succeeds and the scan finds no `sorry` and no `axiom`.

## Model

The vault state holds total assets, total share supply, and two holder balances. A well-formed vault satisfies two facts:

- `shares <= assets * VIRTUAL_SHARES`
- `alice + bob = shares`

`VIRTUAL_ASSETS` is 1. `VIRTUAL_SHARES` is 1,000,000.

Deposit rounds minted shares down. Redeem rounds assets out down. Withdraw rounds the share burn up. Harvest adds assets and leaves shares unchanged.

## Theorems

| Theorem | Statement |
| --- | --- |
| `convertToAssets_le_assets` | A redeem of at most the outstanding shares cannot exceed vault assets when the share bound holds. |
| `solvency` | Redeeming every outstanding share cannot exceed vault assets. |
| `deposit_assets` | A successful deposit increases vault assets by the deposited amount. |
| `deposit_shares` | A successful deposit increases share supply by the minted shares. |
| `deposit_mints_positive` | A successful deposit mints a positive share amount. |
| `redeem_conservation` | A successful redeem decreases assets by the payout and shares by the burn. |
| `roundTrip_no_profit` | Depositing, then redeeming the minted shares, returns at most the deposit. |
| `harvest_ok` | A successful harvest increases assets and leaves share balances unchanged. |
| `harvest_monotone_claim` | Increasing vault assets does not reduce a holder claim. |
| `harvest_monotone_price` | A successful harvest does not reduce any holder claim. |
| `deposit_does_not_reduce_other_claim` | A deposit by one holder does not reduce the other holder redeemable assets. |
| `proRata_equal_shares` | Equal share balances redeem equal asset amounts. |
| `sole_holder_claim` | A holder of every share can redeem the vault-wide claim. |
| `deposit_preserves_share_bound` | A successful deposit preserves `shares <= assets * VIRTUAL_SHARES`. |
| `no_extract_beyond_vault` | A redeem cannot pay out more assets than the vault holds. |
| `inflation_zero_share_wipe_rejected` | A deposit that would mint zero shares is rejected. |
| `inflation_numeric_bound` | After a 1-unit first deposit and a 1e12 donation, a 1e12 victim deposit recovers more than half. |

`inflation_numeric_bound` uses `native_decide`. The other theorems use the Lean kernel.

## Scope

The proofs cover the accounting model. They do not extract the Solana program, the SPL Token program, or the CLI. LiteSVM tests check that the program follows the same conversion functions on the cases in `tests/src/harness.rs`.

`proRata_equal_shares` states that equal share amounts redeem equal assets. It does not prove a stronger inequality between unequal holders.

The model assumes two holders. A vault with more holders is outside the current Lean state.
