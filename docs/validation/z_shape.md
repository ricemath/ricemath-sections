# ZShape

A Z shape: bottom flange to the left, top flange to the right.

```text
pub struct ZShape<T>
pub fn new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
pub fn shear_centre(&self) -> [T; 2]
pub fn warping_constant(&self) -> T
```

Frame:

```text
bottom flange [0, bf] x [0, tf]; web [bf - tw, bf] x [tf, d - tf]; top flange [bf - tw, 2 bf - tw] x [d - tf, d]
```

Formulas:

```text
rectangles (x, y, w, h), in this order: bottom flange (0, 0, bf, tf); web (bf - tw, tf, tw, d - 2 tf); top flange (bf - tw, d - tf, bf, tf); give them to crate::rects::section_of_rects; point symmetric, ixy is not 0 (positive for this frame); Thin-wall midlines: bottom (0, tf/2) to (xw, tf/2), web to (xw, d-tf/2), top to (2*xw, d-tf/2), xw=bf-tw/2; thicknesses tf,tw,tf. Shear centre (xw,d/2) by point symmetry. Pole there; omega starts at zero at the bottom free end and is linear on each segment. Subtract int omega*t*ds / int t*ds. Cw=sum t*L*(a^2+a*b+b^2)/3 for normalized endpoint values a,b; length power six.
```

Plastic moduli:

```text
zpx and zpy from crate::rects::section_of_rects
```

## Where this comes from

Spec: [z_shape.yaml](../../spec/z_shape.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. tests/z_warping.rs: 60-digit segment endpoint sums, generated tests/data/z_warping.tsv; mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows z_shape; the checks of the fixture header Test: `tests/angle_z.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. tests/z_warping.rs: independent 60-digit quadrature, reverse path and another pole/start, pole recovered from sectorial orthogonality; agreement within 1e-40 relative, generated tests/data/z_warping.tsv; a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/angle_z.rs`.
- P = properties of the result. tests/z_warping.rs: centres, Z centroid equality, positive Cw and doubling lengths multiplies Cw by 64, generated tests/data/z_warping.tsv; the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: point symmetry: cy = depth/2 and cx = flange_width - web_thickness/2 within 8 eps of the bounding box; ixy > 0; ixx, iyy and ixy are the sums of the three Rectangle parts moved with crate::transform::shift, within 16 eps of polar Test: `tests/angle_z.rs`.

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
| z_shape | f64 | 30 | 20 | 6.339e-2 |
| z_shape | f32 | 30 | 22 | 5.645e-2 |
