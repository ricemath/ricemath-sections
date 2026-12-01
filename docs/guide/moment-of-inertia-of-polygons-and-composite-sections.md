# Compute moment of inertia of polygons and composite sections

Compute area (L²), centroid (L) and area moment of inertia (L⁴) with Green's theorem for a simple polygon, or the parallel-axis theorem for weighted parts in `Composite`. Use a negative weight for a hole and a modular ratio for a transformed section.

## Subtract a hole from a polygon section

```rust
fn main() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Composite, Rectangle, Shape, polygon};
    let outline = [[0.0_f64, 0.0], [6.0, 0.0], [6.0, 4.0], [0.0, 4.0]]; // mm
    let outer = polygon(&outline)?;
    let hole = Rectangle::new(2.0, 2.0)?.section()?; // mm
    let mut parts = Composite::new();
    parts.add(&outer, 0.0, 0.0, 0.0, 1.0)?;
    parts.add(&hole, 2.0, 1.0, 0.0, -1.0)?; // dx, dy in mm; angle in radians
    let s = parts.section()?;
    println!(
        "A={} mm², centroid=({}, {}) mm, Ixx={} mm⁴",
        s.area, s.cx, s.cy, s.ixx
    );
    assert!((s.area - (outer.area - hole.area)).abs() < 1e-12);
    assert!((s.ixx - (outer.ixx - hole.ixx)).abs() < 1e-12);
    Ok(())
}
```

## Supply valid vertices and parts

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| `vertices` | L per coordinate | at least 3, finite, simple boundary in either order | `TooFewVertices` or `InvalidInput`; self-intersection unchecked |
| Polygon area | L² | nonzero | `ZeroArea` |
| Hole rectangle `width`, `height` | L | finite, greater than 0 | `InvalidInput` |
| `part` | mixed section units | a computed `Section` in the same units | no geometry/overlap check |
| `dx`, `dy`, `angle` | L, L, rad | finite | `InvalidInput` |
| `weight` | dimensionless | finite, nonzero | `InvalidInput` |
| Composite parts and weighted area | count, L² | at least one part, total weighted area greater than 0 | `ZeroArea` |

## Handle errors and geometry assumptions

Propagate errors with `?`. Correct vertex count, finite inputs or zero area when matching the named errors. For `OutOfRange` (a nonfinite result or positive result below the smallest normal value), rescale or use `f64` and retry. The closing polygon edge is implicit. Parts are turned about their own frame's origin, then translated; the angle is not a turn about the centroid. Place holes inside solid parts. Positive overlaps are counted twice; the accumulator does not compute a geometric union.

## Read accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives largest route O error / row tolerance ratios:

| Item | f64 | f32 |
| --- | --- | --- |
| polygon | 1.788e-1 | 2.115e-1 |
| composite | 9.038e-2 | 7.480e-2 |

A ratio of 1 is the fixture limit, not a percentage error; see [validation](../validation/README.md), [polygon spec](../../spec/polygon.yaml) and [composite spec](../../spec/composite.yaml). Keep one length unit. `f32` can lose small vertex differences at large offsets; move the origin before rounding, or use `f64`. Both APIs keep the caller's frame and return centroidal moments. Composite bounds use positive-weight parts; composite plastic moduli are absent.

## Related

[Polygon plastic moduli](section-modulus-and-plastic-section-modulus.md) · [Shift and rotate moments](principal-axes-and-parallel-axis-theorem.md) · [Standard shapes](area-centroid-and-moment-of-inertia-of-standard-shapes.md)
