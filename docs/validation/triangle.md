# Triangle

A triangle with a horizontal base and an apex at a given offset.

```text
pub struct Triangle<T>
pub fn new(base: T, height: T, apex_offset: T) -> Result<Self, Error>
```

Frame:

```text
vertices (0, 0), (base, 0), (apex_offset, height), moved in x by -min(0, apex_offset)
```

Formulas:

```text
A = b h/2; cx = (b + a)/3 (before the move); cy = h/3; ixx = b h^3/36; iyy = b h (b^2 - a b + a^2)/36; ixy = b h^2 (2a - b)/72
```

Plastic moduli:

```text
zpx = b h^2 (2 - sqrt 2)/6 (the equal-area line is at h/sqrt 2 below the apex); zpy = None
```

## Where this comes from

Spec: [triangle.yaml](../../spec/triangle.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows triangle; the checks of the fixture header Test: `tests/straight.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/straight.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: Triangle(b, h, a) and its mirror image Triangle(b, h, b - a) have the same area, ixx and iyy and the opposite ixy, within 16 eps of polar Test: `tests/straight.rs`.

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
| triangle | f64 | 27 | 12 | 5.333e-2 |
| triangle | f32 | 27 | 14 | 4.478e-2 |
