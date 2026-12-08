#!/usr/bin/env bash
# Build the npm package folder wasm/js/: the WebAssembly module and the licence files.
# Extra arguments go to cargo build (for example --offline). The copied files are git-ignored.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm" wasm/js/sections.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/js: sections.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
