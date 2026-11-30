# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-friction seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, the input checks, the result types
  `Section` and `Plastic`, the trait `Shape`, the shared step that fills the derived fields with the range
  rule.
- The transform rules `shift` (parallel-axis rule), `rotate` and `principal`.
- `Rectangle`, `Circle` and `HollowCircle` (a factored form for a thin wall) with every field of `Section`,
  with the replay of every fixture row (f64 and f32) and the property tests.
- A crate-internal helper for shapes made of rectangles (sums of positive parts, exact equal-area line).
- Stub modules and specs for the other 24 items; fixtures for all of them with an mpmath oracle, a second
  mpmath route and a coarse numpy check; fixture and spec checks in the gate.
