# HollowCircle

A hollow circle (pipe): outer diameter and wall thickness.

```text
pub struct HollowCircle<T>
pub fn new(diameter: T, thickness: T) -> Result<Self, Error>
```

Frame:

```text
[0, d] x [0, d]
```

Formulas:

```text
di = d - 2t; A = pi t (d - t); ixx = iyy = pi/16 t (d - t) (d^2 + di^2) (factored: no difference of fourth powers)
```

Plastic moduli:

```text
zpx = zpy = t (d^2 + d di + di^2)/3
```

## Where this comes from

Spec: [hollow_circle.yaml](../../spec/hollow_circle.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows hollow_circle; the checks of the fixture header Test: `tests/basic.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/basic.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: the hollow circle is the outer circle minus the inner circle (area, ixx, zpx) within 64 eps of the outer value Test: `tests/basic.rs`.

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
| hollow_circle | f64 | 25 | 12 | 4.697e-2 |
| hollow_circle | f32 | 25 | 14 | 5.057e-2 |
