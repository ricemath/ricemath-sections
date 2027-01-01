I will read the independent verification findings and trace each open item to its evidence.
I will repair findings that can be closed offline and document specific reasons for the rest.
I will run focused tests and generator checks; the factory owns the full gate run.
Read all current finding statuses: F9 is open; route-X upstream comparison and the mutation confirmation rerun remain deferred. No ignored sverif test remains. I will add runtime-only documentation regression tests before the repair.
Added two regression tests that skip explicitly only when docs/sverif is absent from the packaged crate. The mw-test wrapper passes unsupported Python options to cargo, so I am using focused cargo test commands directly.
Both new tests failed before repair, identifying the missing release correction and missing finding records. Added the generated changelog part and F1-F9 repair evidence, retained explicit upstream/mutation limits, and started the focused sverif and doc-example suites.
The first documentation suite run found the generated bibliography page absent. Regenerated it with tools/bibliography.py --write; bibliography and parts checks pass. Rerunning focused suites and checking generated files without changing numerical code.
Focused suites pass: sverif 51, doc_examples 90, new follow-up regressions 2; clippy passes. Compiled and ran the new tests with an empty package manifest directory: both print the required missing-folder line and pass. Generator checks pass except notebook initially lacked PYTHONPATH; building the C dependency for its correctly configured rerun.
