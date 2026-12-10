# ricemath-sections

`ricemath-sections` calculates properties of beam and shaft cross sections for structural and mechanical engineers and scientists.
It gives area, centroid, second moment of area (area moment of inertia), principal axes and radius of gyration.
It also gives elastic and plastic section modulus and the St. Venant torsion constant J.
The methods are closed forms, Green's theorem for polygons, the parallel-axis theorem and Bredt's thin-wall formulas.

- `no_std` without the default feature `std`.
- No memory allocation.
- No unsafe code in the default build.
- `f32` and `f64`.
- The same result bits on every platform.
- One dependency: `libm`.
- Geometry only: no shape database, no design code check and no material data.

The crate has no fixed units.
Give all lengths in one length unit `L`.
Areas are in L², and section moduli are in L³.
Second moments and torsion constants are in L⁴, and angles are in radians.
A result is not a design.
You are responsible for the use of a result.

## Install

```sh
cargo add ricemath-sections
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-sections = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates the properties of an I beam section.

```rust
use ricemath_sections::{Error, IShape, Shape};

fn main() -> Result<(), Error> {
    // Depth 10, flange width 6, flange thickness 1, web thickness 0.5 (one length unit).
    let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
    assert!((s.area - 16.0).abs() < 1e-12); // L^2
    assert!((s.ixx - 3184.0 / 12.0).abs() < 1e-9); // L^4
    assert!((s.zx_top - s.ixx / 5.0).abs() < 1e-9); // L^3
    assert!(s.zpx.is_some_and(|z| (z - 62.0).abs() < 1e-9)); // L^3
    Ok(())
}
```

To find a task, see the [guide index and function map](docs/guide/index.md).

## What you can calculate

- [Area, centroid and moment of inertia of standard shapes](docs/guide/area-centroid-and-moment-of-inertia-of-standard-shapes.md): rectangle, circle, pipe, box, ellipse, triangle, trapezoid, regular polygon, sector, segment, I, channel, tee, angle, Z.
- [Elastic and plastic section modulus](docs/guide/section-modulus-and-plastic-section-modulus.md): `zx`, `zy`, `zpx`, `zpy` and the equal-area (plastic neutral) axes.
- [Moment of inertia of a polygon or a composite section](docs/guide/moment-of-inertia-of-polygons-and-composite-sections.md): any simple polygon, holes, and parts weighted by a modular ratio.
- [Principal axes and the parallel-axis theorem](docs/guide/principal-axes-and-parallel-axis-theorem.md): shift, rotate and principal second moments (Mohr's circle relations).
- [St. Venant torsion constant](docs/guide/st-venant-torsion-constant.md): solid and hollow circle, ellipse, equilateral triangle, rectangle, closed and open thin-walled sections.

## Function index

You can use each function below from the crate root. `L` is your length unit. `T` is `f32` or `f64`.

### Shape constructors

Each constructor returns `Result<Self, Error>`.
Call `section()` (trait `Shape`) on the value to get a [`Section`](#section-fields).

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `Rectangle::new` | rectangle; `section()` in L, L², L³, L⁴ | `width`, `height` (L) | `zpx`, `zpy` given |
| `Circle::new` | solid circle | `diameter` (L) | `zpx`, `zpy` given |
| `HollowCircle::new` | pipe (circular tube) | outer `diameter`, wall `thickness` (L) | `zpx`, `zpy` given |
| `HollowRectangle::new` | box section (rectangular tube) | `width`, `height`, `thickness` (L) | sharp corners |
| `Ellipse::new` | solid ellipse | full axes `width`, `height` (L) | `zpx`, `zpy` given |
| `HollowEllipse::new` | elliptical tube | `width`, `height`, `inner_width`, `inner_height` (L) | concentric |
| `Triangle::new` | triangle | `base`, `height`, `apex_offset` (L) | `zpx` only |
| `Trapezoid::new` | isosceles trapezoid | `bottom_width`, `top_width`, `height` (L) | `zpx`, `zpy` given |
| `RegularPolygon::new` | regular polygon | `sides` (count, at least 3), `circumradius` (L) | no plastic moduli |
| `CircularSector::new` | circular sector | `radius` (L), `half_angle` (rad, at most pi) | `zpy` only |
| `Semicircle::new` | semicircle, flat side down | `diameter` (L) | `zpy` only |
| `CircularSegment::new` | circular segment (chord and arc) | `radius` (L), `half_angle` (rad, at most pi) | `zpy` only |
| `IShape::new` | I section, unequal flanges | `depth`, `top_width`, `top_thickness`, `bottom_width`, `bottom_thickness`, `web_thickness` (L) | no fillets or taper |
| `IShape::symmetric` | I section, equal flanges | `depth`, `flange_width`, `flange_thickness`, `web_thickness` (L) | no fillets or taper |
| `Channel::new` | channel (C section) | `depth`, `flange_width`, `flange_thickness`, `web_thickness` (L) | web on the left |
| `Tee::new` | T section | `depth`, `flange_width`, `flange_thickness`, `web_thickness` (L) | flange on top |
| `Angle::new` | angle (L section) | `leg_x`, `leg_y`, `thickness` (L) | `ixy` is negative |
| `Angle::equal` | equal-leg angle | `leg`, `thickness` (L) | `ixy` is negative |
| `ZShape::new` | Z section, equal flanges | `depth`, `flange_width`, `flange_thickness`, `web_thickness` (L) | `ixy` is positive |
| `Composite::new` | empty composite section | none | also `Default` |

### Methods

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `Shape::section` | `Result<Section<T>, Error>` (L, L², L³, L⁴, rad) | a shape | every shape type above |
| `Composite::add` | `Result<(), Error>` | `part` (`&Section`), `dx`, `dy` (L), `angle` (rad), `weight` (no unit) | weight 1 solid, -1 hole, other: modular ratio |
| `Composite::section` | `Result<Section<T>, Error>` (L, L², L³, L⁴, rad) | the added parts | no plastic moduli |

Shape types also have read functions with the names of their dimensions.
For example, `width()` and `thickness()` are in L, and `half_angle()` is in radians.

### Polygon, torsion and transform functions

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `polygon` | `Section`: area (L²), centroid (L), second moments (L⁴), elastic moduli (L³) | `vertices` `[[x, y]]` (L) | Green's theorem; simple polygon; no plastic moduli |
| `polygon_plastic` | `Plastic`: `zpx`, `zpy` (L³), `x_pna`, `y_pna` (L) | `vertices` `[[x, y]]` (L) | plastic neutral axes by bisection |
| `torsion_circle` | torsion constant J (L⁴) | `diameter` (L) | solid circle |
| `torsion_hollow_circle` | J (L⁴) | `diameter`, `thickness` (L) | pipe |
| `torsion_ellipse` | J (L⁴) | full axes `width`, `height` (L) | solid ellipse |
| `torsion_equilateral_triangle` | J (L⁴) | `side` (L) | solid triangle |
| `torsion_rectangle` | J (L⁴) | `width`, `height` (L) | series solution |
| `torsion_thin_wall_closed` | J (L⁴) | `enclosed_area` (L²), `segments` `[[length, thickness]]` (L) | Bredt formula, single closed tube |
| `torsion_thin_wall_open_approx` | J (L⁴) | `segments` `[[length, thickness]]` (L) | approximation: sum of length × thickness³ / 3 |
| `shift` | `Moments` `ixx`, `iyy`, `ixy` (L⁴) | centroidal `Moments` (L⁴), `area` (L²), `dx`, `dy` (L) | parallel-axis theorem |
| `rotate` | `Moments` about turned axes (L⁴) | `Moments` (L⁴), `angle` (rad, counterclockwise) | axes turn, not the area |
| `principal` | `Principal`: `i1`, `i2` (L⁴), `theta` (rad) | `Moments` (L⁴) | principal second moments |

The root also has the types `Section`, `Plastic`, `Moments`, `Principal` and `Error`.
It has the traits `Shape` and `Float`, and the constant `VERSION`.
Batch functions for many polygons or rectangles are in the module `batch`, not at the root.

## Section fields

| Fields | Meaning | Unit |
|---|---|---|
| `area` | area | L² |
| `cx`, `cy` | centroid | L |
| `ixx`, `iyy`, `ixy` | second moments and product of inertia about centroidal axes | L⁴ |
| `polar` | polar second moment `ixx + iyy` (not the torsion constant) | L⁴ |
| `i1`, `i2` | principal second moments | L⁴ |
| `theta` | angle of the `i1` axis | rad |
| `rx`, `ry`, `r1`, `r2` | radii of gyration | L |
| `c_left`, `c_right`, `c_bottom`, `c_top` | extreme fibre distances to the bounding box | L |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | elastic section moduli | L³ |
| `zpx`, `zpy` | plastic section moduli, `Option`; `None` where the crate has no closed form | L³ |

The lower-left corner of the bounding box of a standard shape is at the origin.

## Handle invalid dimensions and other errors

A function that can fail returns `Result<_, Error>`.

| Error | Returned when | Returned by |
|---|---|---|
| `InvalidInput { name, reason }` | an input is NaN, infinite, not greater than 0 where it must be, or in a wrong relation to another input (for example a wall too thick) | constructors, torsion functions, `polygon`, `polygon_plastic`, `Composite::add` |
| `TooFewVertices { count }` | a polygon has fewer than 3 vertices | `polygon`, `polygon_plastic` |
| `ZeroArea` | the computed area is 0, or a composite has no part or a weighted area not greater than 0 | `polygon`, `polygon_plastic`, `Composite::section` |
| `OutOfRange { name }` | a result is not finite, or a positive result is below the smallest normal value of `T` | `section()`, `Composite::section`, torsion functions, `polygon`, `polygon_plastic` |

`apex_offset` only needs to be finite.
The inputs `dx`, `dy` and `angle` of `Composite::add` also only need to be finite.
Polygon vertices go around the boundary in either direction.
The closing edge is implied.
The crate does not check for self-intersection.
`shift`, `rotate` and `principal` return no `Result`.
They do not check inputs, and they do not panic.

```rust
use ricemath_sections::{Error, Rectangle, Shape, polygon};

fn main() {
    let bad = Rectangle::new(-1.0_f64, 2.0);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "width", .. })));
    let two = polygon(&[[0.0_f64, 0.0], [1.0, 0.0]]);
    assert!(matches!(two, Err(Error::TooFewVertices { count: 2 })));
    let line = polygon(&[[0.0_f64, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    assert!(matches!(line, Err(Error::ZeroArea)));
    let huge = Rectangle::new(1e30_f32, 1e30).and_then(|r| r.section());
    assert!(matches!(huge, Err(Error::OutOfRange { .. })));
}
```

## Number types and `no_std`

The types and functions are generic over `Float`.
`f32` and `f64` implement `Float`.
The type of the inputs sets the type of the results.

The crate is `no_std` without the default feature `std`, and it allocates nothing.
The only dependency is `libm`.
All transcendental math goes through `libm`, so the results have the same bits on every platform.
The default build forbids unsafe code.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) covers 29 reference sets.
The sets have 669 `f64` rows and 669 `f32` rows in total.
Of these rows, 346 `f64` rows and 398 `f32` rows must return an error.
`max_ratio` is the largest route O error as a fraction of the row tolerance, and 1 is the limit.
The largest `max_ratio` is 0.1788 for `f64` and 0.2115 for `f32`.

- Route O is the closed form at 60 digits (mpmath).
- Route S is a second calculation without the closed form.
- Route P checks properties: parallel axis, turned axes and cut parts.

`shift`, `rotate` and `principal` have no fixture rows of their own.
See [docs/validation/](docs/validation/README.md).

## Batch API and SIMD

`batch::polygon_batch` calculates many polygons of one vertex count in vertex-major layout.
`batch::rectangle_batch` calculates many rectangle sections in one call.
Both functions take input and output slices, and they report layout errors with `BatchError`.
The results have the same bits as `polygon` and `Rectangle::section`.

The default build uses scalar kernels and forbids unsafe code.
To enable the optional SIMD kernels, run `cargo add ricemath-sections --features simd`.
The unsafe architecture intrinsics compile only with the `simd` feature.

With `simd`, the crate has these kernels:

- x86-64-v3 AVX2, selected at run time.
- aarch64 NEON.
- Scalar on other targets and in `no_std`.

With `simd`, set `RICEMATH_SECTIONS_BATCH_KERNEL=scalar` to force the scalar kernel.
See the [measured benchmarks](docs/benchmarks.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. Status: partial. See [docs/python.md](docs/python.md).
The Python package is `pyrmathsections` on PyPI (`pip install pyrmathsections`).

### C

The repository of this crate also contains a binding over the Rust crate for C. Status: partial. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the Rust crate for WebAssembly and JavaScript. Status: partial. See [docs/wasm.md](docs/wasm.md).
Install it from npm with `npm install @ricemath/sections`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a port for Go. Status: partial. See [docs/go.md](docs/go.md).

```sh
go get ricemath.com/sections@latest
```

See https://pkg.go.dev/ricemath.com/sections.

### Perl

The repository of this crate also contains a binding over the C library for Perl. Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel (Office add-in). Status: partial. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in). Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

In the table, "none" means that no source text was read.
The crate records no page or equation locator for such a source.

| Source | Used for | Read state |
|---|---|---|
| Textbook mechanics of materials (for example Gere and Goodno, *Mechanics of Materials*; Pilkey, *Formulas for Stress, Strain, and Structural Matrices*) | shapes, composite sections, transform rules | none |
| Timoshenko, S. P. and Goodier, J. N., *Theory of Elasticity* | torsion: Prandtl stress function, rectangle series, Bredt thin-wall formulas | none |
| Green's theorem in the plane (textbook calculus) | `polygon`, `polygon_plastic` | none |

The citations are in `spec/*.yaml`.

Licence: MIT OR Apache-2.0.
See `NOTICE` for the third-party material that checks the crate.
