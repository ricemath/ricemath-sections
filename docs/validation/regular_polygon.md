# RegularPolygon

A regular polygon with a horizontal bottom edge.

```text
pub struct RegularPolygon<T>
pub fn new(sides: u32, circumradius: T) -> Result<Self, Error>
```

Frame:

```text
vertex k at the angle -pi/2 - pi/n + 2 pi k/n (k = 0..n-1) from the centre, then moved so that the bounding box starts at the origin (closed forms, no loop over the vertices: bottom edge at -R cos(pi/n); top at R for odd n and R cos(pi/n) for even n; half width R cos(pi m/(2n)) with q = (n + 2) mod 4, m = min(q, 4 - q))
```

Formulas:

```text
A = n R^2 sin(2 pi/n)/2; ixx = iyy = n R^4 sin(2 pi/n) (2 + cos(2 pi/n))/24; ixy = 0
```

Plastic moduli:

```text
zpx = zpy = None
```

## Where this comes from

Spec: [regular_polygon.yaml](../../spec/regular_polygon.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows regular_polygon; the checks of the fixture header Test: `tests/straight.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/straight.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: RegularPolygon(4, r) gives area, ixx and iyy of Rectangle(r sqrt 2, r sqrt 2) within 16 eps; ixx = iyy for every number of sides Test: `tests/straight.rs`.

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
| regular_polygon | f64 | 22 | 8 | 5.534e-2 |
| regular_polygon | f32 | 22 | 10 | 4.901e-2 |
