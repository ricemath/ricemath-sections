# ricemath-sections

Geometric properties of cross sections for structural and mechanical work, in Rust for `f32` and `f64`:
area, centroid, second moments of area, product of inertia, principal axes, radii of gyration, elastic and
plastic section moduli, and St. Venant torsion constants. For standard shapes (rectangle, circle, pipe, box,
ellipse, triangle, trapezoid, regular polygon, sector, segment, I, channel, tee, angle, Z), for any simple
polygon, and for composite sections of such parts. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

The crate gives geometry only. It has no shape database, no design code check, no material data and no
units: give all lengths in one unit, and the results are in that unit (area in unit^2, moduli in unit^3,
second moments and torsion constants in unit^4). A result is not a design. The user is responsible for the
use of a result.

## Status: started, nothing published

The repository is seeded: the shared API, the transform rules (`shift`, `rotate`, `principal`), the shapes
`Rectangle`, `Circle` and `HollowCircle`, the fixtures of every planned item and the gate. The SkyBuild
factory writes the other items row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

```rust
use ricemath_sections::{Error, Rectangle, Shape};

fn main() -> Result<(), Error> {
    // A 100 mm x 200 mm rectangle; lengths in mm.
    let s = Rectangle::new(100.0_f64, 200.0)?.section()?;
    assert_eq!(s.area, 20_000.0);
    assert_eq!((s.cx, s.cy), (50.0, 100.0));
    assert_eq!(s.zpx, Some(1_000_000.0)); // b h^2 / 4, in mm^3
    Ok(())
}
```

Every item is checked against its closed form at 60 digits (mpmath), against a second calculation that does
not use the closed form (polygon sums of the outline, boundary integrals, a stress function, a direct
series), and by properties (the parallel-axis rule, a turn of the axes, a shape cut into parts, a hollow
shape as outer minus inner, the scale of every result).

## Items

The release row fills this table (item, source, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to check it.
