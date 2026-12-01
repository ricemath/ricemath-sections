# Semicircle

A semicircle with its flat side down.

```text
pub struct Semicircle<T>
pub fn new(diameter: T) -> Result<Self, Error>
```

Frame:

```text
[0, d] x [0, d/2]
```

Formulas:

```text
R = d/2; A = pi R^2/2; cy = 4 R/(3 pi); ixx = (pi/8 - 8/(9 pi)) R^4; iyy = pi R^4/8
```

Plastic moduli:

```text
zpy = 2 R^3/3; zpx = None
```

## Where this comes from

Spec: [semicircle.yaml](../../spec/semicircle.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows semicircle; the checks of the fixture header Test: `tests/circular.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/circular.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: two semicircles make a circle: area and iyy are half of those of Circle(d), and 2 (ixx + area cy^2) is ixx of Circle(d), within 16 eps Test: `tests/circular.rs`.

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
| semicircle | f64 | 16 | 6 | 9.533e-2 |
| semicircle | f32 | 16 | 8 | 5.677e-2 |
