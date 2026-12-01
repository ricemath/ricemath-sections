# CircularSegment

A circular segment (between a horizontal chord and the arc above it).

```text
pub struct CircularSegment<T>
pub fn new(radius: T, half_angle: T) -> Result<Self, Error>
```

Frame:

```text
centre at the origin, chord at y = R cos alpha, arc from pi/2 - alpha to pi/2 + alpha, then moved so that the bounding box starts at the origin
```

Formulas:

```text
a = half_angle. For a <= pi/2 (T::PI * T::HALF), vertical strips at x = R sin(t), t from -a to a, with the Gauss-Legendre rule with 16 points; its 8 positive nodes x and weights w (each pair stands for the nodes +x and -x) are GL16 = (0.09501250983763744, 0.1894506104550685); (0.2816035507792589, 0.18260341504492358); (0.45801677765722737, 0.16915651939500254); (0.6178762444026438, 0.14959598881657674); (0.755404408355003, 0.12462897125553388); (0.8656312023878318, 0.09515851168249279); (0.9445750230732326, 0.062253523938647894); (0.9894009349916499, 0.027152459411754096). For each pair: u = a x; h = 2 sin((a + u)/2) sin((a - u)/2) (the strip height above the chord, over R: cos u - cos a with no cancellation); f = w a cos(u); sums SA += 2 f h; SM += f h^2; SI += 2 f h^3/3; SJ += 2 f sin(u)^2 h. Then A = R^2 SA; cy = R (SM/SA) (the centroid above the chord); ixx = R^4 SI - A cy^2; iyy = R^4 SJ. For a > pi/2, the closed forms: s = sin(a), c = cos(a), s2 = sin(2 a): A = R^2/2 (2 a - s2); yb = (2 R^3 s^3/3)/A; cy = yb - R c; ixx = R^4/8 (2 a + s2) - R^4 s c^3/2 - A yb^2; iyy = R^4/8 (2 a - s2) - R^4 c s^3/6. Both: sh = sin(a/2); x half width xw = R if a >= pi/2 else R sin(a); cx = xw; bounding box [0, 2 xw] x [0, 2 R sh^2]
```

Plastic moduli:

```text
zpy = 4 R^3 sh^4 (2 + cos(a))/3 with sh = sin(a/2) (the axis of symmetry is the equal-area line; this form does not cancel); zpx = None
```

## Where this comes from

Spec: [circular_segment.yaml](../../spec/circular_segment.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows circular_segment; the checks of the fixture header Test: `tests/segment.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/segment.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: for half angles a and pi - a of the same radius, the two segments make the circle: the areas give pi R^2 and the iyy values give pi R^4/4, within 64 eps; the area rises with the half angle Test: `tests/segment.rs`.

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
| circular_segment | f64 | 23 | 8 | 1.639e-1 |
| circular_segment | f32 | 23 | 10 | 1.724e-1 |
