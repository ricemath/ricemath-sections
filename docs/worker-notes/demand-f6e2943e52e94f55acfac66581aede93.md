I will read the independent verification findings and trace each open item to its evidence.
I will repair findings that can be closed offline and document specific reasons for the rest.
I will run focused tests and generator checks; the factory owns the full gate run.
Read all current finding statuses: F9 is open; route-X upstream comparison and the mutation confirmation rerun remain deferred. No ignored sverif test remains. I will add runtime-only documentation regression tests before the repair.
Added two regression tests that skip explicitly only when docs/sverif is absent from the packaged crate. The mw-test wrapper passes unsupported Python options to cargo, so I am using focused cargo test commands directly.
Both new tests failed before repair, identifying the missing release correction and missing finding records. Added the generated changelog part and F1-F9 repair evidence, retained explicit upstream/mutation limits, and started the focused sverif and doc-example suites.
