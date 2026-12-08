KEY_TAIL: SVERIF-FIX-R2-1-SYMMETRIC-EXACT-ZERO-IXY
TITLE: Exact zero ixy for HollowRectangle and IShape
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D4.11). HollowRectangle::new(2.0, 3.0, 0.2), IShape::new(0.3, 0.2, 0.02, 0.15, 0.015, 0.01) and IShape::symmetric(0.3, 0.2, 0.02, 0.01) in f64 give ixy -6.2e-32, -2.3e-36, -1.5e-36, not exactly 0, although the shapes are symmetric about an axis. Set ixy to exact zero for shapes with an axis of symmetry (no rounding residue from the composition of parts). Turn on the ignored test symmetric_shapes_have_exact_zero_ixy of tests/sverif.rs.
Files it may change: src/hollow_box_ellipse.rs, src/i_shape.rs, spec/hollow_rectangle.yaml, spec/i_shape.yaml, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the three shapes of F4 in f64 and f32, when section() runs, then ixy is exactly 0.
2. Given the test symmetric_shapes_have_exact_zero_ixy without its ignore line, when `cargo test --offline --test sverif` runs, then it passes.
3. Given tests/fixtures/sections.tsv, when the hollow_rectangle and i_shape rows replay, then every row agrees within the fixture checks.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-SKIPPED-STATEMENTS
TITLE: Tests for the core dod.md statements still skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, core part: D1.8 (compile_fail impl of Float), D2.7 (route S with mpmath.nsum for the torsion series), D2.11 (far-from-origin points), D2.12 (random moment sets for shift, rotate, principal), D2.14 (beyond-0.1 methods). Add the tests and the fresh points, and update the statement table of docs/sverif/report.md.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a type outside the crate, when it implements Float in a compile_fail doc test, then the doc test fails to compile.
2. Given fresh points far from the origin and random moment sets from tools/sverif/fresh_points.py, when `cargo test --offline --test sverif` runs, then each agrees with route O within the fixture checks.
3. Given the torsion series, when route S (mpmath.nsum) and route O are compared in tools/sverif/fresh_points.py, then they agree to the tsv digits.
4. Given docs/sverif/report.md, when it is read, then D1.8, D2.7, D2.11, D2.12 and D2.14 show yes or no with the test name or the command.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-DOC-AND-TEST-CHECKS
TITLE: Check the binding replays, item docs and test quality
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, binding and quality part: D5.3-D5.6 (C and Node replays), D5.8 (Go run), D5.12, D5.13 (binding runs), D6.2-D6.9 (per-item docs), D7.3 (test tolerances), D7.5-D7.7 (cargo mutants). Run each check, record the command and its output, and open a finding for each failure. D2.4 route X stays SKIPPED while no upstream module exists.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C, Node, Go and Python bindings, when their replays run, then docs/sverif/report.md records the command and the result for D5.3-D5.6, D5.8, D5.12 and D5.13.
2. Given each public item, when its doc comment is read, then D6.2-D6.9 show yes or no with the file and line.
3. Given the test tolerances and `cargo mutants`, when they are checked, then D7.3 and D7.5-D7.7 show yes or no with the command and its output.

KEY_TAIL: SVERIF-FIX-R2-4-NAME-WARPING-CONSTANT
TITLE: Name the warping constant in the changelog
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 (D1.16). warping_constant is public on ZShape (src/angle_z.rs), the channel (src/channel_tee.rs) and IShape (src/i_shape.rs), but PLAN.md says 0.1 has no warping constant and CHANGELOG.md does not name it. Name the three functions in CHANGELOG.md under Unreleased as added after 0.1 (the thin-wall midline model), and set D1.16 to yes in the statement table of docs/sverif/report.md with the line numbers. No test is turned on.
Files it may change: CHANGELOG.md, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given CHANGELOG.md, when it is read, then the Unreleased part names warping_constant of ZShape, the channel and IShape as added after 0.1.
2. Given docs/sverif/report.md, when it is read, then D1.16 shows yes with the CHANGELOG.md line and F5 is marked closed.
3. Given the head, when src/ is compared with the base, then no line is changed.
