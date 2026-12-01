# Angle

An angle with the corner at the origin.

```text
pub struct Angle<T>
pub fn new(leg_x: T, leg_y: T, thickness: T) -> Result<Self, Error>
pub fn equal(leg: T, thickness: T) -> Result<Self, Error>
```

Frame:

```text
horizontal leg [0, leg_x] x [0, t]; vertical leg [0, t] x [t, leg_y]
```

Formulas:

```text
rectangles (x, y, w, h), in this order: horizontal leg (0, 0, leg_x, t); vertical leg (0, t, t, leg_y - t); give them to crate::rects::section_of_rects; ixy is not 0 (negative for this frame)
```

Plastic moduli:

```text
zpx and zpy from crate::rects::section_of_rects
```

## Where this comes from

Spec: [angle.yaml](../../spec/angle.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows angle, angle_equal; the checks of the fixture header Test: `tests/angle_z.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/angle_z.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: Angle::equal(b, t) is equal to Angle::new(b, b, t); for equal legs ixx = iyy and theta = pi/4 within 16 eps; Angle::new(b, a, t) has ixx and iyy of Angle::new(a, b, t) exchanged Test: `tests/angle_z.rs`.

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
| angle | f64 | 27 | 16 | 4.955e-2 |
| angle | f32 | 27 | 18 | 7.206e-2 |
| angle_equal | f64 | 21 | 12 | 5.804e-2 |
| angle_equal | f32 | 21 | 14 | 3.280e-2 |
