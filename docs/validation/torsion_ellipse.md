# torsion_ellipse

Torsion constant of a solid ellipse (full axes).

```text
pub fn torsion_ellipse<T: Float>(width: T, height: T) -> Result<T, Error>
```

Frame:

```text
-
```

Formulas:

```text
a = width/2, b = height/2, t = a b: J = pi t (t t/(a^2 + b^2)) (this order: no overflow of a^3 b^3)
```

Plastic moduli:

```text
-
```

## Where this comes from

Spec: [torsion_ellipse.yaml](../../spec/torsion_ellipse.yaml).

- source: Timoshenko, S. P. and Goodier, J. N., Theory of Elasticity (Prandtl stress function, the series for the rectangle, the thin-wall formulas of Bredt)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/torsion.tsv and the _f32 file, rows torsion_ellipse; the checks of the fixture header Test: `tests/torsion.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/torsion.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: torsion_ellipse(d, d) = torsion_circle(d) within 8 eps; the result is the same when width and height are exchanged Test: `tests/torsion.rs`.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates
and compares. The tolerance of a row is `k eps` times the field scale specified
by the fixture header rule (`eps = 2^-52` for f64 and `2^-23` for f32).
Here `k` is the per-row factor from that header; the largest error / tolerance
is the largest route O error divided by its row tolerance, not an absolute error.
Rows include expected errors; error rows count inputs that must return an error.
Property checks belong to route P and are not additional measured rows.

| item | type | rows | error rows | largest error / tolerance |
| --- | --- | --- | --- | --- |
| torsion_ellipse | f64 | 19 | 10 | 2.740e-2 |
| torsion_ellipse | f32 | 19 | 12 | 2.730e-2 |
