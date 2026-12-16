Fix pass: the bloat check measured 480 added lines in src and tests; the limit is 400.
Plan: keep the public API and test coverage; shrink internals (enum, Force struct, duplicate loops) and test repetition.
Then run tests/fem.rs, doctests, clippy and the gate.
