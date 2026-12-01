# polygon

Area, centroid and second moments of a simple polygon by Green's theorem.

```text
pub fn polygon<T: Float>(vertices: &[[T; 2]]) -> Result<Section<T>, Error>
```

Frame:

```text
the frame of the caller (the vertices as given); bounding box of the vertices
```

Formulas:

```text
about the local origin v0 (the first vertex), with p_i = v_i - v0 and cr_i = x_i y_(i+1) - x_(i+1) y_i: A = sum cr/2; Sx = sum cr (x_i + x_(i+1))/6; Sy = sum cr (y_i + y_(i+1))/6; Syy(x^2) = sum cr (x_i^2 + x_i x_(i+1) + x_(i+1)^2)/12; Sxx(y^2) = the same in y; Sxy = sum cr (x_i y_(i+1) + 2 x_i y_i + 2 x_(i+1) y_(i+1) + x_(i+1) y_i)/24; a negative A (clockwise order) changes the sign of all sums; then centroidal moments
```

Plastic moduli:

```text
zpx = zpy = None (use crate::plastic::polygon_plastic)
```

## Where this comes from

Spec: [polygon.yaml](../../spec/polygon.yaml).

- source: Green's theorem in the plane, applied to the area integrals of x^p y^q over a polygon (textbook calculus)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows polygon; the checks of the fixture header Test: `tests/polygon.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/polygon.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: a move of every vertex by (dx, dy) moves cx and cy by (dx, dy) and changes no other field (within k eps of the scale of the field); the reverse vertex order gives the same result; the outline of Rectangle(b, h) gives the fields of Rectangle(b, h); a turn of every vertex by an angle keeps i1, i2 and polar Test: `tests/polygon.rs`.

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
| polygon | f64 | 27 | 8 | 1.788e-1 |
| polygon | f32 | 27 | 10 | 2.115e-1 |
