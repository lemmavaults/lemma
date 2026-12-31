# Security

Lemma is a share vault on Solana. This note records the trust boundaries. It is not an audit.

## Assets and shares

The asset mint and the share mint are program PDAs. The vault PDA is the mint authority for both. Total assets are the vault token account balance. Total shares are the share mint supply.

Deposit, redeem, and withdraw use the conversion functions in `crates/lemma-math`. Deposit and redeem round down. Withdraw rounds the share burn up. Remainders stay in the vault.

A deposit that would mint zero shares is rejected. That check, plus the virtual share offset, is the inflation defense. See `PROOFS.md` and the LiteSVM inflation test.

## Authorities

The upgrade authority can replace the program. On the current devnet deployment that authority is `5WZ7swGq1aBEKfGpxWQDZcG8aEJkLZKn53wZW91y6Xj1`.

The harvest authority can move asset tokens from its own token account into the vault. `initialize-vault` sets that authority to the payer. `SetHarvestAuthority` can change it. Harvest on this deployment is a simulated yield transfer. It is not a trading strategy.

The faucet mints 1,000 lUSD to the caller, once per hour per wallet. Anyone can call it. The minted tokens are a test asset.

## What the program checks

The program checks PDA addresses, owners, signers, and the token program id. Deposit rejects a zero amount and a zero share mint. Redeem and withdraw reject a payout larger than the vault balance.

Rounding favors the vault. A deposit followed by a redeem of the minted shares returns at most the deposit.

## What this repository does not claim

The Lean proofs cover the accounting model. They do not prove the Solana runtime, SPL Token, or the CLI.

No third party has audited this program. Do not treat the devnet deployment as a production vault. The asset is a faucet mint. There is no yield strategy behind harvest.

Keypairs are not stored in this repository. Keep the upgrade authority keypair offline if you deploy your own copy.

## Reporting

Report a suspected vulnerability privately to the repository owner. Include the program id, the instruction, and a reproduction.
