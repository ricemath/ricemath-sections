Implement the four MATLAB slice and buffer wrappers within the named paths.
Inspect the existing generator and gateway, then write shape tests before source changes.
Validate bit parity, argument errors, generator checks, and the declared project gate.
Existing slice implementation and shape tests are present; composite is the only skipped export. Checking inherited scope findings before changes.
Fixed the shape test entry point and added vector-shape, precision, and area-unit regressions first. Owner clarification is pending for composite scope.
Focused Octave suite passes: 30 tests in 0.275 seconds. Generator check and all three miss_hit tools pass; full gate is running.
The four requested wrappers pass both-precision tests. Only the composite/empty-skipped contradiction remains; no fifth API or reporting exclusion was added without the scope decision.
Recorded the unresolved composite scope choice in NEEDS_OWNER.json; recommend preserving the four-function scope and planner revision of the contradictory criterion.
