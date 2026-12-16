Plan: add src/fem.rs (linear-triangle warping FEM, matrix-free CG, caller workspace, no alloc) + tests/fem.rs; J checked against torsion.tsv, I/channel Cw and shear centre against thin-wall data in tests/data.
No ignored tests exist (RS-1 was audit only). One `pub mod fem;` line in lib.rs is unavoidable.
src/fem.rs and tests/fem.rs written; lib.rs has pub mod fem. Next: run tests.
Tests (11), clippy, doctests pass; docs and PROVENANCE updated. Next: full gate.
