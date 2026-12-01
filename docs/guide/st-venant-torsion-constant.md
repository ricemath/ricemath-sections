# Compute the St. Venant torsion constant

Compute the St. Venant torsion constant J (L⁴) with closed forms, the rectangle series, or Bredt's thin-wall formula for a single closed tube; use the open-section approximation for thin open walls.
These torsion formulas are cited to Timoshenko and Goodier in the crate's specs (`read: none`).

## Compute a rectangle and a thin closed tube

```rust
fn main() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{torsion_rectangle, torsion_thin_wall_closed};
    let j = torsion_rectangle(4.0_f64, 2.0)?; // solid rectangle, mm
    let segments = [[4.0_f64, 0.01], [2.0, 0.01], [4.0, 0.01], [2.0, 0.01]];
    let tube = torsion_thin_wall_closed(4.0 * 2.0, &segments)?; // mid-line area, mm²
    println!("Rectangle J={j} mm⁴; thin tube J={tube} mm⁴");
    assert!(j > 0.0);
    assert!((j - torsion_rectangle(2.0, 4.0)?).abs() < 1e-12);
    assert!((tube - 4.0 * 8.0 * 8.0 / (12.0 / 0.01)).abs() < 1e-12);
    Ok(())
}
```

## Choose a formula and its inputs

All scalar dimensions and segment entries must be finite and greater than zero; invalid inputs return `InvalidInput`.

| Function | Inputs and units | Additional valid range | Outside range |
| --- | --- | --- | --- |
| `torsion_circle` | full diameter (L) | none | `InvalidInput` |
| `torsion_hollow_circle` | outer diameter, thickness (L) | `2 * thickness < diameter` | `InvalidInput` |
| `torsion_ellipse` | full width, height (L) | none | `InvalidInput` |
| `torsion_equilateral_triangle` | side (L) | equilateral geometry | geometry not checked |
| `torsion_rectangle` | width, height (L) | either side order | `InvalidInput` |
| `torsion_thin_wall_closed` | enclosed mid-line area (L²), `[length, thickness]` segments (L) | nonempty, single closed thin tube | empty: `InvalidInput`; thinness/closure unchecked |
| `torsion_thin_wall_open_approx` | `[length, thickness]` segments (L) | nonempty, thin open walls | empty: `InvalidInput`; thinness unchecked |

## Handle errors and thin-wall assumptions

Use `?`, or match `InvalidInput` to fix the named parameter. For `OutOfRange` (nonfinite or below the smallest normal result), rescale lengths or use `f64` and retry.
Bredt's formula is `4 A² / sum(length / thickness)`, with area and lengths measured at the wall mid-line. The open approximation is `sum(length * thickness³) / 3`.
These APIs do not enforce a thickness ratio. Their numerical validation does not bound the error from using a thin-wall model for thick walls.

## Read accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives largest route O error / row tolerance ratios (1 is the fixture limit, not a percentage error):

| Item (prefix `torsion_`) | f64 | f32 |
| --- | --- | --- |
| circle | 3.611e-2 | 2.409e-2 |
| hollow_circle | 3.058e-2 | 1.626e-2 |
| ellipse | 2.740e-2 | 2.730e-2 |
| equilateral_triangle | 2.753e-2 | 1.601e-2 |
| rectangle | 4.612e-2 | 8.953e-2 |
| thin_wall_closed | 0.000e0 | 1.221e-2 |
| thin_wall_open_approx | 2.289e-2 | 1.092e-2 |

See [validation](../validation/README.md), the [rectangle series](../../spec/torsion_rectangle.yaml) and [Bredt formula](../../spec/torsion_thin_wall_closed.yaml). Zero observed error is not a general exactness claim.
Keep one length unit, full axes distinct from semiaxes, and `f32` range limits in mind: J scales with the fourth power of length.
`Section::polar` is `ixx + iyy`; it is not generally the torsion constant. The crate gives no warping constant or shear area.

## Related

[Area moments of standard shapes](area-centroid-and-moment-of-inertia-of-standard-shapes.md) · [Principal moments](principal-axes-and-parallel-axis-theorem.md) · [Function index](../../README.md#polygon-torsion-and-transform-functions)
