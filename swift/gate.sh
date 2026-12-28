#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."

fail() { echo "Swift gate: ERROR: $*" >&2; exit 1; }

echo "Swift: the generated files are current"
python3 -I tools/gen_swift.py --check

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-sections-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_sections_capi.so" ] || fail "libricemath_sections_capi.so was not made"

OUT="$PWD/target/swift"
DATA="$OUT/data"
mkdir -p "$DATA" "$OUT/example"

echo "Swift: replay data (the same commands as the Java step)"
cargo run --offline --locked --release --quiet -p ricemath-sections-wasm --example fixture_results > "$DATA/fixture-results.tsv"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o "$DATA/reference"
"$DATA/reference" > "$DATA/extra-results.txt"

SWIFT_ARGS=(--package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")

echo "Swift: build"
swift build "${SWIFT_ARGS[@]}"

echo "Swift: tests"
swift test "${SWIFT_ARGS[@]}" 2>&1 | tee "$OUT/test-output.txt"
grep -Eq "Executed [1-9][0-9]* tests?, with 0 failures" "$OUT/test-output.txt" \
  || fail "no executed test, or a test failed"
if grep -Eiq "skipped|with [1-9][0-9]* failures" "$OUT/test-output.txt"; then
  fail "a test was skipped or failed"
fi

echo "Swift: the example of the page"
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("swift/README.md").read_text(encoding="utf-8")
found = re.search(r"## Example\n\n```swift\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", text, re.S)
if found is None:
    sys.exit("Swift gate: the page has no example with its output")
source = Path("swift/Sources/RiceMathSectionsExample/main.swift").read_text(encoding="utf-8")
if source != found.group(1):
    sys.exit("Swift gate: the example program is not the example of the page")
Path(sys.argv[1], "expected.txt").write_text(found.group(2), encoding="utf-8")
PY
BIN="$(swift build "${SWIFT_ARGS[@]}" --show-bin-path)"
"$BIN/RiceMathSectionsExample" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" \
  || fail "the example of the page prints a different output"
echo "Swift: ok"
