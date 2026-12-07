#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/ for npm pack.
# The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm wasm/js/verify.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wasm/js/verify.wasm and the licence files are ready"
