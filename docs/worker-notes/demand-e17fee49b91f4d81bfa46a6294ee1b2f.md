Plan: add principal_u/_propagate in Rust+C, check other in-scope fns; add gate check. Start Fri Dec 25 12:08:21 AM CST 2026
Doing principal_u/_propagate (Rust transform.rs, capi, header, reference, gate check). Fri Dec 25 12:08:39 AM CST 2026
Wrote principal_u/_propagate in transform.rs, capi exports, header. Next: build, ref tsv (separate file), tests, gate check, scope generator. Fri Dec 25 12:09:21 AM CST 2026
Added check_scope_forms.py + gate lines + doc section 4. Next: reference tsv for principal, Rust test, C test.
Rust tests pass (tests/uncertain_principal.rs). Next: C test in tests/c_uncertain.c, regenerate downstream, run gate.
C test passes; running gate Fri Dec 25 12:11:29 AM CST 2026
