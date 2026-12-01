# Composite

The weighted sum of parts: a part is turned by `angle` about the origin of its own frame, then moved by (dx, dy); weight -1 is a hole, a modular ratio n is the weight of a transformed section.

```text
pub struct Composite<T>
pub fn new() -> Self
pub fn add(&mut self, part: &Section<T>, dx: T, dy: T, angle: T, weight: T) -> Result<(), Error>
pub fn section(&self) -> Result<Section<T>, Error>
```

Frame:

```text
the frame of the caller; the bounding box is that of the turned part bounding boxes of the parts with weight > 0
```

Formulas:

```text
one pass about the centroid of the first part: S0 = sum w A; S1 = sum w A p; S2 = sum (w I_turned + w A p p^T), I_turned = crate::transform::rotate(I, -angle); centroidal = S2 - S0 c c^T
```

Plastic moduli:

```text
zpx = zpy = None
```

## Where this comes from

Spec: [composite.yaml](../../spec/composite.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows composite; the checks of the fixture header Test: `tests/composite.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/composite.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: one part with weight 1, no move and no turn gives the fields of the part (zpx and zpy None); two halves of a rectangle give the fields of the whole rectangle within 16 eps; a rectangle with a rectangular hole (weight -1) gives area and ixx of the difference; a move of every part by (dx, dy) changes only cx and cy; a turn of one part by pi/2 exchanges its ixx and iyy Test: `tests/composite.rs`.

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
| composite | f64 | 22 | 9 | 9.038e-2 |
| composite | f32 | 22 | 11 | 7.480e-2 |
