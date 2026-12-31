<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/lockup-dark.png">
    <img src="brand/lockup-paper.png" alt="lemma.vault" width="240">
  </picture>
</p>

# Lemma

Lemma is a Solana share vault. You deposit a test asset, receive vault shares, and redeem those shares later. Share conversion is implemented in `crates/lemma-math` and proved in Lean 4.

The live interface is the `lemma` CLI. There is no web app in this repository.

Repository: [https://github.com/lemmavaults/lemma](https://github.com/lemmavaults/lemma)

## Devnet

| Item | Value |
| --- | --- |
| Program id | `HnR8tE1mxiUjyJNirDmEFDvMrwCfacx46kxLDZYhajHe` |
| Vault | `BdDUndFYrHvVobNBds3o7BnywbRSrdYr9RRy7mFuGeK9` |
| Asset mint | `7wiZzzXZe8yUNyvy4NS4xM3zVyMJnLSnKsPJet5XxNZL` (`lUSD`, 6 decimals) |
| Share mint | `F5jaBn7o5C4533Ldc4tBLttN62euAC8mmi27LgHxzUqM` (`lmaUSD`, 6 decimals) |
| Deploy signature | `5UtS6iXjGAZvwyg4tqZTB63bR3N219YxeJD4iisPV8eDj34cyog1W8HTefKiMGDpmfJ84UZ1z5KDavdUG8xev7z9` |

The machine-readable copy is `deployments/devnet.json`. Harvest on this deployment moves `lUSD` from the harvest authority into the vault. It is a simulated yield transfer.

A first deposit of `1.000000` `lUSD` mints `1000000.000000` `lmaUSD`. The share price is therefore near `0.000001` `lUSD` per `lmaUSD`. After harvest, `lemma status` shows the higher price and the higher position.

## Build

You need Rust, the Solana SBF toolchain, and Lean 4.37.1.

```
cargo build -p lemma-cli
cargo-build-sbf --manifest-path programs/lemma-vault/Cargo.toml
cd proofs && lake build
```

Run the local checks with `./scripts/check.sh`.

## CLI

```
cargo build -p lemma-cli
./target/debug/lemma init --cluster devnet --keypair ~/.config/solana/id.json
./target/debug/lemma initialize-vault
./target/debug/lemma faucet
./target/debug/lemma deposit 100
./target/debug/lemma status
./target/debug/lemma harvest 10
./target/debug/lemma withdraw 25
./target/debug/lemma redeem 10
./target/debug/lemma proofs
./target/debug/lemma --json status
```

`lemma stats` is an alias for `lemma status`. `lemma accrue` is an alias for `lemma harvest`. Pass `--json` on any command for script output. `lemma --help` lists every command.

The vault on devnet is already initialized. A second `initialize-vault` returns `vault is already initialized`.

### Devnet session

The following output is from a live session against the program id above. The full transcript is `docs/devnet-transcript.txt`.

```
$ lemma faucet
minted 1000.000000 lUSD
signature     4w2RnxQBd6kEG2PmjXLraUm9kSbP2hK6c1PU2PBEWhsxwe8Ua4m6Vdj4BzG9SwtWJ6dxiS334DPqNcn3g2pAbDV1
slot          539112923
confirmation  finalized
explorer      https://explorer.solana.com/tx/4w2RnxQBd6kEG2PmjXLraUm9kSbP2hK6c1PU2PBEWhsxwe8Ua4m6Vdj4BzG9SwtWJ6dxiS334DPqNcn3g2pAbDV1?cluster=devnet
```

```
$ lemma deposit 100
deposited 100.000000 lUSD
minted    100000000.000000 lmaUSD
signature     3Sz9d2zSaw6w4fJXKok6bvo1cwhAMCrs39umU9eFizyw36Q2pPM5zhx6sPan7mKTNs7YZfMRRxY5HDU6nmSLLPxk
slot          539112928
confirmation  finalized
explorer      https://explorer.solana.com/tx/3Sz9d2zSaw6w4fJXKok6bvo1cwhAMCrs39umU9eFizyw36Q2pPM5zhx6sPan7mKTNs7YZfMRRxY5HDU6nmSLLPxk?cluster=devnet
```

```
$ lemma harvest 10
accrued 10.000000 lUSD as simulated yield
signature     zDke2p8KhCJ3FAnmaq4CPuPgMZiXcKcGNTK2hGhcG9Y2CFKi4q6UWqx2CoeJZPynWwrQx8ncnH7pVEvnMDHwRrU
slot          539112934
confirmation  finalized
explorer      https://explorer.solana.com/tx/zDke2p8KhCJ3FAnmaq4CPuPgMZiXcKcGNTK2hGhcG9Y2CFKi4q6UWqx2CoeJZPynWwrQx8ncnH7pVEvnMDHwRrU?cluster=devnet
```

```
$ lemma status
cluster            devnet
program            HnR8tE1mxiUjyJNirDmEFDvMrwCfacx46kxLDZYhajHe
vault              BdDUndFYrHvVobNBds3o7BnywbRSrdYr9RRy7mFuGeK9
asset mint         7wiZzzXZe8yUNyvy4NS4xM3zVyMJnLSnKsPJet5XxNZL
share mint         F5jaBn7o5C4533Ldc4tBLttN62euAC8mmi27LgHxzUqM
harvest authority  5WZ7swGq1aBEKfGpxWQDZcG8aEJkLZKn53wZW91y6Xj1
tvl                110.000000 lUSD
share supply       100000000.000000 lmaUSD
share price        0.000001099999 lUSD per lmaUSD
wallet             5WZ7swGq1aBEKfGpxWQDZcG8aEJkLZKn53wZW91y6Xj1
wallet SOL         0.241456400
wallet lUSD        890.000000
wallet shares      100000000.000000
position           109.999999 lUSD
```

```
$ lemma withdraw 25
withdrew 25.000000 lUSD
burned   22727272.747934 lmaUSD
signature     61fX2ocXVPW4MFBSx3NwvchQesAyiVuTc5a4xZuqk2kw7WX8VoYpyoDCz9ahLs223PXopm438cLJB28Sf6xD9ii
slot          539112941
confirmation  finalized
explorer      https://explorer.solana.com/tx/61fX2ocXVPW4MFBSx3NwvchQesAyiVuTc5a4xZuqk2kw7WX8VoYpyoDCz9ahLs223PXopm438cLJB28Sf6xD9ii?cluster=devnet
```

```
$ lemma redeem 10
redeemed 10.000000 lmaUSD
received 0.000010 lUSD
signature     5fGg6vgaV4uyzLKmzS8Cai6LkDdgMziHBRc6WR4VzJb2NvdFGp16jGZSq92UhswWJk6U5y9jhcQ58FJ5534nu8SB
slot          539112946
confirmation  finalized
explorer      https://explorer.solana.com/tx/5fGg6vgaV4uyzLKmzS8Cai6LkDdgMziHBRc6WR4VzJb2NvdFGp16jGZSq92UhswWJk6U5y9jhcQ58FJ5534nu8SB?cluster=devnet
```

```
$ lemma proofs
lean     4.37.1
build    passed
sorry    none
```

A second faucet claim inside the hour fails:

```
$ lemma faucet
error: rpc sendTransaction: faucet cooldown is still active (custom program error 13)
```

## Layout

| Path | Contents |
| --- | --- |
| `cli/` | `lemma` command line client |
| `programs/lemma-vault/` | Native Solana vault program |
| `crates/lemma-math/` | Share conversion used by the program, the CLI, and the tests |
| `crates/lemma-interface/` | Instruction tags, seeds, and account sizes |
| `proofs/` | Lean 4 model and theorems |
| `tests/` | LiteSVM program tests |
| `brand/` | Mark, lockup, and palette |
| `PROOFS.md` | Theorem list and proof scope |
| `SECURITY.md` | Authorities, rounding, and limits |

## Proofs

```
cd proofs
lake build
```

The Lean build uses no `sorry` and no extra axioms. `PROOFS.md` lists each theorem and what the model does not cover.

## Tests

```
cargo test --workspace
cargo test -p lemma-tests
```

`lemma-tests` loads `programs/lemma-vault/target/deploy/lemma_vault.so`. Build the program before you run those tests.

## License

MIT. See `LICENSE`.

Source: [https://github.com/lemmavaults/lemma](https://github.com/lemmavaults/lemma)
