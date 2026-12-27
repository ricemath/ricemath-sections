#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: build_sdist.sh OUT_FOLDER
# Builds the Python source package in python/. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE
# from the root crate, and stops when python/ has copies of them ("was already added"). So the copies
# in python/ are moved out for the build and put back at EXIT, also after a failure.
# MATURIN overrides the maturin command (default: maturin).
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
stash="$(mktemp -d)"
moved=()
restore() {
  for name in "${moved[@]+"${moved[@]}"}"; do
    mv -f "$stash/$name" "$root/python/$name"
  done
  rm -rf "$stash"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$root/python/$name" ]; then
    mv "$root/python/$name" "$stash/$name"
    moved+=("$name")
  fi
done
(cd "$root/python" && "${MATURIN:-maturin}" sdist --out "$out")
