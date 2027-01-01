# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points S1 to S14, input rules I1 to I6, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath and numpy for the oracle; no code of another
   library). To add a source: check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, run or copy:** Numerical Recipes (any edition, book code or text), GSL and
   any other GPL or LGPL code, the source of Boost, and the source code of another section-property library
   (for example sectionproperties).
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
3. Copy no table of commercial shapes (AISC, Eurocode, a steel producer's catalogue). This crate has no shape
   database.
4. Write the Rust code new from the formula in the spec.
5. Dependencies of the library: `libm` only (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the
   checked copy in `vendor/generated/num-core/`, written only by the factory import step, with
   `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
6. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the formulas in
   `tools/oracle/formulas.py`. Never type a fixture value.
2. A row may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, do not
   "fix" the fixture to make a test pass: write what you found in the commit message.
3. If a correct implementation with the forms of the spec cannot reach the tolerance of a row, do not change
   the fixture and do not loosen the check. Commit the rest, and write in the commit message the line
   `FIXTURE-TOLERANCE: <item> case <case> <type>: error <e> eps*scale, k = <k>` for each such row.
4. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
5. A validation route must not call the code under test. Route O (mpmath, 60 digits), route S (a second
   mpmath calculation that does not use the closed form) and route X (numpy polygon sums, a coarse check
   inside the generator) share no code with the crate. Route P (properties) is checked by
   `tests/common/mod.rs` and in the test files with the crate's own functions.
6. The fixture header names the generator, its version, the Python, mpmath and numpy versions, the date and
   the precision. The tolerances are defined in that header and in `tests/common/mod.rs`, not in a test of
   one item.
7. The generator needs mpmath and numpy. The gate does not run it and needs neither.

## 3. One file set per row

1. An item row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec files (`spec/<item>.yaml`). It adds nothing to `src/lib.rs`,
   `src/float.rs`, `src/input.rs`, `src/section.rs`, `src/transform.rs`, `src/rects.rs`, `src/basic.rs`,
   `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`.
2. The stub module doc gives the signatures to write. Keep them exactly. Replace the stub doc with the doc
   of the finished module.
3. When an item exists, set `status: implemented` in its spec. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `forbid(unsafe_code)` in the default build; only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with `// SAFETY:`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
   The folders `kotlin/`, `php/`, `swift/` and `vb/` each have their package, their tests, their page
   and their own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. An item of a module is called by its module path in the tests of its row (for example
   `ricemath_sections::straight::Triangle`). Only the report row adds re-exports at the crate root.

Java binding rows edit `java/`, their gate steps and the user pages. They may add up to 30 files.
C# binding rows edit `csharp/`, their gate steps and the user pages. They may add up to 30 files.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. A textbook that was not read is cited `read: none`.

## 4a. Bibliography rule

A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
`docs/methods/<module>.md` (or a `same-as` entry). A function that is not complete goes in
`docs/missing-citations.txt`. Run `python3 -I tools/bibliography.py --write`, then `--check` (the gate does).
The form is in `docs/bibliography/README.md`. Write "the formula is published in ...", never that a paper makes a
work public domain.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math goes
   through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. The crate gives geometry only: no shape database, no design code check, no units, no material data.
4. Every public item has a spec in `spec/` with the routes O, S and P, all tested through
   `tests/common/mod.rs` and the test file of its row.
5. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
6. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's tests.
7. Do not publish, push, or create remote repositories. The owner does the first publish.
8. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
9. The Perl dist `perl/` (Math::RiceMath::Sections) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
10. The MATLAB/Octave functions (`ricemath.sections`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
11. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `SECTIONS`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

12. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
13. The Ada crate `ada/` (Alire crate `ricemath_sections`, Ada 2022, generic over `type Real is digits <>`) returns errors as values, not exceptions; Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`), never `tools/gate.sh` (the first Ada row wrote all Ada steps), add at most 6 new files, keep the Ada steps of `tools/gate.sh` green, mark a unit with float arithmetic `SPARK_Mode => Off` with a one-line reason, and write a lint exception only as `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>")` with a matching `Exempt_Off`, or `pragma Warnings (Off, "<text>", Reason => "<reason>")`.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, input rules, rows, later work |
| `src/float.rs`, `src/input.rs`, `src/section.rs` | The shared API: `Float`, `Error` and the input checks, `Section`, `Plastic`, `Shape`, `finish` (seed; rows do not edit) |
| `src/transform.rs` | `shift`, `rotate`, `principal` (seed) |
| `src/rects.rs` | The crate-internal helper for shapes made of rectangles (seed) |
| `src/basic.rs` | `Rectangle`, `Circle`, `HollowCircle` (seed; the model for every shape row) |
| `src/<module>.rs` | One module per row; the stub doc names its row and signatures |
| `tests/common/mod.rs` | Fixture reader and replay helpers (seed; rows do not edit) |
| `tests/basic.rs` | The tests of the seed shapes (the model for every test file) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The formulas (mpmath and numpy) and the fixture generator |
| `spec/` | One spec per public item |
| `docs/` | Generated reports and the release checklist (made by rows) |

## C library error details
Computing functions take caller-owned `detail` last; null is allowed.
`rm_sections_error_kind`, `rm_sections_error_kind_name`, `rm_sections_status_name`, and `rm_sections_version` omit it.
`Fault` retains diagnostics; `finish` writes the whole struct once, zero on success.
Order: null checks, conversions, core call, successful outputs, detail write, return.
The field is the core name; the code identifies the C argument.
No error state is stored. Use one aligned, writable, disjoint detail struct per call in progress.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| the functions a language does not have yet | `tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with `python3 -I tools/check_language_functions.py --write` |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
After a merge conflict in tools/language_gaps.txt or in tools/language_gaps/: take the version of the base (when the base does not have the file, `git rm` it), then run `python3 -I tools/check_language_functions.py --write`. Never join both sides: this brings back lines of finished functions.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
