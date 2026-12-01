# Compute elastic and plastic section modulus

Compute elastic section modulus and plastic section modulus (both L³) from `Section`, and plastic neutral axes (equal-area lines, L) of a simple polygon with `polygon_plastic`. The example uses millimetres and a rectangle's closed forms.

## Compute moduli and plastic neutral axes

```rust
fn main() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Rectangle, Shape, polygon_plastic};
    let s = Rectangle::new(4.0_f64, 2.0)?.section()?; // mm
    let vertices = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];
    let p = polygon_plastic(&vertices)?;
    println!("Elastic top={} mm³, plastic x={:?} mm³", s.zx_top, s.zpx);
    println!("PNA=({}, {}) mm, Zpx={} mm³", p.x_pna, p.y_pna, p.zpx);
    assert!(s.zpx.is_some_and(|z| (z - p.zpx).abs() < 1e-12));
    assert!((p.y_pna - s.cy).abs() < 1e-12);
    Ok(())
}
```

## Supply valid inputs

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| Rectangle `width`, `height` | L | finite, greater than 0 | `InvalidInput` |
| Polygon `vertices` count | count | at least 3 | `TooFewVertices` |
| Vertex `x`, `y` | L | finite; follow a simple boundary, either order | nonfinite: `InvalidInput`; self-intersection unchecked |
| Polygon area | L² | nonzero | `ZeroArea` |

The closing edge is implicit. See [rectangle](../../spec/rectangle.yaml) and [polygon plastic formulas](../../spec/polygon_plastic.yaml).

## Handle errors and missing moduli

Use `?` to propagate errors. Match `TooFewVertices` or `ZeroArea` to repair the outline; match `InvalidInput` to correct coordinates or dimensions. `OutOfRange` means a nonfinite result or a positive modulus below the smallest normal value: rescale or use `f64` and retry. `zpx` and `zpy` are `Option` fields. Handle `None` explicitly; it does not mean zero. `polygon()` leaves both absent; call `polygon_plastic()` for a simple outline. Composite plastic moduli are absent. Triangles have only `zpx`; sectors, segments and semicircles have only `zpy`; regular polygons have neither in `Section`.

## Read accuracy and avoid pitfalls

From the [validation report](../validation-report.json), the largest route O error / row tolerance ratios are:

| Item | f64 | f32 |
| --- | --- | --- |
| rectangle | 3.100e-2 | 3.344e-2 |
| polygon_plastic | 1.788e-1 | 2.017e-1 |

These are fixture ratios (1 is the limit), not percentage error or design accuracy; see [validation](../validation/README.md). Elastic fields are `zx_top`, `zx_bottom`, `zy_left`, `zy_right`: each is the relevant second moment divided by an extreme-fibre distance. Plastic fields use equal-area axes, which need not pass through the centroid. Naming conventions S, Z and W vary between texts; use field definitions. Keep one length unit. `f32` can round distinct vertices together at large offsets; use `f64` or move the origin before that rounding occurs.

## Related

[Standard shape properties](area-centroid-and-moment-of-inertia-of-standard-shapes.md) · [Green's theorem and composites](moment-of-inertia-of-polygons-and-composite-sections.md) · [Principal axes](principal-axes-and-parallel-axis-theorem.md)
