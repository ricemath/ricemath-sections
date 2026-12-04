I will restore the release metadata and CI workflow within the requested paths.
I will add gate validation for blank owner fields and negative DOI tests.
I will preserve the existing citation text and reuse the gate setup script.
I will run focused prerequisite tests and the project gate before finishing.
The new tests failed as expected because the release metadata, CI workflow and validation step were missing; adding those now.
The 47 prerequisite tests pass, including both filled-DOI failures; the full gate has passed prerequisites and reached Rust checks. Added owner-field and malformed-metadata edge cases.
Rust clippy, fixture checks, specification checks and initial lint stages passed; the full gate continues with the existing language bindings.
