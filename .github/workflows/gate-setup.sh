#!/usr/bin/env bash
# Networked provisioning stays separate from the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Use one archive snapshot for fixed Ubuntu package revisions.
sudo apt-get --snapshot 20261213T000000Z update
sudo apt-get --snapshot 20261213T000000Z install -y build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu \
  gcc-mingw-w64-x86-64 libc6-dev-arm64-cross libffi-platypus-perl octave-dev \
  libperl-critic-perl libtest2-suite-perl octave perltidy python3-dev python3-pip python3-venv qemu-user wine wine64
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf \
  wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 maturin==1.16.0 pytest==9.2.0 miss_hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  @types/node@22.19.1 eslint@9.39.1 prettier@3.10.1 \
  typescript-eslint@8.48.0 typescript@5.9.3
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
