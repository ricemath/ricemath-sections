# HollowRectangle

A hollow rectangle with one wall thickness and sharp corners.

```text
pub struct HollowRectangle<T>
pub fn new(width: T, height: T, thickness: T) -> Result<Self, Error>
```

Frame:

```text
[0, width] x [0, height]; the hole is [t, b - t] x [t, h - t]
```

Formulas:

```text
rectangles (x, y, w, h), in this order: bottom wall (0, 0, b, t); top wall (0, h - t, b, t); left wall (0, t, t, h - 2t); right wall (b - t, t, t, h - 2t); give them to crate::rects::section_of_rects (sums of positive parts about the centroid; no difference b h^3 - bi hi^3)
```

Plastic moduli:

```text
zpx and zpy from crate::rects::section_of_rects (the exact equal-area line of the rectangles)
```

## Where this comes from

Spec: [hollow_rectangle.yaml](../../spec/hollow_rectangle.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows hollow_rectangle; the checks of the fixture header Test: `tests/hollow_box_ellipse.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/hollow_box_ellipse.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: HollowRectangle(b, h, t) is Rectangle(b, h) minus Rectangle(b - 2t, h - 2t) in area, ixx, iyy, zpx and zpy, within 64 eps of the outer value Test: `tests/hollow_box_ellipse.rs`.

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
| hollow_rectangle | f64 | 29 | 17 | 7.184e-2 |
| hollow_rectangle | f32 | 29 | 19 | 6.423e-2 |
