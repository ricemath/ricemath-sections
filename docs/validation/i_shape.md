# IShape

An I shape: two flanges and a web, all centred on one vertical line. Symmetric shapes may have four circular root fillets.

```text
pub struct IShape<T>
pub fn root_radius(&self) -> T
pub fn symmetric_filleted(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, root_radius: T) -> Result<Self, Error>
pub fn shear_centre_y(&self) -> T
pub fn warping_constant(&self) -> T
pub fn new(depth: T, top_width: T, top_thickness: T, bottom_width: T, bottom_thickness: T, web_thickness: T) -> Result<Self, Error>
pub fn symmetric(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) -> Result<Self, Error>
```

Frame:

```text
W = max(top_width, bottom_width); bottom flange [W/2 - bb/2, W/2 + bb/2] x [0, tb]; web [W/2 - tw/2, W/2 + tw/2] x [tb, d - tt]; top flange [W/2 - bt/2, W/2 + bt/2] x [d - tt, d]; symmetric fillets join the web and inner flange faces without changing the bounding box
```

Formulas:

```text
with W = max(top_width, bottom_width) and xc = W/2, rectangles (x, y, w, h), in this order: bottom flange (xc - bb/2, 0, bb, tb); web (xc - tw/2, tb, tw, d - tb - tt); top flange (xc - bt/2, d - tt, bt, tt); give them to crate::rects::section_of_rects; thin-wall midlines: h = d - tt/2 - tb/2, I1 = tt bt^3/12, I2 = tb bb^3/12; y_sc = tb/2 + h I1/(I1 + I2); Cw = h^2 I1 I2/(I1 + I2); symmetric Cw = tf bf^3 h^2/24; root_radius is zero for new and symmetric (unchanged sharp-corner path). symmetric_filleted checks symmetric first, then finite r > 0, 2r < d - 2tf and 2r < bf - tw; otherwise InvalidInput root_radius. For r > 0 sum the three symmetric rectangles about (bf/2,d/2) and four fillets: A = (1-pi/4)r^2, S1 = r^3/6, S2 = (1/3-pi/16)r^4, Dy = d/2-tf-r, Dx = tw/2+r; area addition 4A, ixx addition 4(A Dy^2+2 Dy S1+S2), iyy addition 4(A Dx^2-2 Dx S1+S2), ixy = 0. shear_centre_y and warping_constant retain their thin-wall model and ignore root fillets
```

Plastic moduli:

```text
zpx and zpy from crate::rects::section_of_rects (the exact equal-area line of the rectangles; the area on one side of a line is piecewise linear in its position); symmetric root fillets keep both equal-area axes at the centroid; add 4(A Dy+S1) to zpx and 4(A Dx-S1) to zpy, the integrals of absolute centroidal distance over the fillets
```

## Where this comes from

Spec: [i_shape.yaml](../../spec/i_shape.yaml).

- source: Textbook mechanics of materials: closed forms of the area, centroid and second moments of plane shapes (for example Gere and Goodno, Mechanics of Materials; Pilkey, Formulas for Stress, Strain, and Structural Matrices)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/sections.tsv and the _f32 file, rows i_shape, i_shape_symmetric; the checks of the fixture header; thin-wall route O in tools/oracle/gen_i_warping.py, typed tests/data/i_warping.tsv replayed by tests/i_warping.rs; root fillets: tools/oracle/gen_i_fillet.py closed forms at 60 digits, typed tests/data/i_fillet.tsv replayed by tests/i_fillet.rs Test: `tests/i_shape.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40; thin-wall route S integrates sectorial coordinates along all midlines from an arbitrary pole with mpmath.quad, normalizes constant and linear modes so int omega_n t ds = int omega_n x t ds = int omega_n y t ds = 0, integrates Cw = int omega_n^2 t ds, and checks O/S within 1e-40; tests/i_warping.rs replays the checked data; root fillets: independent mpmath Green boundary quadrature over straight edges and circular arcs, absolute first moments from the symmetric halves; agreement within 1e-40, replayed by tests/i_fillet.rs Test: `tests/i_shape.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: IShape::symmetric(d, bf, tf, tw) is equal to IShape::new(d, bf, tf, bf, tf, tw); its area and ixx are those of Rectangle(bf, d) minus two times Rectangle((bf - tw)/2, d - 2 tf), within 64 eps of the outer value; thin-wall tests/i_warping.rs checks symmetric y_sc = d/2, doubled lengths (y_sc times 2, Cw times 64), flange exchange (d - y_sc, unchanged Cw), and positive Cw for both float types; root fillets in tests/i_fillet.rs: area increment (4-pi)r^2, increasing area, inertias and plastic moduli, doubled-length powers, unchanged thin-wall properties and invalid radius checks in both types Test: `tests/i_shape.rs`.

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
| i_shape | f64 | 41 | 29 | 6.347e-2 |
| i_shape | f32 | 41 | 31 | 7.456e-2 |
| i_shape_symmetric | f64 | 29 | 20 | 6.347e-2 |
| i_shape_symmetric | f32 | 29 | 22 | 5.323e-2 |
