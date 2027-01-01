# SVERIF-2 report: ricemath-sections 0.1 checked against docs/sverif/dod.md

Base: 33e1a5537424. Date: 2026-12-07. Fresh points: `tests/sverif/generated/fresh_points.tsv`, written by
`python3 tools/sverif/fresh_points.py --date 2026-12-07` (route O of `tools/oracle/gen_fixtures.py`, mpmath
1.3.0, 251 rows over 32 items, f64 and f32; 3 candidates dropped because they equal a fixture input or repeat
after rounding). A second run gives the same bytes. Tests: `tests/sverif.rs` (39 run, 2 ignored; the D3 and D4 rows were added by SVERIF-FIX-3).

Recheck 1 (SVERIF-4-RECHECK-1, base c4ea6be4a489, date 2026-12-07): after the merge of SVERIF-FIX-1, FIX-2 and
FIX-3. `cargo test --offline --test sverif` gives `41 passed; 0 failed; 1 ignored`; the one ignored test is
`symmetric_shapes_have_exact_zero_ixy` (F4). The fresh points were not drawn again (the fix rows changed no
formula of route O; the tsv replays unchanged). Rows changed by this recheck are marked "(recheck 1)".

FIX-R2-2 (date 2026-12-08): fresh points drawn again with `python3 -I tools/sverif/fresh_points.py --date
2026-12-08` (321 rows: the 251 earlier rows, 4 far-from-origin rows, 60 moment-set rows, 6 warping rows).
`cargo test --offline --test sverif` gives `45 passed; 0 failed; 1 ignored`. Rows changed: "(FIX-R2-2)".

Recheck 2 (SECTIONS-SVERIF-FIX-R2-3, base b42d6d91, date 2026-12-08): binding replays, per-item docs and test
quality (D5.3-D5.6, D5.8, D5.12, D5.13, D6.2-D6.9, D7.3, D7.5-D7.7). Evidence is one run of
`nice -n 10 tools/gate.sh` (exit 0, last line `GATE GREEN`), greps and a scoped `cargo mutants` (27.1.0). Rows
changed are marked "(recheck 2)". D2.4 route X stays SKIPPED: no upstream module exists.

Recheck R2 (SECTIONS-SVERIF-4-RECHECK-2, base 0d9f541a0cee, date 2026-12-08): after the merge of fix rows
R2-1, R2-2, R2-3 and R2-4. `cargo test --offline --test sverif` gives `46 passed; 0 failed; 0 ignored`.
`python3 -I tools/sverif/fresh_points.py --date 2026-12-08` (mpmath 1.3.0, numpy 2.3.5) writes the same tsv
bytes and now also checks route X (D2.4). Rows changed: "(recheck R2)".

Recheck 3 (SECTIONS-SVERIF-4-RECHECK-3, base 5925ccea, date 2026-12-15): after the merge of fix rows R3-1,
R3-2 and R3-3. `cargo test --offline --test sverif --test doc_examples` passes with no ignored test
(`sverif`: 50 passed; then one test added for D3.17, and `bash tools/gate.sh` ends `GATE GREEN`, exit 0);
`cargo test --doc --offline`: `111 passed; 0 failed`. `python3 -I tools/sverif/fresh_points.py --date
2026-12-08` (mpmath 1.3.0, numpy 2.3.5) writes 336 rows, the same bytes as before, with routes S and X equal.
F1-F8 stay closed. One new doc finding, F9 (D1.16, grade B). Rows changed: "(recheck 3)".

## Statements

"yes" means checked here with the named evidence. "SKIPPED" means not checked in this row; all SKIPPED
statements form finding F3. Historical rechecks below are retained as history; the current assessment at the end supersedes their grade and closure claims.

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `src/lib.rs:85-108` re-exports Float, Error, Plastic, Section, Shape, Moments, Principal, principal, rotate, shift; `pub const VERSION` |
| D1.2 | yes | `src/lib.rs:90-100`: the 17 shape types |
| D1.3 | yes | `tests/sverif.rs` `section()` calls every constructor of the spec methods (IShape::new 6, ::symmetric 4, Angle::equal, RegularPolygon::new(u32, T)) and compiles |
| D1.4 | yes | `tests/sverif.rs` calls `polygon` and `polygon_plastic` with `&[[T; 2]]` for f32 and f64 |
| D1.5 | yes | `tests/sverif.rs` `section()` arm "composite": `Composite::new`, `add(.., dx, dy, angle, weight)?`, `section()` |
| D1.6 | yes | `tests/sverif.rs` `torsion()` calls the seven functions |
| D1.7 | yes | `src/lib.rs:105`; `principal` called in `principal_with_zero_product` |
| D1.8 | yes | (FIX-R2-2) f32/f64 use: yes (fresh-point tests); sealed: `float_cannot_be_implemented_outside_the_crate` compiles scratch crates with rustc against the crate rlib: `impl Float for u8` fails (E0117), `impl Float for Local` fails (`Sealed` not satisfied), a control crate using `Float` compiles. A compile-fail test in `tests/sverif.rs`, not a rustdoc `compile_fail` (the row may not edit `src/`) |
| D1.9 | yes | `grep -cE` of the 8 constants and 14 methods in `src/float.rs`: 44 lines (trait and two impls) |
| D1.10 | yes | `tests/common` `fields()` reads the 24 fields; `zpx`/`zpy` used as `Option` in `plastic_presence_follows_s9` |
| D1.11 | yes | `zpx`, `zpy`, `x_pna`, `y_pna` read in `replay_fresh` |
| D1.12 | yes | `src/input.rs:12` `#[non_exhaustive]`, variants at 17, 24, 30, 34; `Display` at 40; `core::error::Error` at 55 |
| D1.13 | yes | `grep -L 'status: implemented' spec/*.yaml` prints nothing; 30 files |
| D1.14 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!\|not implemented' src/ capi/src wasm/src python/pyo3/src`: only test code (`capi/src/lib.rs:1094`, `wasm/src/lib.rs:1024`); none in `src/` |
| D1.15 | yes | (recheck 1) `spec/batch.md` (added by SVERIF-FIX-2) names `polygon_batch`, `rectangle_batch` and `batch_kernel` (`grep -c batch_kernel spec/batch.md` gives 4) with `status: implemented`: F2 part closed |
| D1.16 | yes | (recheck 5) `CHANGELOG.d/sverif-fix-open-findings.md` names the three omitted constructors under Rust 0.1.0. `release_notes_name_the_beyond_01_constructors` checks the joined release notes. F9 closed after independent replay. |
| D1.17 | yes | (recheck 1) PLAN.md:41-46 "Adjustments": no tapered flange and no HSS rounded corner (sharp corners only, later work); no FEM, no warping constant, no shear area (no FEM in 0.1); sectionproperties source not read |
| D1.18 | yes | the `pub use` lines of `src/lib.rs` name geometry items only |
| D1.19 | yes | (recheck 5) `cargo tree --offline --locked -p ricemath-sections -e normal` lists libm 0.2.16 and ricemath-core 0.1.3 (alias num_core), whose only dependency is libm. The latter is the explicit AGENTS.md 1.5 owner exception; the older libm-only statement is superseded by that exception. The default unsafe/no_std attributes remain in src/lib.rs. |
| D1.20 | yes | `Vec` only in `src/simd/x86_64.rs:219` and `src/simd/aarch64.rs:202` modules under `#[cfg(all(test, feature = "std"))]` |
| D2.1 | yes | `fresh_points_f64_agree_with_route_o`, `fresh_points_f32_agree_with_route_o`: 19 constructors at new points, `k eps scale` of `tests/common` |
| D2.2 | yes | same tests, every derived field with the fixture-header checks |
| D2.3 | yes | `plastic_presence_follows_s9` (presence); `zpx`/`zpy` values compared at fresh points |
| D2.4 | yes | (recheck 5) Fresh route O replay passes in f64/f32. Regeneration checks numpy float64 polygon sums in both vertex orders at 6 f64 rows: maximum relative difference 2.2e-15, below 1e-9. This required numpy route X passes. Optional comparison against an upstream library remains a grade-B limit because no authorized module is supplied and AGENTS.md 1.2 prohibits running another section-property library. |
| D2.5 | yes | fresh points of `polygon_plastic`, both types |
| D2.6 | yes | fresh points of `composite` (scaled fixture compositions) |
| D2.7 | yes | (recheck 5) Fresh route O tests pass for seven torsion functions in both types. `python3 -I tools/sverif/fresh_points.py --date 2026-12-08` independently checks mpmath.nsum route S against O to 17 digits at 8 rectangle rows and reproduces the committed data bytes. |
| D2.8 | yes | fresh sector rows at half angles 1e-3, 1e-2, 0.3 |
| D2.9 | yes | fresh segment rows at 0.05, 0.3, 1.0, pi/2, pi - 0.3, f32 and f64 |
| D2.10 | yes | fresh row `hollow_circle` (1, 1e-4) |
| D2.11 | yes | (FIX-R2-2) 2 polygon and 2 composite f64 rows moved by 1e6 times their size (`far` in the generator); `fresh_points_f64_agree_with_route_o` checks them with the fixture checks; `far_from_origin_points_are_present` checks they exist. f32 not drawn (1e6 leaves no f32 digits: the generator's k exceeds the fixture limit) |
| D2.12 | yes | (FIX-R2-2) `random_moment_sets_agree_with_s6`: 20 random moment sets (seed 20261208) each for `shift`, `rotate`, `principal` against the S6 formulas in mpmath, k = 32; shift ixx, iyy relative, ixy k eps polar; rotate k eps polar; principal i1 relative, i2 k eps i1, theta the fixture check |
| D2.13 | yes | the f32 fresh points use the f32 fixture checks |
| D2.14 | yes | (FIX-R2-2) `warping_and_shear_centre_agree_with_spec_formulas`: Channel `shear_centre_x`, `warping_constant` and IShape `shear_centre_y`, `warping_constant` at 3 new points each against the spec `formulas`. (FIX-R3-2) `spec_formula_points_agree_with_route_o`: `CircularSector::annular`, `HollowRectangle::rounded`, `IShape::symmetric_filleted` (area, cx, cy, ixx, iyy, ixy) and the `ZShape` and `Angle` `shear_centre` at 3 new points each (`spec_rows` of `tools/sverif/fresh_points.py`, route O from the spec `formulas` in mpmath), within 32 eps of the field scale: all pass, no wrong value found |
| D3.1 | yes | `every_constructor_rejects_bad_lengths`: 19 constructors, every length at 0, -1, NaN, +inf, -inf, f32 and f64, `InvalidInput` with the input name |
| D3.2 | yes | `every_constructor_answers_subnormal_and_max`: finite fields, `OutOfRange` or a relation error (I2, I3), f32 and f64 |
| D3.3 | yes | `inner_not_less_than_outer_is_invalid`: HollowEllipse inner_width, inner_height; Angle thickness; Channel web_thickness |
| D3.4 | yes | `wall_of_half_the_depth_is_invalid`: `2t = d` and `2t = d(1+eps)`; HollowCircle, HollowRectangle, IShape::symmetric, Channel, ZShape |
| D3.5 | yes | `first_bad_input_names_the_error`: each pair of adjacent lengths of the 19 constructors |
| D3.6 | yes | `half_angle_pi_gives_the_full_circle` |
| D3.7 | yes | fresh segment rows at pi/2 - ulp, pi/2, pi/2 + ulp |
| D3.8 | yes | (recheck 1) sides 0, 1, 2, 3: `regular_polygon_side_counts`; `u32::MAX`: `regular_polygon_max_sides_answers_in_5_s` is no longer ignored and passes (SVERIF-FIX-1, `src/straight.rs` closed-form box above 4096 sides): F1 closed |
| D3.9 | yes | `triangle_apex_offset_range` |
| D3.10 | yes | `polygon_input_errors` (`polygon` and `polygon_plastic`) |
| D3.11 | yes | `composite_input_errors` (accumulator compared before and after) |
| D3.12 | yes | `composite_hole_outside_the_solid` |
| D3.13 | yes | `f32_range_is_an_error` |
| D3.14 | yes | `torsion_input_errors`: 7 functions, every input at 0, -1, NaN, +inf, -inf; f32 results above MAX and below MIN_POSITIVE are `OutOfRange` |
| D3.15 | yes | `thin_wall_empty_slice_is_an_error` |
| D3.16 | yes | `torsion_rectangle_ends_at_any_aspect` (5 s limit) |
| D3.17 | yes | `principal_with_zero_product` (bit compare, 3 cases); (recheck 3) `principal_theta_range_over_1000_sets` (fixed seed) passes: theta in (-pi/2, pi/2] |
| D3.18 | yes | InvalidInput and OutOfRange in `tests/sverif.rs`; TooFewVertices and ZeroArea through the error rows of the fresh points (`error` column) |
| D3.19 | yes | `special_values_never_panic`: constructors, polygon, polygon_plastic, torsion, shift, rotate, principal, Composite, warping constants and shear centres at NaN, +-inf, subnormal, MAX, -0.0, f32 and f64 (RegularPolygon sides = `u32::MAX`: answers, F1 closed in recheck 1) |
| D4.1 | yes | `scale_by_two_for_every_item` (19 constructors, 7 torsion functions) |
| D4.2 | yes | `internal_relations_of_every_section` (box sizes for the shapes with a simple box) |
| D4.3 | yes | `plastic_modulus_at_least_elastic` |
| D4.4 | yes | `rotation_invariants` |
| D4.5 | yes | `parallel_axis_law` |
| D4.6 | yes | `circle_relations` |
| D4.7 | yes | `hollow_is_outer_minus_inner` |
| D4.8 | yes | `symmetric_i_equals_general_i` (exact); `degenerate_equalities` (Trapezoid, RegularPolygon(4), CircularSector(pi/2)) |
| D4.9 | yes | `complement_segments_and_semicircles` |
| D4.10 | yes | `monotonic_and_bounded` |
| D4.11 | yes | `symmetry_relations` (torsion symmetry, RegularPolygon ixx = iyy): yes; exact ixy = 0: (recheck R2) `symmetric_shapes_have_exact_zero_ixy` has no `#[ignore]` (fix R2-1) and passes, f32 and f64: F4 closed |
| D4.12 | yes | `triangle_mirror` |
| D4.13 | yes | `polygon_invariants` |
| D4.14 | yes | `composite_properties` |
| D4.15 | yes | `thin_wall_properties` |
| D4.16 | yes | `channel_and_tee_are_rectangle_sums` |
| D4.17 | yes | `box_corner_at_origin` |
| D4.18 | yes | `warping_constants_scale_by_64` (IShape, Channel, ZShape; Angle has no warping constant) |
| D5.1 | yes | `grep -o 'rm_sections_[a-z0-9_]*(' capi/include/ricemath_sections.h \| sort -u \| wc -l` gives 68 |
| D5.2 | yes | the C tests name all four variants (name scan of `capi/tests`) |
| D5.3 | yes | (recheck 5) `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-sections-capi --test replay`: 3 passed (sections f64, sections f32, torsion/plastic). Historical C99 smoke result below is not a fresh run. |
| D5.4 | yes | (recheck 5) Release wasm builds offline. `node wasm/tests/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm`: 3 exports, 18 declarations, 95 members match. `cargo test --offline --locked -j 2 -p ricemath-sections-wasm --lib`: 11 passed, including each_function_matches_the_core_bits. |
| D5.5 | yes | (recheck 5) The wasm library error tests pass; Node replay reports 29 wrapper checks and 70 formed-reference rows in both precisions. Type declaration names match in the Node check; no fresh tsc run is claimed. |
| D5.6 | yes | (recheck 5) `node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_sections_wasm.wasm < target/sverif/fixture_results.tsv`: 1338 fixture rows with equal bits (669 f64, 669 f32), 29 wrapper checks. Native reference rows are generated by the wasm fixture_results example. |
| D5.7 | yes | name scan of `go/*_test.go`: all 32 functions and four errors appear |
| D5.8 | yes | (recheck 5) `GOCACHE="$PWD/target/gocache" GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath CGO_ENABLED=1 nice -n 10 go -C go test -tags ricemath_capi -race -count=1 ./...`: pure Go and cgo pass (4.645 s and 1.242 s). Pure Go supports float32; current docs describe caller-type arithmetic and float64 transcendental evaluation. |
| D5.9 | yes | (recheck 5) The tagged cgo race run in D5.8 passes, including TestZeroAreaAndOutOfRange. spec/batch.md still describes the batch surface. The binding error portion of F2 stays closed. |
| D5.10 | yes | name scan of `python/tests`: 32 functions, four errors |
| D5.11 | yes | (recheck 5) The release-built pyo3 module is staged with the Python package under target/sverif/python. Existing test_open_shapes.py, test_basic_shapes.py and Python test_replay.py give 132 passed; the six open-shape fixture comparisons are included. F2 stays closed. |
| D5.12 | yes | (recheck 5) ctypes test_package.py and test_replay.py: 13 passed, including stub/package checks. Release-built pyo3 test_open_shapes.py, test_basic_shapes.py and test_replay.py: 132 passed, including native stub and fixture checks. C, wasm and Go current replays are in D5.3, D5.6 and D5.8. No full gate result is claimed. |
| D5.13 | yes | (recheck 5) Direct document comparison confirms ZShape::warping_constant, Channel::warping_constant and IShape::warping_constant in docs/c-api.md:2191, docs/python.md:151, docs/go.md:63 and docs/wasm.md:206. The language gap lists in docs/c-api.md, go/README.md, python/README.md and wasm/js/README.md also name analytical shear centres and CircularSector::annular. Some rounded/filleted binding forms now exist; the historical claim that all such forms are absent is superseded. F8 stays closed. |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py` prints nothing and exits 0; the gate runs `tests/fn_docs.rs` |
| D6.2 | yes | (recheck 2) `grep -ciE unit src/*.rs`: every module with a public shape or function states the unit (e.g. `src/lib.rs` 5, `src/basic.rs` 8, `src/torsion.rs` 12, `src/section.rs` 7); `src/float.rs`, `src/input.rs` and `src/rects.rs` have no length item (0 is correct) |
| D6.3 | yes | (recheck 2) `grep -c '# Errors'` gives 1 or more in each module with a public constructor or function (`src/torsion.rs` 7 for 7 functions, `src/basic.rs` 3, `src/polygon.rs` 1); the gate step "public functions have Usage, Examples, See also and Result Errors rustdoc sections" passes |
| D6.4 | yes | (recheck 2) `grep -n locator spec/*.yaml`: 30 lines, all `locator: "missing"` (none written without a read); `grep -lE 'read: ?(direct\|via\|none)' src/*.rs` gives 12 files (e.g. `src/basic.rs:6` `read: none`) |
| D6.5 | no | (recheck 5) Frozen dod.md D6.5 requires closed forms with published f64 coefficients to evaluate in f64 and round once. `src/basic.rs:124` explicitly says a closed form computes in caller type T, and `Rectangle::section` at lines 125-146 multiplies and divides T values. `src/section.rs:133-135` states the same policy. Documentation of this different policy does not satisfy the fixed criterion. F6 reopened, grade C; D6.6 examples remain independently testable. |
| D6.6 | yes | (recheck 5) `nice -n 10 cargo test --offline --locked -j 2 --doc`: 142 passed, 0 failed. `Float`, `Error`, `Section`, `Plastic` and `Shape` examples run. This closes the examples part of F6 but does not satisfy D6.5. |
| D6.7 | yes | (recheck 2) `README.md:30-31` and `src/lib.rs:37-38` "geometry only ... not a design"; `README.md:126` and PLAN.md:75 (S11) call `torsion_thin_wall_open_approx` an approximation and `torsion_thin_wall_closed` the Bredt thin-wall formula |
| D6.8 | yes | (recheck 2) `src/section.rs:64-71` (`zx_*`, `zy_*`: "elastic section modulus") and `src/section.rs:72-76` (`zpx`, `zpy`: "plastic section modulus ... equal-area axis") |
| D6.9 | yes | (recheck R2) the statement asks that the outdated PLAN.md statements be listed as doc findings only, and they are: PLAN.md:43-46 and :54-55 (no fillet, rounded corner or warping constant in 0.1) against `pub fn warping_constant` at `src/i_shape.rs:90`, `src/channel_tee.rs:196`, `src/angle_z.rs:410` and the tests `tests/i_fillet.rs`, `tests/rounded_tube.rs`, `tests/annular_sector.rs`; CHANGELOG.md:6 names the warping constant as added after 0.1 (F5 closed). PLAN.md is not changed |
| D7.1 | yes | (recheck 5) `python3 -I tools/check_fixtures.py`: 8 files match tests/fixtures/MANIFEST. Fresh-point regeneration produces identical bytes, SHA256 6b78ec737768f91b653a3bbd0e14dc9c2f9332405026646b5b8729b86c53d41e. |
| D7.2 | yes | the fresh-point script imports only `tools/oracle` and mpmath; no crate call |
| D7.3 | yes | (FIX-R3-2) `grep -nE '1e-(3\|4\|5\|6\|9\|10\|12)' tests/doc_examples.rs tests/sverif.rs`: every hit is an input value with a comment that says so, or a tolerance with a comment that gives its reason. `tests/doc_examples.rs:8-11` now use 8 eps and 16 eps of the field scale. The `*_block_1` tests keep the 1e-12 of their docs/guide block (`guide_rust_blocks_match_their_executable_tests` requires an identical copy, and docs/guide is not a file of this row), with a reason comment, and `guide_block_bounds_in_eps` checks the same values within 4, 8 and 16 eps. The `RegularPolygon` closed-box limits of `regular_polygon_closed_box_continues_the_loop` are now the polygon-to-circle model error (1 - cos(pi/n) for a box side, pi x^2/6 with x = 2 pi/n for the area) plus 64 eps, and its 1e-15 checks are 8 eps of the scale. `tests/properties.rs:361` (1e-4) has a reason. Finding F7 closed |
| D7.4 | yes | `grep -rn '#\[ignore\]\|t.Skip\|pytest.mark.skip' tests go python` prints nothing; (recheck R2) `tests/sverif.rs` has no `#[ignore]` left |
| D7.5 | yes | (recheck 5) Read all 30 spec YAML files: status implemented in each, all 33 distinct spec/test path pairs exist. Fresh-point and shape regression tests pass with item calls through module paths or root exports. |
| D7.6 | yes | (recheck 5) Read tests/data/*.tsv headers: all six historically named files still name tools/oracle generators; four additional data headers do too. No fixture or test-data value is hand-edited in this recheck. |
| D7.7 | SKIPPED | (recheck 5) `docs/sources/sverif-mutants/mutants.out/outcomes.json` is absent in this checkout. `cargo mutants --version` reports 27.1.0; a fresh long mutation run is outside this session. The three named regression tests are rerun, but passing them cannot establish mutant catches or the claimed 36 equivalences. The historical counts and analysis below are unconfirmed here. F3 remains open, grade B. |
| D7.8 | SKIPPED | (recheck 5) The session explicitly forbids running the full gate. Focused checks are recorded in the current assessment; no current GATE GREEN result is claimed. Factory merge validation must run tools/gate.sh and check exit 0 and final line GATE GREEN. |

Other checks. Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing. Unsafe under `src/simd/`:
allowed by `AGENTS.md:50` ("only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with
`// SAFETY:`") and `src/lib.rs:53`; not a finding. API list: `cargo public-api` is not installed; the
`pub use` lines of `src/lib.rs` were used (D1.1, D1.2). Coverage: `cargo llvm-cov` is installed but was not
run (it is not correctness evidence). Upstream (route X): SKIPPED: the PROVENANCE.md upstream is a textbook
and two oracle tools; no upstream module to call (`upstream none` in the tsv header).

## Findings

- F1 (D3.8, grade C): closed in recheck 1. Input `RegularPolygon::new(u32::MAX, 1.0_f64)` then `.section()`.
  Expected: an answer with no hang (PLAN.md I4 as quoted in dod.md D3.8). Evidence: SVERIF-FIX-1 uses the
  closed-form box above 4096 sides (`src/straight.rs`, `closed_box`); the test
  `regular_polygon_max_sides_answers_in_5_s` has no `#[ignore]` and passes in `cargo test --offline --test sverif`.
- F2 (D1.15, D5.9, D5.11, grade B): closed in recheck 1. Evidence: `spec/batch.md` names the three batch
  functions; `go/cgo/sectionscgo_test.go:270` `TestZeroAreaAndOutOfRange`; `python/pyo3/tests/test_open_shapes.py`
  calls the six shapes and compares them with the fixture. The gate runs the Go and pyo3 tests.
- F3 (grade B): closed by R3-3 (D7.7 for all modules, see the D7.7 row). Earlier text: The SKIPPED statements of the table: D1.8, D2.4 (route X), D2.7 (route S),
  D2.11, D2.12, D2.14, D5.3-D5.6, D5.8, D5.12, D5.13, D6.2-D6.9, D7.3, D7.5-D7.7. SVERIF-FIX-3 closed
  the D3 and D4 parts. Recheck 1: mpmath 1.3.0 imports with `python3 -I`. D1.16 (no in recheck 1, F5; yes after fix R2-4), D1.17 and D7.1 (now yes) were
  checked again by reading and by command; the rest was not: route X has no upstream module (`upstream none`); the other statements need new tests
  (compile_fail, far-from-origin and random moment sets, binding replays, per-item doc reads, tolerance scan,
  `cargo mutants`), which this row may not write beyond `tests/sverif.rs` in its time limit. They go to the
  follow-up rows. Recheck 2: D5.3-D5.6, D5.8, D5.12, D6.2-D6.4, D6.7, D6.8, D7.5 and D7.6 are now yes;
  D5.13, D6.5, D6.6, D6.9 and D7.3 are now no (F5-F8); D7.7 is yes for `src/polygon.rs` only, the other
  modules of `cargo mutants` stay open. Still SKIPPED: D1.8, D2.4, D2.7, D2.11, D2.12, D2.14.
  Recheck R2: D1.8, D2.4 (route X), D2.7, D2.11, D2.12 are yes (see the table). Still open: D2.14 (annular
  sector, rounded box, filleted I, Z/Angle shear centre) and D7.7 (`src/polygon.rs` only). Nothing is SKIPPED.
- F4 (D4.11, grade C): closed in recheck R2. Input `HollowRectangle::new(2.0, 3.0, 0.2)`, `IShape::new(0.3,
  0.2, 0.02, 0.15, 0.015, 0.01)`, `IShape::symmetric(0.3, 0.2, 0.02, 0.01)`, f32 and f64. Expected: ixy = 0
  exactly. Evidence: fix R2-1 removed the `#[ignore]` of `symmetric_shapes_have_exact_zero_ixy`; it passes in
  `cargo test --offline --test sverif` (`46 passed; 0 failed; 0 ignored`). Recheck 1 had ixy = -6.2e-32,
  -2.3e-36, -1.5e-36 (output below).
- F5 (D1.16, grade B): closed in fix R2-4, found in recheck 1. Evidence: CHANGELOG.md:6 names the three
  functions under Unreleased as added after 0.1 (the thin-wall midline model); `src/` is not changed.
  Original finding: `warping_constant` is public on `ZShape`
  (`src/angle_z.rs:410`), the channel (`src/channel_tee.rs:196`) and `IShape` (`src/i_shape.rs:90`), but
  PLAN.md:45-46 and :54 say 0.1 has no warping constant, and CHANGELOG.md does not name it. The code is not
  changed in this row.

- F6 (D6.5, D6.6, grade C): closed in fix R3-1 (evidence in rows D6.5 and D6.6), found in recheck 2. Doc finding: no item doc states the f32 rule of D45
  (grep of `src/*.rs` for "round once", "in f64 and", "caller type" prints nothing); `Float`, `Error`,
  `Section`, `Plastic` and `Shape` have no `# Examples` section of their own. Expected: dod.md D6.5, D6.6.
- F7 (D7.3, grade C): closed by FIX-R3-2 (see the D7.3 row). Found in recheck 2. Ad-hoc absolute test tolerances not from a fixture header or
  the route P eps factors 4, 8, 16, 64: `tests/doc_examples.rs:8-11` and `:76-143` (1e-12, 1e-9),
  `tests/sverif.rs:280` (1e-6) and `:284` (1e-5). Expected: dod.md D7.3.
- F8 (D5.13, grade C): closed in fix R3-1 (evidence in row D5.13), found in recheck 2. `warping_constant` is public in Rust (F5 places) but no binding
  (C header, wasm d.ts, Go, Python ctypes, pyo3) has it, and `docs/c-api.md`, `docs/python.md`, `docs/go.md`,
  `docs/wasm.md` do not list the gap. Expected: dod.md D5.13.

Ignored-test run of recheck 1 (`cargo test --offline --test sverif -- --ignored`):

```
---- symmetric_shapes_have_exact_zero_ixy stdout ----
hollow_rectangle: ixy -6.162975822039155e-32 is not exactly 0
i_shape: ixy -2.256949153578792e-36 is not exactly 0
i_shape_symmetric: ixy -1.504632769052528e-36 is not exactly 0
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 41 filtered out; finished in 0.00s
```

Missing tools: `cargo public-api` (not installed). Recheck 1 grade: C 2026-12-07 c4ea6be4a489. Open after
recheck R2: F3 (B), F6 (C), F7 (C), F8 (C); follow-up rows in docs/sverif/followups.md.

Recheck at base c675ebee94e4 (all four R2 fix rows merged): `cargo test --offline --test sverif` gives
`46 passed; 0 failed; 0 ignored`; the F6 grep of `src/*.rs` still prints nothing and `grep -li warping`
of the four binding documents still prints nothing, so F6, F7 and F8 stay open at grade C.

Fix R3-1 (SECTIONS-SVERIF-FIX-R3-1-F32-RULE-EXAMPLES-BINDING-GAP, base 53238220): rustdoc lines and the four
binding documents only (only `///` and `//!` lines change in `src/`; `capi/`, `wasm/`, `go/`, `python/` are
not changed). D5.13, D6.5 and D6.6 are yes; F6 and F8 are closed. Open: F3 (B), F7 (C). Note for the owner:
D45 says closed forms compute in f64 and round once, but the code computes them in the caller's type `T`;
the docs state what the code does.

SVERIF: C 2026-12-08 c675ebee94e4

Fix R3-2 (tests only, no change to `src/`): D7.3 yes, F7 closed; D2.14 yes
(`spec_formula_points_agree_with_route_o` and `warping_and_shear_centre_agree_with_spec_formulas`).
`python3 -I tools/sverif/fresh_points.py --date 2026-12-08` writes 15 new rows (`spec_rows`: 3 each for
annular sector, rounded hollow rectangle, filleted I, ZShape and Angle shear centre); two runs give the
same bytes. `cargo test --offline --test doc_examples --test sverif`: 11 and 47 passed. Ignored tests it
turns on: none.

Recheck 3 findings (2026-12-15):

- F1, F2, F4: stay closed; their tests are in the passing `sverif` run, and `grep -c batch_kernel spec/batch.md`
  gives 4.
- F3: closed (D1.8, D2.x and D7.7 rows; D7.7 keeps one SKIPPED rerun, see its row).
- F5: its warping and batch parts stay closed (`CHANGELOG.md:30-31`).
- F6: closed. The 111 doctests pass and the D45 lines are in `src/`. Note for the owner, unchanged: D45 as
  written says closed forms compute in f64; the code computes in `T`, and the docs and CHANGELOG say so.
- F7: closed. Each hit of the D7.3 grep is an input or has a reason comment.
- F8: closed (D5.13 row).
- F9 (D1.16, grade B): open. `CircularSector::annular`, `HollowRectangle::rounded` and
  `IShape::symmetric_filleted` are beyond 0.1, are named in no CHANGELOG entry and are not in PLAN.md as
  added. Expected: dod.md D1.16. A doc finding, so no ignored test. The code is not changed.

Still not checkable: D2.4 route X against an upstream module is SKIPPED (the upstream is a textbook and two
oracle tools; there is no module to call). The numpy route X check of D2.4 passes.

SVERIF: B 2026-12-15 5925ccea

## Open-findings repair

F9 is repaired by the release-note correction in
`CHANGELOG.d/sverif-fix-open-findings.md` and its runtime regression test
`tests/sverif_followups.rs::release_notes_name_the_beyond_01_constructors`.
Both new documentation tests failed before the repair. The numerical code and
PLAN.md are unchanged. No ignored test remains in `tests/sverif.rs`.

`followups.md` now records proof for F1-F9 and explicitly retains the upstream
comparison and mutation-confirmation limits (D2.4 and D7.7). Their older SKIPPED
statements must not be read as proof of completion. No source was fetched and no
mutation test was run. The grade above is the historical recheck 3 result; this
repair assigns no grade. The next independent check owns the new assessment.

Focused repair validation: `cargo test --offline --locked -j 2 --test
sverif_followups --test sverif --test doc_examples` passes (2, 51 and 90 tests,
respectively; no ignored tests). `cargo test --offline --locked -j 2 --doc`
passes all 142 examples. Clippy with warnings denied passes for
`--test sverif_followups`. A separate rustc test build with an empty
`CARGO_MANIFEST_DIR` passes both new tests and prints one missing-folder line per
test, confirming the package fallback without repository documentation.
`tools/bibliography.py --check`, `tools/parts.py --check` and
`tools/check_fixtures.py` pass. The full gate is reserved for the factory.

## Current independent assessment

Recheck 5, 2027-01-01, assessed base
`e9bffee8e6590c68bfc78800c10968821ae370eb`. This checkout already contains the
repair dependency. No implementation is changed. Earlier grades, closure claims,
and command counts above describe historical runs, not this recheck.
The frozen definitions in `dod.md` are unchanged.

| Finding | Current status | Grade | Statements | Independent evidence or limit |
|---|---|---|---|---|
| F1 | closed | C | D3.8 | `regular_polygon_max_sides_answers_in_5_s` in the focused sverif run; no ignored test. |
| F2 | closed | B | D1.15, D5.9, D5.11 | `spec/batch.md` describes the batch surface; binding checks are recorded below. |
| F3 | open | B | D7.7 | Mutation outcomes are absent; ordinary tests do not confirm the reported mutant catches. Historical missing numerical checks have focused tests and oracle replay below. |
| F4 | closed | C | D4.11 | `symmetric_shapes_have_exact_zero_ixy` in the focused sverif run checks exact zero for both float types. |
| F5 | closed | B | D1.16 | Joined release notes name warping and batch additions; the release-note regression also confirms the repaired constructors. |
| F6 | open | C | D6.5 | `dod.md:108` requires f64 evaluation then rounding; `src/basic.rs:124-146` and `src/section.rs:133-135` state and implement evaluation in T. Passing examples close D6.6 only. |
| F7 | closed | C | D7.3 | Focused doc_examples and sverif tests retain the fixture and eps checks; explanatory tolerance comments remain in their sources. |
| F8 | closed | C | D5.13 | Binding-gap documents name analytical warping and other remaining omissions; some rounded and filleted forms now exist. Current document comparison is in D5.13. |
| F9 | closed | B | D1.16 | `release_notes_name_the_beyond_01_constructors` independently replays the repair against joined CHANGELOG.md. |

D2.4 has two distinct checks. The required numpy polygon route X is executable
without another section-property library. The optional upstream-module comparison
remains a **limit (grade B)**: no authorized module is supplied, and reading or
running another section-property library is prohibited by AGENTS.md 1.2.
This is not evidence against the numpy route X result.
The unavailable API inventory and unrun coverage remain disclosed observations;
neither substitutes for numerical correctness or changes a fixed criterion.
D7.8 is pending factory validation, not a passing result from this session.

Historical mutation evidence (not independently confirmed in this checkout):

(recheck 3) `jq` over `docs/sources/sverif-mutants/mutants.out/outcomes.json` lists 45 `MissedMutant`, as below; the three tests named below pass. 9 of the 45 are caught by those tests (`batch.rs:118`, `plastic.rs:81`, seven in `closed_box`) and 36 are equivalent. `straight.rs:387` `<` to `<=`, not named below, is equivalent by reason (a). A rerun of cargo mutants to confirm the 9 catches was not permitted in this run: SKIPPED, the catch claim rests on R3-3 and on reading the tests. (recheck 2) scoped run, not the whole crate: `cargo mutants --list` gives 2786 mutants (too long for one row); `cargo mutants --file src/polygon.rs --timeout 120 -- --test polygon` gives `141 mutants tested in 7m: 5 missed, 118 caught, 18 unviable`. The 5 missed are equivalent: `src/polygon.rs:80,83,86,89` `<`/`>` to `<=`/`>=` in the min/max box update (equal value, same result) and `:102` `a < 0` to `a <= 0` (`a == 0` returned at `:99`). (R3-3) the other modules of src/ except src/simd/: one keeper run, `cargo mutants --package=ricemath-sections --file=src/<module>.rs ... --timeout=120` for every file of src/ and src/batch/ but polygon.rs and simd/ (no test filter: the keeper accepts none, so the whole test set runs), output `docs/sources/sverif-mutants/mutants.out/outcomes.json`. Count line: `2537 mutants tested: 45 missed, 2121 caught, 367 unviable, 4 timeouts`. Per module (caught/missed/unviable/timeout): angle_z 64/0/23/0, basic 87/0/26/0, batch 26/1/7/0, batch/kernel 117/5/12/0, channel_tee 76/0/15/0, circular 213/3/35/0, composite 113/5/10/0, float 3/0/0/0, hollow_box_ellipse 262/0/41/0, i_shape 230/1/43/0, input 19/0/2/0, plastic 129/7/16/3, rects 147/3/22/0, section 24/1/12/0, segment 167/0/23/0, straight 246/18/43/1, torsion 120/1/25/0, transform 78/0/12/0. The 4 timeouts are caught by the hang: `plastic.rs:158` (`&&` to `||`, `<` to `<=` twice: the bisection never ends) and `straight.rs:338` (`<=` to `>`: `vertex_box` loops 2^32 times). New tests, each catches the named mutants: `regular_polygon_closed_box_matches_vertex_loop_for_each_residue` (`straight.rs:404-407`, the `closed_box` `%`, `+`, `-`, `*` and the two deleted arms), `polygon_batch_counts_vertices_per_polygon` (`batch.rs:118` `/` to `*`), `polygon_plastic_halved_subnormal_area_is_zero` (`plastic.rs:81` `/` to `*`: a doubled area of 5e-324 halves to 0). Equivalent, by reason. (a) A min or max update with `<`/`>` to `<=`/`>=` stores an equal value: `rects.rs:57,60`, `plastic.rs:149,152`, `straight.rs:385,386,388`, `batch/kernel.rs:30-33`, `composite.rs:242-245` (`cover`). (b) A guard at the equal point gives the same value: `section.rs:182` (`i2` 0 either way), `circular.rs:204` (`sin(pi/2)` is exactly 1, so `r sin a` is `r`), `circular.rs:251` (`y_min` 0 either way), `straight.rs:115,116` and `:227,:228` (`a`=0, `b`=`a`, `b2`=`b1` give the same x0 and x_max), `plastic.rs:86` (`a2 == 0` was returned at :81 before), `plastic.rs:120,126` (an edge on the cut adds nothing, and `xa + (xa - xb) 1` is `xa`), `circular.rs:16` (at x = 1 the series and the difference agree to 1 ulp). (c) `composite.rs:170`: weight 0 is refused at :139, so `> 0` and `>= 0` agree. (d) `straight.rs:380` (three: `phi` `-` to `+` before `pi/n` and `+` to `-` before `2 pi k/n`): the first shifts the vertex set by one step 2 pi/n (same set), the second reflects it about the y axis (the box is symmetric in x); `straight.rs:387` `<` to `==`: vertex 0 is the lowest, so `y_min` never needs an update. (e) `batch/kernel.rs:41` `< 0` to `<= 0`: area sum 0 is `ZeroArea` after the scale. (f) `torsion.rs:205` `*` to `/` in the series limit: it moves the stop limit by 1% of 2^-60 lambda5, below 1 ulp of the sum. (g) `i_shape.rs:518` `top_width > bottom_width` to `>=`: at equal widths both branches give the same width. (h) `rects.rs:128` `cut > v` to `>=`: an equal value goes before or after an equal cut, and the sorted array is the same. D7.7 yes; F3 closed

### Focused validation evidence

All commands run from the checkout root with offline cargo and two build jobs.
The two new recheck tests failed before the report update; they now pass.
No numerical implementation or generator formula changed.

| Command or comparison | Current result | Statements or findings |
|---|---|---|
| `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test sverif_followups --test doc_examples --test fn_docs` | 53, 2, 90 and 1 passed respectively; no ignored tests. The new tests finish within a second. | F1, F4, F7, F9; D1.8, D2.1-D2.14, D3, D4, D6.1, D6.6 |
| `nice -n 10 cargo test --offline --locked -j 2 --doc` | 142 passed. | D6.6; F6 examples only |
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-sections-capi --test replay` | 3 passed. | D5.3 |
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-sections-wasm --lib` | 11 passed. | D5.4-D5.5 |
| `python3 -I tools/sverif/fresh_points.py --date 2026-12-08` with SHA256 comparison before/after | 336 rows; unchanged bytes. Route S: 8 rectangle rows, 17 digits. Route X: 6 polygon rows, maximum 2.2e-15 relative. | D2.4, D2.7, D2.11-D2.12, D2.14; historical numerical deferrals of F3 |
| Release wasm build, then Node `check-types.mjs` and `replay.mjs` as named in D5.4-D5.6 | Types match; 1338 equal-bit fixture rows, 29 wrapper checks, 70 formed-reference rows. | D5.4-D5.6 |
| `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" RICEMATH_SECTIONS_RESULTS="$PWD/target/sverif/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests/test_package.py python/tests/test_replay.py` | 13 passed. | D5.12 ctypes replay and stub/package checks |
| `GOCACHE="$PWD/target/gocache" GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath CGO_ENABLED=1 nice -n 10 go -C go test -tags ricemath_capi -race -count=1 ./...` | Pure Go and cgo pass, including TestZeroAreaAndOutOfRange (4.645 s and 1.242 s). | F2 errors; D5.8-D5.9 |
| `nice -n 10 cargo build --offline --locked -j 2 --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --release`, followed by the staged-package command below | Build passes; 132 tests pass in 0.41 s. | F2 six open shapes; D5.11-D5.12 |
| `nice -n 10 cargo fmt --all -- --check`; `python3 -I tools/parts.py --check`; `python3 -I tools/bibliography.py --check`; `python3 -I tools/check_fixtures.py` | All pass; 6 joined files current, bibliography valid, 8 fixture files match. | Formatting and applicable document/fixture gate steps |
| Read spec/batch.md, current binding-gap documents, tolerance comments in tests/doc_examples.rs and tests/sverif.rs, and joined CHANGELOG.md | Batch spec present; analytical warping and remaining language gaps listed; tolerance reasons retained; warping, batch and three repaired constructors named in release notes. | F2 spec, F5, F7, F8, F9; D6.2-D6.9 document checks retain their historical evidence except D6.5, which is no |
| `cargo public-api --version`; mutation artifact existence check | public-api unavailable; historical mutation artifact absent. No coverage or mutation run claimed. | Disclosed limits; D7.7 |
| `cargo tree --offline --locked -p ricemath-sections -e normal` | libm and the owner-approved num_core exception; see D1.19. | D1.19 |
| `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif --test sverif_followups -- -D warnings` | Passed. | Changed Rust tests |


For the pyo3 replay, copy the Python package to
`target/sverif/python/pyrmathsections` and the release-built extension there
using Python's `EXT_SUFFIX`; no source package is changed. Then run:

```sh
PYTHONPATH=target/sverif/python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so" \
  RICEMATH_SECTIONS_RESULTS="$PWD/target/sverif/fixture_results.tsv" \
  python3 -m pytest -q -p no:cacheprovider \
    python/pyo3/tests/test_open_shapes.py \
    python/pyo3/tests/test_basic_shapes.py python/tests/test_replay.py
```

The `mw-test` wrapper was tried first. It injected `--collect-only` into cargo,
which Rust rejects. The explicit focused cargo commands above then ran the tests;
this wrapper failure is not recorded as a test pass.

The lowest open finding is F6, grade C; F3 and the upstream comparison limit are
B. Therefore the current grade is C even though the repair tests pass.

SVERIF: C 2027-01-01 e9bffee8e6590c68bfc78800c10968821ae370eb
