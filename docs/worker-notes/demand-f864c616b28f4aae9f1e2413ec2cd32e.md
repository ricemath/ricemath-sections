Fix pass: the bloat check measured 480 added lines in src and tests; the limit is 400.
Plan: keep the public API and test coverage; shrink internals (enum, Force struct, duplicate loops) and test repetition.
Then run tests/fem.rs, doctests, clippy and the gate.
Done: 400 added lines in src and tests; gate ended GATE GREEN (clippy type-complexity fixed on the way). Stopping.
- 2026-12-16T07:33:16Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: PROVENANCE.md, docs/expansion/x40-fem-torsion-constant-warping.md, docs/worker-notes/demand-f864c616b28f4aae9f1e2413ec2cd32e.md, src/fem.rs, tests/fem.rs.
- 2026-12-16T07:34:17Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: PROVENANCE.md, docs/expansion/x40-fem-torsion-constant-warping.md, docs/worker-notes/demand-f864c616b28f4aae9f1e2413ec2cd32e.md, src/fem.rs, tests/fem.rs.
- 2026-12-16T07:35:17Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: PROVENANCE.md, docs/expansion/x40-fem-torsion-constant-warping.md, docs/worker-notes/demand-f864c616b28f4aae9f1e2413ec2cd32e.md, src/fem.rs, tests/fem.rs.
- 2026-12-16T07:36:18Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: PROVENANCE.md, docs/expansion/x40-fem-torsion-constant-warping.md, docs/worker-notes/demand-f864c616b28f4aae9f1e2413ec2cd32e.md, src/fem.rs, tests/fem.rs.
