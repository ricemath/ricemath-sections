# HollowEllipse

An ellipse minus a concentric inner ellipse.

```text
pub struct HollowEllipse<T>
pub fn new(width: T, height: T, inner_width: T, inner_height: T) -> Result<Self, Error>
```

Frame:

```text
[0, width] x [0, height]
```

Formulas:

```text
da = a - ai, db = b - bi (exact); A = pi (a db + bi da); ixx = pi/4 (a db (b^2 + b bi + bi^2) + bi^3 da); iyy = pi/4 (b da (a^2 + a ai + ai^2) + ai^3 db)
```

Plastic moduli:

```text
zpx = 4/3 (a db (b + bi) + bi^2 da); zpy = 4/3 (b da (a + ai) + ai^2 db)
```

## Where this comes from

Spec: [hollow_ellipse.yaml](../../spec/hollow_ellipse.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows hollow_ellipse; the checks of the fixture header Test: `tests/hollow_box_ellipse.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/hollow_box_ellipse.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: HollowEllipse(d, d, d - 2t, d - 2t) gives area, ixx, iyy, zpx and zpy of HollowCircle(d, t), each within 64 eps of its value Test: `tests/hollow_box_ellipse.rs`.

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
| hollow_ellipse | f64 | 32 | 21 | 3.729e-2 |
| hollow_ellipse | f32 | 32 | 23 | 3.078e-2 |
