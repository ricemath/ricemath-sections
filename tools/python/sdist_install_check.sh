#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package in a new virtual environment with no built C library,
# checks that the ctypes layer loads the module file, then runs the replay test.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
set -- "$sdist_dir"/*.tar.gz
[ "$#" -eq 1 ] && [ -f "$1" ] || { echo "expected one .tar.gz in $sdist_dir" >&2; exit 1; }
archive="$1"
unset RICEMATH_SECTIONS_LIB PYTHONPATH
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program here: unpack, build the wheel and install it.
  mkdir "$work/unpack" "$work/wheel"
  tar -xzf "$archive" -C "$work/unpack"
  (cd "$work/unpack"/*/ && maturin build --release --offline -i "$py" --out "$work/wheel")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheel/*.whl
fi
cd "$work"
"$py" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathsections")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"{package / '_lib'} exists in the install")
import pyrmathsections._native as native

module_file = pathlib.Path(importlib.util.find_spec("pyrmathsections._native_pyo3").origin).resolve()
loaded = pathlib.Path(native.LIB._name).resolve()
if loaded != module_file:
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file {module_file}")
PY
PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
