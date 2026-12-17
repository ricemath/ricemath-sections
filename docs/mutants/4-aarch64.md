Previously not caught: 43; killed by this row: 0; equivalent: 0.

These 43 mutants are the same 43 that `docs/mutants/1-aarch64.md` already lists, in the same test helpers
(`next`, `zeros`, `val`, `eq`, `same`) of the `#[cfg(test)]` module of `src/simd/aarch64.rs`.
That module already holds the tests that kill them
(`next_returns_and_updates_exact_state`, `zeros_have_requested_length_and_positive_zero_{f32,f64}`,
`val_covers_specials_and_scales_{f32,f64}`, `eq_accepts_only_matching_bits_or_two_nans_{f32,f64}`,
`same_checks_every_lane_field_{f32,f64}`). This row adds no new test, because a second test of the same
private helpers would repeat those tests.

The module is compiled only when `target_arch = "aarch64"` and `target_feature = "neon"` (see `src/simd/mod.rs`,
line 5). On any other target the whole module is excluded by target configuration, so
`cargo mutants -f src/simd/aarch64.rs` reports every mutant as MISSED there. That is an execution exclusion,
not an equivalent mutation. The per-mutant table, with the assertion that kills each one, is in
`docs/mutants/1-aarch64.md`; it covers every location of this row.

The helpers are private, so an integration test in `tests/` cannot call them. No production code is changed.
This row was not run on an AArch64 machine, so the mutation run of step 6 was not repeated.
