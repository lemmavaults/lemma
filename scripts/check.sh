#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "== lemma-math, lemma-cli, lemma-tests =="
cargo test --workspace

echo "== build vault program =="
if command -v cargo-build-sbf >/dev/null 2>&1; then
  cargo-build-sbf --manifest-path programs/lemma-vault/Cargo.toml
else
  echo "cargo-build-sbf not found" >&2
  exit 1
fi

echo "== Lean proofs =="
(
  cd proofs
  lake build
)

echo "== sorry and axiom scan =="
if grep -RInE '(^|[^A-Za-z])sorry([^A-Za-z]|$)|^axiom ' proofs --include='*.lean'; then
  echo "found sorry or axiom" >&2
  exit 1
fi

echo "check passed"
