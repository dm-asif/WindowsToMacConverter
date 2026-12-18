#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../rust"
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked -p cli
cd ..
python3 tests/integration/cli.py "${CARGO_TARGET_DIR:-$PWD/rust/target}/debug/converter-dev"
for script in scripts/*/*.sh; do bash -n "$script"; done
if [[ "$(uname -s)" == Linux ]]; then
  cargo build --manifest-path rust/Cargo.toml --locked -p bridge
  target="${CARGO_TARGET_DIR:-$PWD/rust/target}/debug"
  cc -std=c11 -Wall -Wextra -Werror -ImacOS tests/integration/bridge.c "$target/libbridge.a" -ldl -lpthread -lm -o "$target/bridge-check"
  "$target/bridge-check"
  echo 'C bridge analysis, progress, cancellation and string release passed'
fi
