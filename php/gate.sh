#!/usr/bin/env bash
# PHP package gate: generated files, build, lint, tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is required" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the ffi extension is not loaded" >&2; exit 1; }

echo "PHP: generated files are current"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
cargo build --release --offline --locked -p ricemath-sections-capi
LIB="$PWD/target/release/libricemath_sections_capi.so"
test -f "$LIB"

mkdir -p target/php
echo "PHP: replay data"
cargo run --offline --locked --release --quiet -p ricemath-sections-wasm --example fixture_results > target/php/fixture_results.tsv

echo "PHP: syntax"
while IFS= read -r f; do php -l "$f" >/dev/null; done < <(find php -name '*.php' | sort)

export RICEMATH_SECTIONS_LIB="$LIB"
RUN=(php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1)
echo "PHP: tests"
"${RUN[@]}" php/tests/coverage.php
"${RUN[@]}" php/tests/replay.php target/php/fixture_results.tsv
"${RUN[@]}" php/tests/errors.php
"${RUN[@]}" php/tests/loader.php
"${RUN[@]}" php/tests/page.php
echo "PHP: ok"
