#!/usr/bin/env bash
# Gate of the Kotlin package: wrapper check, compile, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: ERROR: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
STDLIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in the lib folder beside kotlinc: $STDLIB"

echo "Kotlin: the generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-sections-capi
LIB="$PWD/target/release/libricemath_sections_capi.so"
[ -f "$LIB" ] || fail "$LIB was not made"

OUT=target/kotlin
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"

echo "Kotlin: replay data (the same commands as the Java step)"
cargo run --offline --locked --release --quiet -p ricemath-sections-wasm --example fixture_results > "$OUT/fixture-results.tsv"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o "$OUT/reference"
"$OUT/reference" > "$OUT/extra-results.txt"

echo "Kotlin: compile"
javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/sections/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/main" kotlin/src/main/kotlin/com/ricemath/sections/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/test" kotlin/src/test/kotlin/TestMain.kt

CP="$OUT/java:$OUT/main:$OUT/test:$STDLIB"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.sections.lib="$LIB" -cp "$CP" "$@"
}
run TestMainKt coverage
run TestMainKt replay "$OUT/fixture-results.tsv" "$OUT/extra-results.txt" tests/data/uncertain_reference.tsv
run TestMainKt errors
run TestMainKt page

echo "Kotlin: the example of the page"
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text(encoding="utf-8")
found = re.search(r"## Example\n\n```kotlin\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", text, re.S)
if found is None:
    sys.exit("Kotlin gate: the page has no example with its output")
Path(sys.argv[1], "Example.kt").write_text(found.group(1), encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(found.group(2), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/example" "$OUT/example/Example.kt"
CP="$CP:$OUT/example" run ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example of the page prints a different output"
echo "Kotlin: ok"
