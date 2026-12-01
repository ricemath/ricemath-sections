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

## Status: release 0.1 is ready for the owner, nothing published

All items of release 0.1 are written and checked. The version is 0.1.0. Nothing is on crates.io yet; the
crate has `publish = false`. The owner does the first publish (`docs/release-checklist-0.1.md`).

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

Every item is also re-exported at the crate root. "Plastic moduli" names the plastic section moduli that the
item gives; "none" means that the result holds `None`, and "-" means that the item has no such result. The
two ratio columns are `max_ratio` of `docs/validation-report.json`: the largest route O error of the fixture
rows as a fraction of the tolerance of the row (1 is the limit). Where an item has two fixture sets
(`IShape`, `Angle`), the larger value is given. The transform rules have no fixture rows of their own.

| Item | Module | Kind | Plastic moduli | Max ratio f64 | Max ratio f32 |
|---|---|---|---|---|---|
| `Rectangle` | `basic` | shape type | `zpx`, `zpy` | 3.100e-2 | 3.344e-2 |
| `Circle` | `basic` | shape type | `zpx`, `zpy` | 5.960e-2 | 3.448e-2 |
| `HollowCircle` | `basic` | shape type | `zpx`, `zpy` | 4.697e-2 | 5.057e-2 |
| `HollowRectangle` | `hollow_box_ellipse` | shape type | `zpx`, `zpy` | 7.184e-2 | 6.423e-2 |
| `Ellipse` | `hollow_box_ellipse` | shape type | `zpx`, `zpy` | 3.082e-2 | 3.232e-2 |
| `HollowEllipse` | `hollow_box_ellipse` | shape type | `zpx`, `zpy` | 3.729e-2 | 3.078e-2 |
| `Triangle` | `straight` | shape type | `zpx` | 5.333e-2 | 4.478e-2 |
| `Trapezoid` | `straight` | shape type | `zpx`, `zpy` | 4.742e-2 | 5.064e-2 |
| `RegularPolygon` | `straight` | shape type | none | 9.375e-2 | 4.901e-2 |
| `CircularSector` | `circular` | shape type | `zpy` | 1.623e-1 | 1.045e-1 |
| `Semicircle` | `circular` | shape type | `zpy` | 9.533e-2 | 5.677e-2 |
| `CircularSegment` | `segment` | shape type | `zpy` | 1.639e-1 | 1.724e-1 |
| `IShape` | `i_shape` | shape type | `zpx`, `zpy` | 6.347e-2 | 7.456e-2 |
| `Channel` | `channel_tee` | shape type | `zpx`, `zpy` | 5.659e-2 | 7.666e-2 |
| `Tee` | `channel_tee` | shape type | `zpx`, `zpy` | 7.013e-2 | 1.702e-1 |
| `Angle` | `angle_z` | shape type | `zpx`, `zpy` | 5.804e-2 | 7.206e-2 |
| `ZShape` | `angle_z` | shape type | `zpx`, `zpy` | 6.339e-2 | 5.645e-2 |
| `Composite` | `composite` | shape type | none | 1.087e-1 | 1.049e-1 |
| `polygon` | `polygon` | function | none | 1.788e-1 | 2.115e-1 |
| `polygon_plastic` | `plastic` | function | `zpx`, `zpy` | 1.788e-1 | 2.017e-1 |
| `torsion_circle` | `torsion` | function | - | 3.611e-2 | 2.409e-2 |
| `torsion_hollow_circle` | `torsion` | function | - | 3.058e-2 | 1.626e-2 |
| `torsion_ellipse` | `torsion` | function | - | 2.740e-2 | 2.730e-2 |
| `torsion_equilateral_triangle` | `torsion` | function | - | 2.753e-2 | 1.601e-2 |
| `torsion_rectangle` | `torsion` | function | - | 4.612e-2 | 8.953e-2 |
| `torsion_thin_wall_closed` | `torsion` | function | - | 0.000e0 | 1.221e-2 |
| `torsion_thin_wall_open_approx` | `torsion` | function | - | 2.289e-2 | 1.092e-2 |
| `shift` | `transform` | function | - | - | - |
| `rotate` | `transform` | function | - | - | - |
| `principal` | `transform` | function | - | - | - |

## C library

The C library `capi/` gives every function to C with the bits of the Rust result. It uses `unsafe` only at the C
boundary; the Rust crate has none. It is not published; see [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The module `wasm/` and the JavaScript wrapper `wasm/js/` give the section functions to Node and browsers, with the bits of the native build. The JavaScript wrapper is not published. See [docs/wasm.md](docs/wasm.md).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to check it.

Development cycle 2 (dev-002) starts from the dev-001 close-out (3f6b759adceb).
