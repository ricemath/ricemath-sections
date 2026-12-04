Implement the Excel metadata, manifest, runtime registration and build within the named paths.
Read the repository plan and provenance first; preserve the existing architecture and dependencies.
Write the Node regression tests first, then verify focused tests and the full project gate.
Existing implementation and focused tests pass; added malformed-XML regressions before hardening manifest validation. The full gate is running; the earlier attempt reported XLL include-cleaner findings covered by the owner exception.
