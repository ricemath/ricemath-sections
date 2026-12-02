# CircularSector

A solid or annular circular sector, symmetric about the vertical line through its centre, open upward.

```text
pub struct CircularSector<T>
pub fn new(radius: T, half_angle: T) -> Result<Self, Error>
pub fn annular(radius: T, inner_radius: T, half_angle: T) -> Result<Self, Error>
pub fn inner_radius(&self) -> T
```

Frame:

```text
centre at the origin, arc from pi/2 - alpha to pi/2 + alpha, then moved so that the bounding box starts at the origin; x half width R if alpha >= pi/2 else R sin alpha; y from min(0, R cos alpha) to R; annular: same x bounds, y from r cos(a) when a <= pi/2 or R cos(a) otherwise to R, cy = yb - y_min
```

Formulas:

```text
a = half_angle, s = sin(a), s2 = sin(2 a): A = a R^2; first moment about the centre q = 2 R^3 s/3; yb = q/A (the centroid above the centre); ixx_o = R^4/8 (2 a + s2); ixx = ixx_o - A yb^2; iyy = R^4/8 g(2 a) with g(x) = x - sin(x): for x < 1 the series g = x^3/6 (1 - x^2/20 (1 - x^2/42 (1 - x^2/72 (...)))) with the factors 1/((2n)(2n + 1)), n = 2 to 9, in Horner form from n = 9 (the direct form cancels); else g = x - sin(x). cy = yb - min(0, R cos(a)); annular(radius R, inner_radius r, half_angle a): new checks first, then finite 0 < r < R or InvalidInput inner_radius; new sets r = 0 and retains the solid arithmetic; D = (R-r)(R+r), H = R^2+R*r+r^2, A = a*D, yb = 2*sin(a)*H/(3*a*(R+r)), ixx_o = D*(R^2+r^2)*(2*a+sin(2*a))/8, ixx = ixx_o-A*yb^2, iyy = D*(R^2+r^2)*g(2*a)/8
```

Plastic moduli:

```text
zpy = 4 R^3 sin^2(a/2)/3 (the axis of symmetry is the equal-area line); zpx = None; annular zpy = 4*(R-r)*(R^2+R*r+r^2)*sin^2(a/2)/3, zpx = None
```

## Where this comes from

Spec: [circular_sector.yaml](../../spec/circular_sector.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows circular_sector; the checks of the fixture header Test: `tests/circular.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/circular.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: CircularSector(r, pi/2) gives area, ixx, iyy, cy and zpy of Semicircle(2 r), each within 64 eps of its value Test: `tests/circular.rs`.
- O = high-precision oracle. annular factored forms at 60 digits in tools/oracle/gen_annular_sector.py; typed tests/data/annular_sector.tsv rows with numpy-derived power-of-two k and k eps scale bounds Test: `tests/annular_sector.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. annular mpmath polar double integrals over rho and phi of 1, y, x^2, y^2 and abs(x); sampled box including stationary angles; agreement with O within 1e-40 before data is written Test: `tests/annular_sector.rs`.
- P = properties of the result. annular area, iyy and zpy equal outer minus inner solid sector within 64 eps of outer scale; tiny inner radius gives the solid limit; lengths times 2 give area times 4, moments times 16 and zpy times 8; invalid dimensions and validation order for both types Test: `tests/annular_sector.rs`.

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
| circular_sector | f64 | 24 | 10 | 1.623e-1 |
| circular_sector | f32 | 24 | 12 | 1.045e-1 |

Annular rows in `tests/data/annular_sector.tsv` are checked separately by
`tests/annular_sector.rs`; they are not included in the solid-sector measurement table.
