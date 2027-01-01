# Independent verification follow-ups

Recheck 5, 2027-01-01, base `e9bffee8e6590c68bfc78800c10968821ae370eb`.
The current independent grade is C in `report.md`, determined by open F6.
No grade is assigned here independently of that report.
No implementation repair belongs to this verification task.

## Open work and limits

| Statement | Status | Grade | Required outcome and evidence |
|---|---|---|---|
| D6.5 | open | C | F6: reconcile the closed-form precision policy with the frozen criterion. `dod.md:108` requires f64 evaluation and one rounding; `src/basic.rs:124-146` and `src/section.rs:133-135` explicitly use caller type T. Changing wording to describe T did not satisfy that criterion. A repair needs owner-authorized scope and tests that distinguish the two evaluation policies. D6.6 examples pass separately. |
| D7.7 | open | B | F3: supply and independently check the historical mutation artifact, or run scoped mutation checks to confirm the nine claimed catches and review all surviving mutants. The named outcomes.json is absent from this checkout. Passing ordinary regressions proves their assertions, not mutation kills or equivalence of other mutants. |
| D2.4 | open | B | Limit: optional upstream-module comparison has no authorized module and AGENTS.md 1.2 prohibits reading or running another section-property library. This cannot be closed using that prohibited source. The required numpy polygon route X is checked separately and is not blocked by this limit. |
| D7.8 | open | pending | Factory must run tools/gate.sh, verify exit 0 and final line GATE GREEN. This session explicitly forbids a whole-gate run; focused checks are not GATE GREEN evidence. |
| API inventory | open | observation | cargo public-api is not installed; root exports are available for inspection. No tool-generated inventory is claimed. |
| Coverage | open | observation | No coverage run in this recheck. Factory owns coverage; it is not numerical correctness evidence. |

## Repair history with independent disposition

The word repaired in this table records the preceding repair task's claim.
The final column is the independent disposition; a repair claim does not close
F3 or F6. Tests read these records at runtime and retain the history.

| Finding | Repair history | Independent disposition and proof |
|---|---|---|
| F1 | repaired | Closed: regular_polygon_max_sides_answers_in_5_s passes. |
| F2 | repaired | Closed: spec/batch.md names the batch API; Go cgo error checks and pyo3 open-shape fixture checks are verified as recorded in report.md. |
| F3 | repaired | Reopened, B: missing-test repairs are retained, but D7.7 still lacks independent mutation evidence. |
| F4 | repaired | Closed: symmetric_shapes_have_exact_zero_ixy passes for f32 and f64. |
| F5 | repaired | Closed: joined release notes name warping and batch additions. |
| F6 | repaired | Reopened, C: D6.5 still contradicts the frozen f64 evaluation requirement; passing doctests address D6.6 only. |
| F7 | repaired | Closed: focused doc_examples and sverif tests pass with documented tolerances. |
| F8 | repaired | Closed: C, wasm, Go and Python documentation names analytical warping and the remaining language gaps; some rounded and filleted forms now exist. |
| F9 | repaired | Closed: release_notes_name_the_beyond_01_constructors passes against the joined release notes. |

The prior followups_record_repairs_and_deferred_checks regression preserves
this repair history and the D2.4/D7.7 deferrals. The current recheck tests under
tests/sverif/recheck.rs also require D6.5 to be no, D7.7 and D7.8 to be SKIPPED,
and the report's last-line grade to equal the lowest grade of its open findings.
