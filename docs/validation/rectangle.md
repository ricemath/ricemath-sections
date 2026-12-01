# Rectangle

A solid rectangle.

```text
pub struct Rectangle<T>
pub fn new(width: T, height: T) -> Result<Self, Error>
```

Frame:

```text
[0, width] x [0, height]
```

Formulas:

```text
A = b h; ixx = b h^3/12; iyy = h b^3/12; ixy = 0
```

Plastic moduli:

```text
zpx = b h^2/4; zpy = h b^2/4
```

## Where this comes from

Spec: [rectangle.yaml](../../spec/rectangle.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows rectangle; the checks of the fixture header Test: `tests/basic.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/basic.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: a rectangle cut into two halves gives the whole by crate::transform::shift (the parallel-axis rule), within 8 eps; a turn of the axes keeps i1, i2 and ixx + iyy Test: `tests/basic.rs`.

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
| rectangle | f64 | 22 | 10 | 3.100e-2 |
| rectangle | f32 | 22 | 12 | 3.344e-2 |
