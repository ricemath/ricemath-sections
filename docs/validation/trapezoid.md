# Trapezoid

An isosceles trapezoid with horizontal parallel sides.

```text
pub struct Trapezoid<T>
pub fn new(bottom_width: T, top_width: T, height: T) -> Result<Self, Error>
```

Frame:

```text
vertices (0, 0), (b1, 0), ((b1 + b2)/2, h), ((b1 - b2)/2, h), moved in x by -min(0, (b1 - b2)/2)
```

Formulas:

```text
s = b1 + b2; A = h s/2; cy = h (b1 + 2 b2)/(3 s); ixx = h^3 ((b1^2 + 4 b1 b2 + b2^2)/(36 s)) (keep this order: no h^3 b^2 overflow); iyy = h s (b1^2 + b2^2)/48
```

Plastic moduli:

```text
zpy = h (b1^2 + b1 b2 + b2^2)/12; zpx: yp = h s / (2 (m + b1)), m = sqrt((b1^2 + b2^2)/2); with k = (b2 - b1)/h and G(y) = b1 (y^2/2 - yp y) + k (y^3/3 - yp y^2/2), zpx = G(h) - 2 G(yp)
```

## Where this comes from

Spec: [trapezoid.yaml](../../spec/trapezoid.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows trapezoid; the checks of the fixture header Test: `tests/straight.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/straight.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: Trapezoid(b, b, h) gives area, ixx, iyy, zpx and zpy of Rectangle(b, h), each within 16 eps of its value Test: `tests/straight.rs`.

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
| trapezoid | f64 | 26 | 14 | 4.742e-2 |
| trapezoid | f32 | 26 | 16 | 5.064e-2 |
