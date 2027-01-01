# Independent verification follow-ups

This is the repair record for the findings in `report.md`, including its historical
SKIPPED statements. No grade is assigned here; the next independent check assigns it.
Commands below run from the repository root. Historical evidence remains in the
report; a passing ordinary test does not establish a mutation result.

| Finding | Status | Proof or reason |
|---|---|---|
| F1 | repaired | `cargo test --offline --locked --test sverif regular_polygon_max_sides_answers_in_5_s`: the maximum side count answers; the test is no longer ignored. |
| F2 | repaired | `spec/batch.md` describes the batch API; `go/cgo/sectionscgo_test.go` (`TestZeroAreaAndOutOfRange`) and `python/pyo3/tests/test_open_shapes.py` supply the binding tests recorded in D5.9/D5.11. No binding code changed in this repair. |
| F3 | repaired | Historical missing-test findings have evidence in report rows D1.8, D2.4, D2.7, D2.11, D2.12, D2.14, D5.3-D5.6, D5.8, D5.12-D5.13, D6.2-D6.9 and D7.3-D7.7. `cargo test --offline --locked --test sverif --test doc_examples` replays the Rust checks. The upstream and mutation confirmation limits remain open below. |
| F4 | repaired | `cargo test --offline --locked --test sverif symmetric_shapes_have_exact_zero_ixy`: exact zero for symmetric shapes, f32 and f64; no ignore remains. |
| F5 | repaired | The Rust 0.1.0 entry of `CHANGELOG.md` names thin-wall shear centres, warping constants and batch functions. |
| F6 | repaired | `cargo test --offline --locked --doc` runs the public examples. The function docs state computation in the caller type; this is the implemented policy, not a claim of f64-only evaluation (report D6.5). |
| F7 | repaired | The reasons for tolerances are in `tests/doc_examples.rs` and `tests/sverif.rs`; `cargo test --offline --locked --test doc_examples --test sverif` checks them without widening any tolerance. |
| F8 | repaired | `docs/c-api.md`, `docs/wasm.md`, `docs/go.md` and `docs/python.md` list binding gaps; D5.13 records the original repair. This task changes no binding surface. |
| F9 | repaired | `CHANGELOG.d/sverif-fix-open-findings.md` corrects the Rust 0.1.0 release description for `CircularSector::annular`, `HollowRectangle::rounded`, `IShape::symmetric_filleted`. `tests/sverif_followups.rs::release_notes_name_the_beyond_01_constructors` fails before this correction and passes after `python3 -I tools/parts.py --write`. |

## Checks that remain open

| Statement | Status | Reason and what is necessary |
|---|---|---|
| D2.4 | open | The optional route X comparison with an upstream library module remains SKIPPED: no authorized upstream module is supplied in this checkout. Closing it requires an independent implementation with compatible licence and recorded provenance, provided in a later task. No source is fetched here. The separate numpy polygon-sum route X and mpmath route O already have evidence in the report and are replayed by `tools/sverif/fresh_points.py`. |
| D7.7 | open | Confirmation of the nine reported mutant catches remains SKIPPED. The existing outcomes and equivalence analysis are historical evidence; ordinary regression runs cannot prove a fresh mutation result. This task explicitly prohibits a mutation run. Closing it needs an authorized mutation rerun against the repaired code and recorded outcomes; no new claim is made here. |
| API inventory | open | `cargo public-api` was unavailable in the independent check. Root exports were read instead (D1.1/D1.2). A tool-generated public API inventory needs the tool in a later authorized check; it is not a numerical correctness claim. |
| Coverage | open | Coverage was deliberately not run in the independent check and is not correctness evidence. The factory owns coverage runs; this repair makes no coverage claim. |

The historical SKIPPED entries for D1.8, D2.7, D2.11, D2.12, D2.14 and
binding/documentation checks were superseded by the report's later rechecks; they
are not new requests to fetch sources or rerun mutations. There is no ignored test
in `tests/sverif.rs` to enable. The full gate remains a factory check and its result
must be recorded separately; this task does not claim `GATE GREEN` from focused tests.

`tests/sverif_followups.rs::followups_record_repairs_and_deferred_checks` checks
that the repair record retains F1-F9 and both deferred verification statements.
Both documentation tests read files at runtime from `CARGO_MANIFEST_DIR` and print
one skip line when `docs/sverif/` is absent from a packaged crate.
