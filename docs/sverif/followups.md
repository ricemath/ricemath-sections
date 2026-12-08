KEY_TAIL: SVERIF-FIX-R3-1-F32-RULE-EXAMPLES-BINDING-GAP
TITLE: State the f32 rule, add item examples and list the binding warping gap
SIZE: m
DEPENDS_ON: none
TEXT: Findings F6 (D6.5, D6.6) and F8 (D5.13). No item doc states the f32 rule of owner decision D45 (closed forms with published f64 coefficients compute in f64 and round once; polygon, polygon_plastic, Composite, segment strips and the torsion series use the caller type). Float (src/float.rs), Error (src/input.rs), Section, Plastic and Shape (src/section.rs) have no `# Examples` section of their own. warping_constant (ZShape, the channel, IShape) is in no binding, and docs/c-api.md, docs/python.md, docs/go.md and docs/wasm.md do not list the gap. Add the rule to each function doc, one example that runs to each of those items, and one line to each binding document that names the three functions as not in the binding. Rustdoc comments and documents only: no code line and no binding function. Ignored tests it turns on: none.
Files it may change: src/*.rs (doc comments only), docs/c-api.md, docs/python.md, docs/go.md, docs/wasm.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function of src/, when its doc comment is read, then it says whether it computes in f64 and rounds once or computes in the caller type.
2. Given Float, Error, Section, Plastic and Shape, when `cargo test --doc --offline` runs, then each has one example of its own and it passes.
3. Given the four binding documents, when they are searched for `warping`, then each names the three warping_constant functions as not in the binding.
4. Given the head, when src/, capi/, wasm/, go/ and python/ are compared with the base, then only src/ lines that start with `///` or `//!` are changed.
5. Given docs/sverif/report.md, when it is read, then D5.13, D6.5 and D6.6 show yes with the evidence and F6 and F8 are marked closed.

KEY_TAIL: SVERIF-FIX-R3-2-TOLERANCES-AND-NEW-POINTS
TITLE: Eps-factor test tolerances and trial points beyond 0.1
SIZE: m
DEPENDS_ON: none
TEXT: Findings F7 (D7.3) and F3, D2.14 part. tests/doc_examples.rs:8-11 and :76-143 (1e-12, 1e-9) and the RegularPolygon closed-box check of tests/sverif.rs (1e-6, 1e-5) use absolute constants not from a fixture header or the route P eps factors 4, 8, 16, 64: write each as k eps times the scale of the field, or give the reason of a wider limit in a comment as tests/properties.rs:361 does. The fresh points have no rows for the annular sector, HollowRectangle::rounded, the filleted I and the ZShape and Angle shear centre: add 3 points each from the spec `formulas` in route O of tools/sverif/fresh_points.py and a test in tests/sverif.rs. Report a wrong value as a finding; do not fix src/. Ignored tests it turns on: none.
Files it may change: tests/doc_examples.rs, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/doc_examples.rs and tests/sverif.rs, when they are searched for `1e-(3|4|5|6|9|10|12)`, then each hit is an eps factor of route P or has a comment with its reason.
2. Given `python3 -I tools/sverif/fresh_points.py --date <date>`, when it runs twice, then the tsv has 3 new rows each for the four methods and the two runs give the same bytes.
3. Given the head, when `cargo test --offline --test doc_examples --test sverif` runs, then every test passes, and each new test runs in under 5 seconds.
4. Given docs/sverif/report.md, when it is read, then D7.3 shows yes and F7 is closed, and D2.14 shows yes or no with the test name.

KEY_TAIL: SVERIF-FIX-R3-3-MUTANTS-OTHER-MODULES
TITLE: Run cargo mutants on the other modules
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D7.7 part. `cargo mutants` ran for src/polygon.rs only. Run it scoped per module (`cargo mutants --file <module> --timeout 120 -- --test <test>`) for the other modules of src/ except src/simd/, record each count, and add tests in tests/sverif.rs for each missed mutant that is not equivalent. Name each equivalent mutant with its reason. Ignored tests it turns on: none.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each module of src/ except src/simd/, when its scoped `cargo mutants` run ends, then docs/sverif/report.md records the command and its count line.
2. Given each missed mutant, when it is read, then it is named as equivalent with its reason or a new test in tests/sverif.rs catches it.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test passes, and each new test runs in under 5 seconds.
4. Given docs/sverif/report.md, when it is read, then D7.7 shows yes and the F3 part is closed.
