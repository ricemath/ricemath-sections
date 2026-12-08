KEY_TAIL: SVERIF-FIX-1-REGULAR-POLYGON-SIDES
TITLE: RegularPolygon: answer for very large side counts without a loop per side
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D3.8). RegularPolygon::section loops once per side (src/straight.rs:328), so u32::MAX sides gives no answer in 5 s. Use the closed forms of the regular polygon, or a documented limit with InvalidInput. Turn on the ignored test regular_polygon_max_sides_answers_in_5_s of tests/sverif.rs. Files: src/straight.rs, spec/regular_polygon.yaml, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given RegularPolygon::new(u32::MAX, 1.0) in f64, when section() runs, then it returns finite values or an error within 5 s.
2. Given the test regular_polygon_max_sides_answers_in_5_s without its ignore line, when `cargo test --offline --test sverif` runs, then it passes.
3. Given tests/fixtures/sections.tsv, when the regular_polygon rows replay, then every row agrees within the fixture checks.

KEY_TAIL: SVERIF-FIX-2-BINDING-AND-SPEC-TESTS
TITLE: Tests for the binding gaps and a spec file for the batch module
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D1.15, D5.9, D5.11). Add a spec file for polygon_batch, rectangle_batch and batch_kernel; add go/cgo tests that reach ZeroArea and OutOfRange; add pyo3 tests that call i_shape, i_shape_symmetric, channel, tee, angle_equal and z_shape. Files: spec/, go/cgo/sectionscgo_test.go, python/pyo3/tests/. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/, when it is listed, then one spec file names polygon_batch, rectangle_batch and batch_kernel.
2. Given go/cgo/sectionscgo_test.go, when `go test ./cgo` runs, then a test checks errors.Is for ErrZeroArea and for ErrOutOfRange.
3. Given python/pyo3/tests, when the tests run, then each of the six shapes is called once and compared with tests/fixtures/sections.tsv.

KEY_TAIL: SVERIF-FIX-3-SKIPPED-STATEMENTS
TITLE: Tests for the dod.md statements that SVERIF-2 skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3. Add tests in tests/sverif.rs for D3.1-D3.5, D3.9-D3.12, D3.14, D3.16, D3.19 (error paths and special values) and D4.1-D4.18 (properties), and update the table of docs/sverif/report.md. Files: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 19 constructors, when a length input is 0, negative, NaN or inf, then the test sees InvalidInput naming that input.
2. Given every public item, when called with NaN, inf, subnormal, MAX and -0.0 under catch_unwind, then no call panics.
3. Given the properties D4.1 to D4.18, when `cargo test --offline --test sverif` runs, then each has a passing test or an ignored test that names a new finding.
4. Given docs/sverif/report.md, when it is read, then each of these statements shows yes or no with its test name.
