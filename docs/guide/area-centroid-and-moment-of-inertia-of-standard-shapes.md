# Compute area, centroid and moment of inertia of standard shapes

Compute area (L²), centroid (L) and second moment of area, also called area moment of inertia (L⁴), with a shape constructor followed by `section()`.
Use one length unit L throughout; this example uses millimetres.

## Compute a rectangle section

```rust
fn main() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Rectangle, Shape};
    let (width, height) = (4.0_f64, 2.0); // mm
    let s = Rectangle::new(width, height)?.section()?;
    println!("A={} mm², centroid=({}, {}) mm", s.area, s.cx, s.cy);
    println!("Ixx={} mm⁴, Iyy={} mm⁴", s.ixx, s.iyy);
    assert!((s.ixx - width * height.powi(3) / 12.0).abs() < 1e-12);
    Ok(())
}
```

## Choose dimensions and check their ranges

All dimensions below must be finite and greater than zero. A failed check returns `InvalidInput`.

| Constructor inputs | Unit | Additional valid range | Outside range |
| --- | --- | --- | --- |
| `Rectangle::new(width, height)` | L | no extra restriction | `InvalidInput` |
| `Circle::new(diameter)` | L | full diameter | `InvalidInput` |
| `HollowCircle::new(diameter, thickness)` | L | `2 * thickness < diameter` | `InvalidInput` |
| `HollowRectangle::new(width, height, thickness)` | L | `2 * thickness < min(width, height)` | `InvalidInput` |
| `Ellipse::new(width, height)` | L | full axes, not semiaxes | `InvalidInput` |
| `IShape::symmetric(depth, flange_width, flange_thickness, web_thickness)` | L | `2 * flange_thickness < depth`, `web_thickness < flange_width` | `InvalidInput` |

The [function index](../../README.md#function-index) lists the other shapes and inputs.

## Handle errors and edge inputs

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, reason }` to correct a dimension.
A constructor can succeed while `section()` returns `OutOfRange`: a result overflowed or a positive result fell below the float type's smallest normal value. Rescale lengths or use `f64`, then retry.

## Read accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives these largest route O error / row tolerance ratios:

| Item | f64 | f32 |
| --- | --- | --- |
| rectangle | 3.100e-2 | 3.344e-2 |
| circle | 5.960e-2 | 3.448e-2 |
| hollow_circle | 4.697e-2 | 5.057e-2 |
| hollow_rectangle | 7.184e-2 | 6.423e-2 |
| ellipse | 3.082e-2 | 3.232e-2 |
| i_shape_symmetric | 6.347e-2 | 5.323e-2 |

A ratio of 1 is the fixture limit, not a relative-error percentage. See [validation](../validation/README.md) and [rectangle formulas](../../spec/rectangle.yaml).
The origin is the lower-left bounding-box corner; moments are about centroidal axes. `ixx` integrates squared **y** distance.
Keep units consistent. `f32` can lose small dimensions at large scales. Boxes and I sections have sharp corners, without fillets or taper.

## Related

[Elastic and plastic section modulus](section-modulus-and-plastic-section-modulus.md) · [Polygon and composite sections](moment-of-inertia-of-polygons-and-composite-sections.md) · [Shift and principal axes](principal-axes-and-parallel-axis-theorem.md)
