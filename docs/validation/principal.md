# principal

The principal moments and the angle of the first principal axis.

```text
pub fn principal<T: Float>(m: Moments<T>) -> Principal<T>
```

Frame:

```text
-
```

Formulas:

```text
r = hypot((ixx-iyy)/2, ixy); i1 = (ixx+iyy)/2 + r; i2 = (ixx+iyy)/2 - r; theta = atan2(-2 ixy, ixx - iyy)/2 in (-pi/2, pi/2]; ixy = 0: exact max/min, theta 0 or pi/2
```

Plastic moduli:

```text
-
```

## Where this comes from

Spec: [principal.yaml](../../spec/principal.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. every value row of tests/fixtures/sections.tsv and the _f32 file: the principal moments and angle of each shape test come from this function through crate::section::finish Test: `tests/basic.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. the route S values of the fixtures (independent polygon sums and boundary quadrature) agree with route O to 1e-40 Test: `tests/basic.rs`.
- P = properties of the result. unit tests in src/transform.rs: invariants under rotation (ixx + iyy, i1, i2), rotation by theta gives ixy = 0, the parallel-axis rule Test: `src/transform.rs`.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates
and compares. The tolerance of a row is `k eps` times the field scale specified
by the fixture header rule (`eps = 2^-52` for f64 and `2^-23` for f32).
Here `k` is the per-row factor from that header; the largest error / tolerance
is the largest route O error divided by its row tolerance, not an absolute error.
Rows include expected errors; error rows count inputs that must return an error.
Property checks belong to route P and are not additional measured rows.

Checked on every value row through route P; no separate measurement table.

The shared section replay checks result relations and scaling in
`tests/common/mod.rs`; the transform spec also names its direct unit tests.
