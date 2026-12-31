#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/rlang/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true
# A missing program is an error in the gate: tests that start a program must not skip it.
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
target_listed() {
  [[ $'\n'"$1"$'\n' == *$'\n'"$2"$'\n'* ]]
}
# The active toolchain is the one the host builds use. A required target may be
# installed only on another toolchain (the windows staticlib is built with that one).
require_target() {
  local installed line name
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  if target_listed "$installed" "$1"; then
    return 0
  fi
  while IFS= read -r line; do
    name=${line%% *}
    [ -n "$name" ] || continue
    installed=$(rustup "+$name" target list --installed 2>/dev/null) || continue
    if target_listed "$installed" "$1"; then
      if [ "$1" = x86_64-pc-windows-gnu ]; then
        WINDOWS_TOOLCHAIN=$name
      fi
      return 0
    fi
  done < <(rustup toolchain list 2>/dev/null || true)
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go \
  gofumpt goimports golangci-lint maturin mh_lint mh_metric mh_style mkoctfile \
  node octave perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup \
  staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf \
  wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])')
[ -f "$PY_INC/Python.h" ] || fail "required Python header Python.h is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"
for tool in eslint prettier; do require_tool "$tool"; done
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing"
done
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null || fail "required Rust component clippy is missing"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "third-party notices are current and language copies match"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
for (const file of existsSync(folder) ? readdirSync(folder).filter(f => f.endsWith('.yml')) : []) {
  for (const [i, line] of readFileSync(`${folder}/${file}`, 'utf8').split('\n').entries()) {
    if (/^\s*(?:-\s*)?uses:/.test(line) &&
        !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
      console.error(`gate: ERROR: ${folder}/${file}:${i + 1}: action must use a full commit hash and # TAG`);
      process.exitCode = 1;
    }
  }
}
JS

step "wheels.yml: py-v* trigger, publish job with trusted publishing"
python3 -I <<'PY'
import re
from pathlib import Path

path = Path(".github/workflows/wheels.yml")
text = path.read_text(encoding="utf-8")


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: {path}: {message}")


# Trigger: only py-v* tags (and workflow_dispatch); no v* tag trigger.
require(re.search(r'^\s+tags: \["py-v\*"\]\s*$', text, re.MULTILINE), "tags trigger must be py-v*")
require(not re.search(r'tags: \[?["\']?v\*', text), "a v* tag trigger must not start wheels.yml")
require(re.search(r"^  workflow_dispatch:\s*$", text, re.MULTILINE), "workflow_dispatch trigger is missing")

# Split the jobs by their top-level keys under "jobs:".
jobs_text = text.split("\njobs:\n", 1)[1]
blocks = dict(
    (m.group(1), m.group(2))
    for m in re.finditer(r"^  ([A-Za-z_][\w-]*):\n((?:(?:    .*|)\n)*)", jobs_text, re.MULTILINE)
)
require("publish" in blocks, "job publish is missing")
publish = blocks["publish"]
# A job whose artifacts are all named extra- is not a wheel job: publish takes only wheels-*.
build_jobs = [
    name for name in blocks
    if name != "publish" and not ("name: extra-" in blocks[name] and "name: wheels-" not in blocks[name])
]
require(build_jobs, "the build jobs are missing")
needs = re.search(r"^    needs: (.+)$", publish, re.MULTILINE)
require(needs is not None, "job publish must have needs")
needed = [item.strip() for item in re.sub(r"[\[\]]", "", needs.group(1)).split(",")]
require(set(build_jobs) <= set(needed), "job publish must need the build jobs")
require("startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only for refs/tags/py-v")
require(re.search(r"^      url: https://pypi\.org/p/pyrmathsections$", publish, re.MULTILINE),
        "publish environment url must be https://pypi.org/p/pyrmathsections")
require(re.search(r"^      name: pypi$", publish, re.MULTILINE), "publish environment must be pypi")
require("pypa/gh-action-pypi-publish@" in publish, "publish must use pypa/gh-action-pypi-publish")
require("packages-dir: dist" in publish, "publish must set packages-dir: dist")
require("pyproject.toml" in publish and "GITHUB_REF_NAME" in publish,
        "publish must check the version against the tag")

# id-token: write only in publish.
for name, block in blocks.items():
    has_id_token = "id-token: write" in block
    require(has_id_token == (name == "publish"), f"job {name} must {'have' if name == 'publish' else 'not have'} id-token: write")
print("wheels.yml: py-v* trigger and publish job as required")
PY

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: {message}")


# Read the simple scalar fields used by the repository's citation format.
citation = Path("CITATION.cff").read_text(encoding="utf-8")


def scalar(key):
    values = re.findall(rf"^{re.escape(key)}: *(.+)$", citation, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff must have one {key}")
    value = values[0].strip()
    return json.loads(value) if value.startswith('"') else value


require(scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = scalar("title")
require(isinstance(title, str) and bool(title), "CITATION.cff title must not be empty")
require(scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
for key, value in re.findall(
    r'^\s*(?:-\s*)?(orcid|doi|date-released):([^\n]*)$', citation, re.MULTILINE
):
    require(value.strip() == '""', f"CITATION.cff {key} must be absent or empty")

zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I <<'PY'
import os
import subprocess
import tarfile
import tempfile

# Extra paths of the Cargo.toml include list (data folders outside src/, tests/, examples/).
EXTRA = ()
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit(f"gate: ERROR: {message}")


def allowed(path):
    if path in FILES or path.startswith(("src/", "tests/", "examples/", "benches/")):
        return True
    return any(path == extra or path.startswith(extra.rstrip("/") + "/") for extra in EXTRA)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"crates.io package lists a path that is not allowed: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"crates.io package does not list {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"crates.io package archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: the unpacked package passes its own tests (no python3, node or git)"
python3 -I - "$PWD" <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = sys.argv[1]
# ricemath-core 0.1.3 is not on crates.io yet: patch it to the checked copy, for the package and for its test.
# Remove the patch when 0.1.3 is published.
patch = ["--config", f'patch.crates-io.ricemath-core.path="{repo}/vendor/generated/num-core"']


def fail(message):
    raise SystemExit(f"gate: ERROR: {message}")


run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
    cwd=repo, capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    fail(f"cargo package failed (exit {run.returncode}): {run.stderr.strip()}")
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-sections-*.crate"))
if len(crates) != 1:
    fail(f"expected exactly one ricemath-sections .crate file, found {len(crates)}")
# The test binaries hold the path of the unpacked folder: build them fresh each time.
shutil.rmtree(os.path.join(repo, "target", "package-test"), ignore_errors=True)
work = tempfile.mkdtemp(prefix="ricemath-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    unpacked = glob.glob(os.path.join(work, "ricemath-sections-*"))
    if len(unpacked) != 1:
        fail("the .crate file does not hold one package folder")
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bin_dir, tool)
        with open(path, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = {
        "PATH": bin_dir,
        "HOME": os.environ.get("HOME", work),
        "CARGO_TARGET_DIR": os.path.join(repo, "target", "package-test"),
    }
    for name in ("CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "TMPDIR"):
        if name in os.environ:
            env[name] = os.environ[name]
    test = subprocess.run(
        [os.path.join(bin_dir, "cargo"), "test", "--offline", *patch],
        cwd=unpacked[0], env=env, capture_output=True, text=True, check=False,
    )
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr, file=sys.stderr)
        fail(f"cargo test in the unpacked package failed (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", test.stdout, re.M))
    if total == 0:
        fail("the unpacked package ran 0 tests")
    print(f"unpacked package: {total} tests passed")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "python/pyproject.toml has the version of Cargo.toml (standard-library check, with its self-test)"
python3 -I <<'PY'
import tomllib
from pathlib import Path


def differs(cargo, pyproject):
    crate = tomllib.loads(cargo)["package"]["version"]
    python = tomllib.loads(pyproject)["project"]["version"]
    if crate == python:
        return None
    return f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"


# Self-test: equal versions pass, each difference fails.
for version, bad in (("1.2.3", False), ("1.2.2", True), ("1.2.30", True)):
    found = differs('[package]\nversion = "1.2.3"\n', f'[project]\nversion = "{version}"\n')
    if (found is not None) != bad:
        raise SystemExit(f"gate: ERROR: self-test of the version check failed for {version}")

message = differs(
    Path("Cargo.toml").read_text(encoding="utf-8"),
    Path("python/pyproject.toml").read_text(encoding="utf-8"),
)
if message:
    raise SystemExit(f"gate: ERROR: {message}")
PY

step "no retired macOS runner in a workflow file (standard-library check)"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "no bad GitHub Action pin in a workflow file (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "workflow jobs that run pip install set up Python first (standard-library check)"
python3 -I tools/check_setup_python.py --self-test
python3 -I tools/check_setup_python.py

step "npm workflow: publish only on tag npm-v*, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item has a spec, each spec names an item of a module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: sources and methods of the public functions (standard-library check, with its self-test)"
python3 -I tools/bibliography.py --self-test
python3 -I tools/bibliography.py --check

step "public functions have Usage, Examples, See also and Result Errors rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "vendored number crate matches vendor/generated/num-core/SNAPSHOT (standard-library check, with its self-test)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "COBOL: GnuCOBOL 3 or later (cobol/)"
require_tool cobc
cobc_version=$(cobc --version | sed -n '1s/^.* //p')
[[ ${cobc_version%%.*} =~ ^[0-9]+$ ]] && [ "${cobc_version%%.*}" -ge 3 ] \
  || fail "required tool cobc must be GnuCOBOL 3 or later, found: $cobc_version"
step "COBOL: replay of the fixtures and C results, rejected input, example output"
mkdir -p target/cobol
cargo build --offline --locked $J --release -p ricemath-sections-capi
cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/cobol/fixture_results.tsv
cc -std=c99 -Wall -Wextra -Werror -I capi/include cobol/tests/cresults.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/cobol/cresults
target/cobol/cresults target/cobol/fixture_results.tsv > target/cobol/results.tsv
COBC=(cobc -x -free -fstatic-call -fnotrunc -I cobol/copy)
CAPI_LINK=(target/release/libricemath_sections_capi.a -ldl -lpthread -lm)
"${COBC[@]}" -o target/cobol/replay cobol/tests/replay.cob "${CAPI_LINK[@]}"
"${COBC[@]}" -o target/cobol/errors cobol/tests/errors.cob "${CAPI_LINK[@]}"
"${COBC[@]}" -o target/cobol/pipe cobol/examples/pipe.cob -L target/release -lricemath_sections_capi
RICEMATH_SECTIONS_RESULTS="$PWD/target/cobol/results.tsv" target/cobol/replay
target/cobol/errors
"${COBC[@]}" -o target/cobol/formed cobol/tests/formed.cob "${CAPI_LINK[@]}"
target/cobol/formed
"${COBC[@]}" -o target/cobol/rounded cobol/tests/rounded.cob "${CAPI_LINK[@]}"
target/cobol/rounded
"${COBC[@]}" -o target/cobol/uncertain cobol/examples/uncertain.cob "${CAPI_LINK[@]}"
target/cobol/uncertain | grep -qx "uncertain: ok"

step "Fortran: interfaces and generated root/taper references"
require_tool gfortran
mkdir -p target/fortran
gfortran -std=f2018 -Wall -Jtarget/fortran -Itarget/fortran fortran/src/ricemath_sections.f90 fortran/test/formed.f90 "${CAPI_LINK[@]}" -o target/fortran/formed
(cd fortran && ../target/fortran/formed)
gfortran -std=f2018 -Wall -Jtarget/fortran -Itarget/fortran fortran/src/ricemath_sections.f90 fortran/test/uncertain.f90 "${CAPI_LINK[@]}" -o target/fortran/uncertain
target/fortran/uncertain tests/data/uncertain_reference.tsv
gfortran -std=f2018 -Wall -Jtarget/fortran -Itarget/fortran fortran/src/ricemath_sections.f90 fortran/test/page.f90 "${CAPI_LINK[@]}" -o target/fortran/page
gfortran -std=f2018 -Wall -Jtarget/fortran -Itarget/fortran fortran/src/ricemath_sections.f90 fortran/test/uncertain_principal.f90 "${CAPI_LINK[@]}" -o target/fortran/uncertain_principal
target/fortran/uncertain_principal tests/data/uncertain_principal_reference.tsv
python3 tools/check_fortran_coverage.py
python3 tools/check_fortran_coverage.py --self-test
target/fortran/page
python3 tools/check_fortran_example.py "${CAPI_LINK[@]}"
python3 tools/check_fortran_example.py --self-test "${CAPI_LINK[@]}"
awk '$0 == "<!-- expected output of cobol/examples/pipe.cob -->" { m = 1; next }
  m && !f && $0 == "```text" { f = 1; next }
  f && $0 == "```" { exit }
  f { print }' cobol/README.md > target/cobol/pipe.expected
test -s target/cobol/pipe.expected
LD_LIBRARY_PATH=target/release target/cobol/pipe > target/cobol/pipe.out
diff -u target/cobol/pipe.expected target/cobol/pipe.out

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-sections --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-sections --features simd
cargo build --offline --locked $J -p ricemath-sections --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_SECTIONS_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-sections --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-sections --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-sections --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=qemu-aarch64
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J -p ricemath-sections --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-sections-capi
mkdir -p target/capi

step "repository basics: files, one version, workflows, links, words, package (with its self-test)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list (SBOM) and the pkg-config file of the C archive"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-sections-capi "$BASICS_TMP/capi.cdx.json"
python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1])); assert d["bomFormat"] == "CycloneDX" and d["metadata"]["component"]["name"] == "ricemath-sections-capi"' "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_sections_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_sections_capi
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" cc -std=c99 -Wall -Wextra -Werror -pedantic $(PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --cflags ricemath_sections_capi) capi/examples/example.c $(PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --libs ricemath_sections_capi) -o "$BASICS_TMP/example"
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/example" > /dev/null

step "C library: header equals exports"
python3 -I tools/check_c_exports.py target/release/libricemath_sections_capi.a capi/include/ricemath_sections.h capi/include/ricemath_sections_uncertain.h
python3 -I tools/test_check_c_exports.py
step "languages: each function of the C header, and the exports of the library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_sections_capi.so
python3 -I tools/check_scope_forms.py docs/uncertainty-scope.md capi/include/ricemath_sections_uncertain.h
python3 -I tools/test_check_scope_forms.py
python3 -I tools/test_build_sdist.py

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_sections.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: uncertain header, C99 test, C++11 with a second header of the same guarded types"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I tests tests/c_uncertain.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain tests/data/uncertain_reference.tsv
printf '#include "ricemath_sections_uncertain.h"\n#include "c_second_header.h"\n#include "ricemath_sections_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -I tests -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_sections_capi -lm -o target/capi/example-shared
awk '$0 == "<!-- expected output of capi/examples/example.c -->" { m = 1; next }
  m && !f && $0 == "```text" { f = 1; next }
  f && $0 == "```" { exit }
  f { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out

step "Java: required JDK tools, Java 22 FFM binding, native replay and user example"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
python3 -I java/check-pom.py
node --test java/package.test.mjs
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/sections/*.java java/src/test/java/com/ricemath/sections/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc java/src/main/java/com/ricemath/sections/*.java
cargo run --offline --locked $J --release --quiet -p ricemath-sections-wasm --example fixture_results > target/java-fixture-results.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/java-reference
target/java-reference > target/java-extra-results.txt
JAVA_NATIVE=(--enable-native-access=ALL-UNNAMED "-Dricemath.sections.lib=$PWD/target/release/libricemath_sections_capi.so" -cp target/java)
java "${JAVA_NATIVE[@]}" com.ricemath.sections.BindingTest target/java-fixture-results.tsv
java "${JAVA_NATIVE[@]}" com.ricemath.sections.ExtraTest target/java-extra-results.txt
java "${JAVA_NATIVE[@]}" com.ricemath.sections.IntegrationTest "$PWD/target/release/libricemath_sections_capi.so"
java "${JAVA_NATIVE[@]}" com.ricemath.sections.UncertainTest tests/data/uncertain_reference.tsv

step "Java: bundled host jar replays without a library property or search path"
mkdir -p target/java-main target/java-resources/native
javac --release 22 -Xlint:all -Werror -d target/java-main java/src/main/java/com/ricemath/sections/*.java
JAVA_PLATFORM=$(java "${JAVA_NATIVE[@]}" com.ricemath.sections.IntegrationTest platform)
mkdir -p "target/java-resources/native/$JAVA_PLATFORM"
cp target/release/libricemath_sections_capi.so "target/java-resources/native/$JAVA_PLATFORM/"
jar --create --file target/ricemath-sections.jar -C target/java-main . -C target/java-resources .
env -u RICEMATH_SECTIONS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/ricemath-sections.jar:target/java com.ricemath.sections.BindingTest target/java-fixture-results.tsv
env -u RICEMATH_SECTIONS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/ricemath-sections.jar:target/java com.ricemath.sections.IntegrationTest bundled
env -u RICEMATH_SECTIONS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/ricemath-sections.jar:target/java com.ricemath.sections.ExtraTest target/java-extra-results.txt


step "C#: build, format, user page and native replay (csharp/)"
require_tool dotnet
mkdir -p target/csharp-nosource target/csharp
CS_RESTORE=(-p:RestoreSources="$PWD/target/csharp-nosource")
dotnet restore csharp/tests/RiceMath.Sections.Tests.csproj "${CS_RESTORE[@]}" --nologo -v q
dotnet build csharp/tests/RiceMath.Sections.Tests.csproj --no-restore -o target/csharp --nologo -v q
dotnet format csharp/tests/RiceMath.Sections.Tests.csproj --verify-no-changes --no-restore
cargo build --offline --locked $J --release -p ricemath-sections-capi
cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/csharp-fixture-results.tsv
RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" \
  dotnet target/csharp/RiceMath.Sections.Tests.dll target/csharp-fixture-results.tsv capi/include/ricemath_sections.h csharp/README.md
env -u RICEMATH_SECTIONS_LIB dotnet target/csharp/RiceMath.Sections.Tests.dll --missing-lib | grep -q RICEMATH_SECTIONS_LIB
step "C#: NuGet package for this platform, metadata, and replay from the local package folder"
CS_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
case "$(uname -m)" in aarch64|arm64) CS_RID=linux-arm64 ;; *) CS_RID=linux-x64 ;; esac
rm -rf target/nuget target/nuget-native target/nuget-cache target/csharp-pkg
mkdir -p "target/nuget-native/$CS_RID" target/nuget target/csharp-pkg
cp target/release/libricemath_sections_capi.so "target/nuget-native/$CS_RID/"
dotnet pack csharp/src/RiceMath.Sections.csproj -c Release -o target/nuget -p:NativeStage="$PWD/target/nuget-native" -p:RestoreSources="$PWD/target/csharp-nosource" --nologo -v q
python3 -I csharp/check_nupkg.py "target/nuget/RiceMath.Sections.$CS_VERSION.nupkg" "$CS_VERSION" "$CS_RID"
CS_PKG=(-p:UsePackage=true -p:PackageVersion="$CS_VERSION" -p:RestoreSources="$PWD/target/nuget" -p:RestorePackagesPath="$PWD/target/nuget-cache")
dotnet restore csharp/tests/RiceMath.Sections.Tests.csproj "${CS_PKG[@]}" --nologo -v q
dotnet build csharp/tests/RiceMath.Sections.Tests.csproj --no-restore "${CS_PKG[@]}" -o target/csharp-pkg --nologo -v q
env -u RICEMATH_SECTIONS_LIB -u LD_LIBRARY_PATH \
  dotnet target/csharp-pkg/RiceMath.Sections.Tests.dll target/csharp-fixture-results.tsv capi/include/ricemath_sections.h csharp/README.md
step "C#: NuGet package, metadata, and fixture replay from the local package folder (csharp/pack.sh)"
bash csharp/pack.sh
step "nuget.yml: uploads the artifact nuget-package, no publish step, no key, actions pinned"
python3 -I <<'PY'
import re
from pathlib import Path

text = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
assert "name: nuget-package" in text, "artifact"
assert "environment:" not in text and "secrets." not in text, "no key"
assert not re.search(r"nuget push|api-key|curl", text, re.I), "no publish step"
uses = re.findall(r"^\s*(?:-\s*)?uses:\s*(\S+)", text, re.M)
assert uses, "no action"
for u in uses:
    assert re.fullmatch(r"[\w.-]+/[\w.-]+(/[\w./-]+)?@[0-9a-f]{40}", u), u
    assert not u.startswith("ricemath/"), u
print("nuget.yml ok")
PY

step "R: package builds against the C library, tests and fixture replay pass (r/)"
mkdir -p target/r/lib
cargo run --offline --locked $J --release --quiet -p ricemath-sections-wasm --example fixture_results > target/r/fixture_results.tsv
R CMD INSTALL --no-docs --library=target/r/lib r > target/r/install.log 2>&1 || { cat target/r/install.log; exit 1; }
RICEMATH_SECTIONS_RESULTS="$PWD/target/r/fixture_results.tsv" \
  Rscript -e '.libPaths(c(normalizePath("target/r/lib"), .libPaths())); library(testthat); library(ricemathsections); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sections-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm target/wasm/ricemath_sections_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_sections_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_sections_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/uncertain.mjs target/wasm/ricemath_sections_wasm.wasm tests/data/uncertain_reference.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
  node wasm/js/example.mjs target/wasm/ricemath_sections_wasm.wasm > target/wasm/example.actual
  awk '$0 == "<!-- expected output of wasm/js/example.mjs -->" { m = 1; next }
    m && !f && $0 == "```text" { f = 1; next }
    f && $0 == "```" { exit }
    f { print }' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: npm README example, section order and links"
  node --test wasm/tests/readme.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# ~/.cache is not writable here: go-build is mode 0700 and owned by another
# user, and staticcheck and golangci-lint cannot create files under ~/.cache.
# This run keeps those caches under target/. Later steps keep the default.
export GOCACHE="$PWD/target/gocache"
xdg_cache="$PWD/target/xdg-cache"
golangci_cache="$PWD/target/golangci-lint-cache"
mkdir -p "$GOCACHE" "$xdg_cache" "$golangci_cache"

what="Go: build, vet, standard library only (go/)"
step "$what"
test ! -e go/go.sum
if grep -q '^require' go/go.mod; then echo "go/go.mod has a require line"; exit 1; fi
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || { echo "$f differs from tests/fixtures/${f##*/}"; exit 1; }
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
what="Go: gofumpt -l and goimports -l print nothing"
step "$what"
for tool in gofumpt goimports; do
  out=$("$tool" -l go); [ -z "$out" ] || { printf '%s -l:\n%s\n' "$tool" "$out"; exit 1; }
done
what="Go: staticcheck and golangci-lint"
step "$what"
(cd go && XDG_CACHE_HOME="$xdg_cache" staticcheck -tags ricemath_capi ./...)
(cd go && GOLANGCI_LINT_CACHE="$golangci_cache" golangci-lint run --build-tags ricemath_capi ./...)
what="Go: tests with the race detector, benchmarks once"
step "$what"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
what="Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
step "$what"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$tmp/go.tar"
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/sections \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

ADA_OBJ="$PWD/target/ada"
# gnatcheck is installed outside the default PATH on this box; put its folder first when it exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH
fi
# AUnit is found through the system GPR path (/usr/share/gpr/aunit.gpr).
if [ -d /usr/share/gpr ]; then
  GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"; export GPR_PROJECT_PATH
fi
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -P ada/ricemath_sections.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -q
else fail "required tool gprbuild is not installed; install package gprbuild"; fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_sections.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ"
else echo "SKIPPED: gnatformat"; fi
step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  if ! gnatcheck -P ada/ricemath_sections.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -rules -from=gnatcheck.rules; then
    # Findings go to gnatcheck.out in the object folder, not to the screen.
    find "$ADA_OBJ" -name 'gnatcheck.out' -exec cat {} + 2>/dev/null || true
    fail "gnatcheck reported findings or an unknown rule (see above)"
  fi
else echo "SKIPPED: gnatcheck"; fi
step "Ada: gnatprove level 2 (silver) on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_sections.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" --level=2 --mode=silver -q
else echo "SKIPPED: gnatprove"; fi
step "Ada: uncertain forms (plain literal calls, reference table, near_limit, errors)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -P ada/uncertain_check.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -q
  "$ADA_OBJ/bin/uncertain_check" tests/data/uncertain_reference.tsv
else fail "required tool gprbuild is not installed; install package gprbuild"; fi
step "Ada: AUnit tests, Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  gprls -P ada/tests.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" >/dev/null 2>&1 \
    || fail "AUnit (aunit.gpr) is not found by gprbuild; install AUnit or set GPR_PROJECT_PATH"
  gprbuild -P ada/tests.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -q
  "$ADA_OBJ/bin/test_main"
else fail "required tool gprbuild is not installed; install package gprbuild"; fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python; ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" RICEMATH_SECTIONS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Notebook: deterministic bytes, stored outputs, fixture values and regression tests"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" python3 tools/gen_notebook.py --check
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" python3 tools/check_notebook.py
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" node --test tests/notebook.mjs

step "Python: wheel build (maturin, pyo3 module), install and replay"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
# Required, not skipped: gate-prerequisites.mjs allows a skip only for absent repository files.
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp "$licence" "python/$licence" || fail "python/$licence differs from $licence"
done
rm -rf target/wheels target/wheel-venv target/wheel-run
mkdir -p target/wheels target/wheel-run
(cd python && CARGO_TARGET_DIR="$OLDPWD/target/pyo3" maturin build --offline --locked --release -i python3 -o "$OLDPWD/target/wheels")
set -- target/wheels/pyrmathsections-0.1.2-cp311-abi3-*.whl
[ "$#" -eq 1 ] && [ -f "$1" ] || fail "expected exactly one pyrmathsections-0.1.2-cp311-abi3-*.whl in target/wheels"
WHEEL="$PWD/$1"
python3 -I - "$WHEEL" <<'PYWHEEL'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = set(wheel.namelist())
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [path for path in names if path.endswith(".dist-info/licenses/" + name)]
        if len(matches) != 1 or wheel.read(matches[0]) != open(name, "rb").read():
            raise SystemExit(f"gate: ERROR: wheel {name} missing or differs from root")
PYWHEEL
python3 -I -m zipfile -l "$WHEEL" | grep -Eq '^pyrmathsections/_native_pyo3[^/ ]*\.(so|pyd) ' \
  || fail "wheel $1 has no pyrmathsections/_native_pyo3 extension module"
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$WHEEL"
(
  cd target/wheel-run
  unset RICEMATH_SECTIONS_LIB PYTHONPATH
  VENV_PY="$OLDPWD/target/wheel-venv/bin/python"
  "$VENV_PY" -I -c 'import pathlib, sys, pyrmathsections; from pyrmathsections import _native_pyo3 as n; p = pathlib.Path(n.__file__); sys.exit(0 if pyrmathsections._impl is n and "wheel-venv" in p.parts else f"pyrmathsections uses {pyrmathsections._impl!r} from {p}")'
  # The replay through the compiled module needs no C library.
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$VENV_PY" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_formed.py"
  # The pyo3 tests compare the compiled module with the ctypes layer over the self-built C library.
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_LIB="$OLDPWD/target/release/libricemath_sections_capi.so" \
    RICEMATH_SECTIONS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$VENV_PY" -m pytest -q -p no:cacheprovider --rootdir "$OLDPWD/python/pyo3" "$OLDPWD/python/pyo3/tests"
)

what="Python: pyo3 package (python/pyo3): fmt, clippy, build"
step "$what"
export CARGO_TARGET_DIR="$PWD/target/pyo3"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
unset CARGO_TARGET_DIR

step "Python: source package (sdist) content, install with no C library, replay"
# The script moves the wheel staging copies out of python/ for the build and puts them back after it.
python3 -I tools/gen_keep.py --check
rm -rf target/sdist-gate
CARGO_TARGET_DIR="$PWD/target/pyo3" bash tools/python/build_sdist.sh target/sdist-gate
python3 -I - <<'PY'
import glob
import tarfile

(archive,) = glob.glob("target/sdist-gate/*.tar.gz")
names = tarfile.open(archive).getnames()
base = names[0].split("/")[0]
for need in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
             "python/pyo3/Cargo.lock", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if names.count(f"{base}/{need}") != 1:
        raise SystemExit(f"gate: ERROR: the source package has no {need}, or it has it more than once")
bad = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad or any("/_lib/" in n for n in names):
    raise SystemExit(f"gate: ERROR: the source package holds built files: {bad}")
print(f"source package {archive}: {len(names)} files, no built library")
PY
bash tools/python/sdist_install_check.sh target/sdist-gate target/python/fixture_results.tsv

step "Python: pyo3 module checks with the free-threaded feature (normal Python)"
cargo check --offline --locked --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $(find perl -type f -name '*.pm' | sort); do
  if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$out"; exit 1
  fi
  printf '%s\n' "$out"
  if [[ "$out" == *'*** WARNING'* || "$out" == *'*** ERROR'* ]]; then exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Enforce documented exceptions.
perl -ne '
  if (/\#\#\s*no\s+critic\b/ &&
      !/\#\# no critic \([A-Za-z]\w*(?:::\w+)*\) -- \S/) {
    die "$ARGV:$.: lint exception requires a named policy and -- reason\n";
  }
  close ARGV if eof;
' $PERL_FILES
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests and standalone CPAN tarball outside the repository"
cargo build --offline --locked $J --release -p ricemath-sections-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" RICEMATH_SECTIONS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
BAD_PRAGMA=$(grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' 2>/dev/null |
  grep -vE 'mh:ignore_style.* -- [^ ]|pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\)' || true)
if [ -n "$BAD_PRAGMA" ]; then echo "lint exception without a reason:"; echo "$BAD_PRAGMA"; exit 1; fi
for mh_tool in mh_style mh_lint mh_metric; do
  if [ "$mh_tool" = mh_metric ]; then "$mh_tool" --ci matlab; else "$mh_tool" matlab; fi
done

step "MATLAB: MEX gateway C lint"
OCT_INC=$(mkoctfile -p OCTINCLUDEDIR)
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-sections-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sections_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SECTIONS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Require a named rule and a reason for each lint exception.
perl -ne '
  if (/eslint-disable/ &&
      !m{// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S}) {
    die "$ARGV:$.: lint exception requires a named rule and -- reason\n";
  }
  close ARGV if eof;
' $(find excel -type f \( -name '*.ts' -o -name '*.mjs' -o -name '*.js' \) | sort)
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then echo "SKIPPED: excel/manifest.xml is not present"
else node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_SECTIONS_WASM="$PWD/target/wasm/ricemath_sections_wasm.wasm" \
  RICEMATH_SECTIONS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs build target/excel/dist; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
XLL_CARGO=(cargo)
if [ -n "${WINDOWS_TOOLCHAIN:-}" ]; then
  XLL_CARGO=(cargo "+$WINDOWS_TOOLCHAIN")
fi
"${XLL_CARGO[@]}" build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sections-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_LIB="target/$XLL_TARGET/release/libricemath_sections_capi.a"
NATIVE=$("${XLL_CARGO[@]}" rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sections-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_sections.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INC=$($XLL_CC -print-sysroot)/include
if [ ! -f "$XLL_INC/windows.h" ]; then XLL_INC=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INC"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
    cargo run --offline --locked $J --quiet -p ricemath-sections-wasm --example fixture_results > target/xll/fixture_results.tsv
    WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_sections.xll target/xll/fixture_results.tsv tests/fixtures
step "XLL: coverage of the C header"
python3 tools/check_xll_coverage.py
python3 tools/check_xll_coverage.py --self-test

step "examples: each docs/examples run block prints its output block (standard-library check)"
mkdir -p target/examples-check/tmp target/examples-check/cache
TMPDIR="$PWD/target/examples-check/tmp" XDG_CACHE_HOME="$PWD/target/examples-check/cache" \
  GOCACHE="$PWD/target/examples-check/cache/go" python3 -I tools/check_examples.py --self-test
TMPDIR="$PWD/target/examples-check/tmp" XDG_CACHE_HOME="$PWD/target/examples-check/cache" \
  GOCACHE="$PWD/target/examples-check/cache/go" python3 -I tools/check_examples.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, footer, banned text (standard-library check, with its self-test)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "lint script for the other languages (tools/lint.sh)"
sh tools/lint.sh --all
printf '\nGATE GREEN\n'
