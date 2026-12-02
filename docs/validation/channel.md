# Channel

A channel: a web on the left and two flanges to the right.

```text
pub struct Channel<T>
pub fn new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
pub fn shear_centre_x(&self) -> T
pub fn warping_constant(&self) -> T
```

Frame:

```text
bottom flange [0, bf] x [0, tf]; top flange [0, bf] x [d - tf, d]; web [0, tw] x [tf, d - tf]
```

Formulas:

```text
rectangles (x, y, w, h), in this order: bottom flange (0, 0, bf, tf); top flange (0, d - tf, bf, tf); web (0, tf, tw, d - 2 tf); give them to crate::rects::section_of_rects; Thin-wall midline model: b = bf - tw/2, h = d - tf; e = 3 b^2 tf / (6 b tf + h tw); shear_centre_x = tw/2 - e, y = d/2; warping_constant = tf b^3 h^2 (3 b tf + 2 h tw) / (12 (6 b tf + h tw)); an approximation, not the exact solid-section result.
```

Plastic moduli:

```text
zpx and zpy from crate::rects::section_of_rects
```

## Where this comes from

Spec: [channel.yaml](../../spec/channel.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows channel; the checks of the fixture header; thin-wall channel x_sc and Cw from tools/oracle/gen_channel_warping.py, 60 digits, tests/data/channel_warping.tsv replayed in tests/channel_warping.rs Test: `tests/channel_tee.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40; thin-wall sectorial coordinate quadrature along midlines, pole solved by normality to x and y, normalized omega squared integrated for Cw; O/S absolute difference below 1e-40; tee zero Cw checked by generator; tests/channel_warping.rs Test: `tests/channel_tee.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: the parts give the whole: area = 2 bf tf + tw (d - 2 tf), and ixx is the sum of the three Rectangle parts moved with crate::transform::shift, within 16 eps; tests/channel_warping.rs: f32 and f64 length scaling (x_sc and y_sc times 2, Cw times 64), positive Cw, thin-channel negative x_sc and increasing eccentricity with flange width Test: `tests/channel_tee.rs`.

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
| channel | f64 | 30 | 20 | 5.659e-2 |
| channel | f32 | 30 | 22 | 7.666e-2 |
