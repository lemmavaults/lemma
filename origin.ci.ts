import { origin } from "@origin/ci";

origin({
  on: { pull_request: true, push: { branches: ["main"] } },
  jobs: {
    math: {
      timeout: "20m",
      steps: [
        "rustc --version && cargo --version",
        "cargo test -p lemma-math -p lemma-cli --locked",
      ],
    },
    proofs: {
      timeout: "30m",
      steps: [
        "curl https://elan.lean-lang.org/elan-init.sh -sSf | sh -s -- -y --default-toolchain none",
        'echo "$HOME/.elan/bin" >> "$ORIGIN_CI_PATH"',
        "cd proofs && elan toolchain install $(cat lean-toolchain) && lake build",
        "if grep -RInE '(^|[^A-Za-z])sorry([^A-Za-z]|$)|^axiom ' proofs --include='*.lean'; then exit 1; fi",
      ],
    },
    program: {
      timeout: "45m",
      platform: { cpu: 4, memory: "8Gi", disk: "32Gi" },
      steps: [
        "sh -c \"$(curl -sSfL https://release.anza.xyz/stable/install)\"",
        'echo "$HOME/.local/share/solana/install/active_release/bin" >> "$ORIGIN_CI_PATH"',
        "cargo-build-sbf --manifest-path programs/lemma-vault/Cargo.toml",
        "cargo test -p lemma-tests --locked",
      ],
    },
  },
});
