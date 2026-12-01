# Find principal axes and apply the parallel-axis theorem

Use `principal`, `rotate` and `shift` to compute principal second moments of area (L⁴), turn axes (radians), and apply the parallel-axis theorem to area moments of inertia (L⁴). The rotation uses Mohr's circle relations; input moments must share an origin and length unit.

## Shift centroidal moments and find principal axes

```rust
fn main() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Moments, Rectangle, Shape, principal, rotate, shift};
    let s = Rectangle::new(4.0_f64, 2.0)?.section()?; // mm
    let m = Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: s.ixy,
    };
    let moved = shift(m, s.area, 0.0, 3.0); // centroid 3 mm above new x axis
    let p = principal(m);
    let aligned = rotate(m, p.theta);
    println!(
        "Shifted Ixx={} mm⁴; I1={}, I2={} mm⁴; angle={} rad",
        moved.ixx, p.i1, p.i2, p.theta
    );
    assert!((moved.ixx - (m.ixx + s.area * 3.0 * 3.0)).abs() < 1e-12);
    assert!(aligned.ixy.abs() < 1e-12);
    Ok(())
}
```

## Supply moments in a common frame

| Input | Unit | Valid use | Outside range |
| --- | --- | --- | --- |
| `Moments { ixx, iyy, ixy }` | L⁴ | finite moments about one origin; centroidal for `shift` | unchecked arithmetic |
| `area` to `shift` | L² | finite, positive area | unchecked arithmetic |
| `dx`, `dy` to `shift` | L | finite centroid offsets measured from the new origin | unchecked arithmetic |
| `angle` to `rotate` | rad | finite, counterclockwise axes turn | unchecked arithmetic |
| Rectangle `width`, `height` | L | finite, greater than 0 | `InvalidInput` |

## Handle unchecked transforms

The transforms return values directly, without `Result` or input checks. NaN, infinity and overflow can propagate into their fields; check inputs and results with `is_finite()` when needed. The shape constructor and `section()` in the example use `?`: correct `InvalidInput`, or rescale/use `f64` for `OutOfRange`. `shift` takes centroidal moments to parallel axes; do not pass already shifted moments as centroidal data.

## Read accuracy and avoid pitfalls

The [validation report](../validation-report.json) has no separate fixture rows or measured error ratios for `shift`, `rotate` or `principal`. They are checked by transform properties; principal results also appear in shape fixture replay. The example's rectangle reference set has largest error / row tolerance ratios 3.100e-2 (`f64`) and 3.344e-2 (`f32`); those are not separate transform accuracy bounds. See the [shift](../../spec/shift.yaml), [rotate](../../spec/rotate.yaml) and [principal](../../spec/principal.yaml) specs and [validation](../validation/README.md). `i1` is the larger moment; `theta` lies in (-pi/2, pi/2]. Nearly equal principal moments make the angle ill-conditioned. With equal diagonal moments and zero product, the angle is zero by convention. `rotate(m, a)` turns the axes; use `-a` for an area turned in a fixed frame. Keep radians distinct from degrees and keep all lengths in one unit. `f32` loses more information when nearly equal moments are subtracted; prefer `f64` for such inputs.

## Related

[Centroidal shape moments](area-centroid-and-moment-of-inertia-of-standard-shapes.md) · [Composite sections](moment-of-inertia-of-polygons-and-composite-sections.md) · [Section modulus](section-modulus-and-plastic-section-modulus.md)
