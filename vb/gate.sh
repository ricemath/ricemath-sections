#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "Visual Basic gate: ERROR: $*" >&2; exit 1; }

OUT=target/vb
mkdir -p "$OUT/nosrc" "$OUT/page"

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-sections-capi
LIB="$PWD/target/release/libricemath_sections_capi.so"
[ -f "$LIB" ] || fail "$LIB was not made"

echo "Visual Basic: replay data (the same command as the C# step)"
cargo run --offline --locked --release --quiet -p ricemath-sections-wasm --example fixture_results > "$OUT/fixture-results.tsv"

echo "Visual Basic: the example of the page"
python3 -I - "$OUT/page" <<'PY'
import re
import sys
from pathlib import Path

text = Path("vb/README.md").read_text(encoding="utf-8")
found = re.search(r"## Example\n\n```vb\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", text, re.S)
if found is None:
    sys.exit("Visual Basic gate: the page has no example with its output")
Path(sys.argv[1], "Example.vb").write_text(found.group(1), encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(found.group(2), encoding="utf-8")
PY
diff -u "$OUT/page/Example.vb" vb/example/Program.vb || fail "vb/example/Program.vb is not the example of the page"

RESTORE=(-p:RestoreSources="$PWD/$OUT/nosrc")
for project in vb/example/Example.vbproj vb/tests/RiceMath.Sections.Vb.Tests.vbproj; do
  dotnet restore "$project" "${RESTORE[@]}" --nologo -v q
done
dotnet build vb/example/Example.vbproj -c Release --no-restore -warnaserror --nologo -v q -p:ExampleSource="$PWD/$OUT/page/Example.vb"
dotnet build vb/tests/RiceMath.Sections.Vb.Tests.vbproj -c Release --no-restore -warnaserror --nologo -v q

export RICEMATH_SECTIONS_LIB="$LIB"
echo "Visual Basic: tests"
dotnet "$OUT/bin/RiceMath.Sections.Vb.Tests/Release/net10.0/RiceMath.Sections.Vb.Tests.dll" \
  "$OUT/fixture-results.tsv" tests/data/uncertain_reference.tsv vb/README.md capi/include/ricemath_sections.h
echo "Visual Basic: run the example"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/page/actual.txt"
diff -u "$OUT/page/expected.txt" "$OUT/page/actual.txt" || fail "the example of the page prints a different output"
echo "Visual Basic: ok"
