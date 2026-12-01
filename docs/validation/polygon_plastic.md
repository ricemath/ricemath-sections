# polygon_plastic

The equal-area lines and the plastic moduli of a simple polygon.

```text
pub fn polygon_plastic<T: Float>(vertices: &[[T; 2]]) -> Result<Plastic<T>, Error>
```

Frame:

```text
the frame of the caller
```

Formulas:

```text
local origin v0 (the first vertex); counterclockwise order (reverse a clockwise polygon). For a line y = c: the area below it is the sum over the edges of the integral of x dy over the part of the edge with y <= c, (xa + xb)(yb - ya)/2; the first moment of that part about the line is the sum of (yb - ya)(2 xa ua + xa ub + xb ua + 2 xb ub)/6 with u = c - y; an edge that crosses the line is cut at x = xa + (xb - xa)(c - ya)/(yb - ya). y_pna: bisection on [y_min, y_max] for area below = area/2 until the midpoint is one end of the bracket; the result is the upper end. zpx = first moment below + first moment above (the same sums on the polygon mirrored in y, at -c). x_pna and zpy: the same with x and y exchanged (and the order reversed)
```

Plastic moduli:

```text
this item
```

## Where this comes from

Spec: [polygon_plastic.yaml](../../spec/polygon_plastic.yaml).

- source: Green's theorem in the plane, applied to the area integrals of x^p y^q over a polygon (textbook calculus)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/plastic.tsv and the _f32 file, rows polygon_plastic; the checks of the fixture header Test: `tests/plastic.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/plastic.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: the outline of Rectangle(b, h) gives zpx = b h^2/4, zpy = h b^2/4, x_pna = b/2, y_pna = h/2 (the values of Rectangle); the reverse vertex order gives the same result; the part of the polygon below y_pna has half of the area of crate::polygon::polygon within k eps Test: `tests/plastic.rs`.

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
| polygon_plastic | f64 | 15 | 4 | 1.788e-1 |
| polygon_plastic | f32 | 15 | 4 | 2.017e-1 |
