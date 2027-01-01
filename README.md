# ricemath-sections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

`ricemath-sections` is a Rust crate with these features:

- `no_std` without the default feature `std`.
- No memory allocation.
- No unsafe code in the default build.
- `f32` and `f64`.
- The same result bits on every platform.
- Two dependencies: `libm` and the shared number crate `ricemath-core` (alias `num_core`), whose `Measured` type is shared by the ricemath libraries.
- Geometry only: no shape database, no design code check and no material data.

A result is not a design. You are responsible for the use of a result.

## Install

Run this command in your project:

```sh
cargo add ricemath-sections
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-sections = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

- Rust version: 1.85 or newer (edition 2024).
- Platforms: the tests run on Linux (x86-64, aarch64, riscv64 and s390x), macOS (Apple arm64) and Windows (x86-64, MSVC). The results have the same bits on every platform.
- Import line: `use ricemath_sections::{IShape, Shape};` (name the types and functions that you need).

The same library is also in other languages. Use the Languages line at the top of this page.

- Python: `pip install pyrmathsections` ([guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/python.md)).
- JavaScript: `npm install @ricemath/sections` ([guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/wasm.md)).
- Go: `go get ricemath.com/sections@v0.1.2` ([guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/go.md)).
- Ada: `alr with ricemath_sections`. If the registry does not have this version, build it from source; native Ada 2022 ([source steps](docs/ada.md)).
- Perl: `cpanm Math::RiceMath::Sections` ([guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md)). Perl also provides `torsion_constant_fem`, `warping_constant_fem`, `shear_centre_trefftz`, `shear_areas_pilkey` and `shear_areas_cowper`, with `_f32` twins.
- C, MATLAB and Octave, and Excel: build them from a checkout ([C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md), [Excel add-in](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md), [Excel XLL add-in](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel-xll.md)).

## Quick start

The crate has no fixed units. Give all lengths in one length unit `L`. Areas are in L², and section moduli are in L³. Second moments and torsion constants are in L⁴, and angles are in radians.

This program calculates the properties of an I beam section.

```rust
use ricemath_sections::{Error, IShape, Shape};

fn main() -> Result<(), Error> {
    // Depth 10, flange width 6, flange thickness 1,
    // web thickness 0.5 (one length unit).
    let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
    assert!((s.area - 16.0).abs() < 1e-12); // L^2
    assert!((s.ixx - 3184.0 / 12.0).abs() < 1e-9); // L^4
    assert!((s.zx_top - s.ixx / 5.0).abs() < 1e-9); // L^3
    assert!(s.zpx.is_some_and(|z| (z - 62.0).abs() < 1e-9)); // L^3
    Ok(())
}
```

This program shows each kind of error.

```rust
use ricemath_sections::{Error, Rectangle, Shape, polygon};

fn main() {
    let bad = Rectangle::new(-1.0_f64, 2.0);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput { name: "width", .. })
    ));
    let two = polygon(&[[0.0_f64, 0.0], [1.0, 0.0]]);
    assert!(matches!(two, Err(Error::TooFewVertices { count: 2 })));
    let line = polygon(&[[0.0_f64, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    assert!(matches!(line, Err(Error::ZeroArea)));
    let huge = Rectangle::new(1e30_f32, 1e30).and_then(|r| r.section());
    assert!(matches!(huge, Err(Error::OutOfRange { .. })));
}
```

## Functions

You can use each function below from the crate root, except the batch functions: they are in the module `batch`. `L` is your length unit. `T` is `f32` or `f64`. Each example is the inside of `fn main() -> Result<(), Box<dyn std::error::Error>>`. Its printed result is under it.

### Words to know

- **Cross section:** the flat face that you see when you cut an object straight across.
- **Centroid:** the balance point of a cross section. It is the middle of the area.
- **Second moment of area:** a number that tells how well a shape resists bending. A tall shape has a larger number than a flat shape of the same area. People also call it the moment of inertia.
- **Product of inertia:** a number that tells how lopsided a shape is. It is 0 for a shape that is symmetric about the axes.
- **Principal axes:** the two perpendicular directions in which the second moment is largest and smallest.
- **Radius of gyration:** a length that tells how far the area is spread from an axis.
- **Section modulus (elastic):** the second moment divided by the distance to the outer edge. It tells how much bending the shape can take before the outer edge reaches a given stress.
- **Plastic section modulus:** a section modulus for a beam that has yielded all the way through.
- **Plastic neutral axis:** the line that splits the area into two equal halves.
- **Torsion constant:** a number that tells how well a shape resists twisting. It is not the polar moment.
- **Shear centre:** the point where a sideways load causes no twist.
- **Warping constant:** a number that tells how much a thin open shape bends out of its plane when it twists.
- **Thin-wall:** a shape whose wall is much thinner than the other sizes. Thin-wall formulas are only close for such shapes.
- **Flange and web:** in an I, channel or T shape, the flanges are the wide plates. The web is the plate that joins them.
- **Fillet:** a rounded inside corner.
- **Radian:** a unit of angle. 180 degrees is about 3.14159 radians.
- **Composite section:** a shape made of several parts, for example a steel beam with a concrete slab.
- **f32 and f64:** two number types of the computer. `f64` is more exact. `f32` is smaller.
- **Unit:** the library has no units. Use one length unit for all inputs. Then the area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4. Angles are in radians.

### Function index

| Function | What it does |
|---|---|
| [`Shape::section`](#shapesection) | Gives all the section numbers of a shape that you made. |
| [`Rectangle::new`](#rectanglenew) | Makes a solid rectangle. |
| [`Rectangle::width`](#rectanglewidth) | Tells you the width that the shape stores. |
| [`Rectangle::height`](#rectangleheight) | Tells you the height that the shape stores. |
| [`Circle::new`](#circlenew) | Makes a solid round bar. |
| [`Circle::diameter`](#circlediameter) | Tells you the diameter that the shape stores. |
| [`HollowCircle::new`](#hollowcirclenew) | Makes a round pipe. |
| [`HollowCircle::diameter`](#hollowcirclediameter) | Tells you the outer diameter that the shape stores. |
| [`HollowCircle::thickness`](#hollowcirclethickness) | Tells you the wall thickness that the shape stores. |
| [`HollowRectangle::new`](#hollowrectanglenew) | Makes a rectangular tube with sharp corners. |
| [`HollowRectangle::rounded`](#hollowrectanglerounded) | Makes a rectangular tube with round outer corners. |
| [`Ellipse::new`](#ellipsenew) | Makes a solid oval. |
| [`HollowEllipse::new`](#hollowellipsenew) | Makes an oval tube. |
| [`Triangle::new`](#trianglenew) | Makes a triangle. |
| [`Trapezoid::new`](#trapezoidnew) | Makes a trapezoid with two parallel edges. |
| [`RegularPolygon::new`](#regularpolygonnew) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`CircularSector::new`](#circularsectornew) | Makes a pie slice of a disc. |
| [`CircularSector::annular`](#circularsectorannular) | Makes a pie slice with the middle cut out. |
| [`CircularSector::inner_radius`](#circularsectorinner_radius) | Tells you the inner radius that the shape stores. |
| [`CircularSector::radius`](#circularsectorradius) | Tells you the radius that the shape stores. |
| [`CircularSector::half_angle`](#circularsectorhalf_angle) | Tells you the half angle that the shape stores. |
| [`Semicircle::new`](#semicirclenew) | Makes a half disc. |
| [`Semicircle::diameter`](#semicirclediameter) | Tells you the diameter that the shape stores. |
| [`CircularSegment::new`](#circularsegmentnew) | Makes the cap of a disc that a straight cut leaves. |
| [`CircularSegment::radius`](#circularsegmentradius) | Tells you the radius that the shape stores. |
| [`CircularSegment::half_angle`](#circularsegmenthalf_angle) | Tells you the half angle that the shape stores. |
| [`IShape::new`](#ishapenew) | Makes an I beam whose top and bottom flanges can differ. |
| [`IShape::symmetric`](#ishapesymmetric) | Makes an I beam with two equal flanges. |
| [`IShape::symmetric_filleted`](#ishapesymmetric_filleted) | Makes an equal-flange I beam with rounded inside corners. |
| [`IShape::root_radius`](#ishaperoot_radius) | Tells you the root radius of the fillets that the shape stores. |
| [`IShape::depth`](#ishapedepth) | Tells you the total depth that the shape stores. |
| [`IShape::top_width`](#ishapetop_width) | Tells you the top flange width that the shape stores. |
| [`IShape::top_thickness`](#ishapetop_thickness) | Tells you the top flange thickness that the shape stores. |
| [`IShape::bottom_width`](#ishapebottom_width) | Tells you the bottom flange width that the shape stores. |
| [`IShape::bottom_thickness`](#ishapebottom_thickness) | Tells you the bottom flange thickness that the shape stores. |
| [`IShape::web_thickness`](#ishapeweb_thickness) | Tells you the web thickness that the shape stores. |
| [`IShape::shear_centre_y`](#ishapeshear_centre_y) | Tells you the height of the shear centre above the bottom face. |
| [`IShape::warping_constant`](#ishapewarping_constant) | Tells you how strongly the I beam resists out-of-plane bending when it twists. |
| [`Channel::new`](#channelnew) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`Channel::shear_centre_x`](#channelshear_centre_x) | Tells you where the shear centre of a channel lies. |
| [`Channel::warping_constant`](#channelwarping_constant) | Tells you how strongly the channel resists out-of-plane bending when it twists. |
| [`Tee::new`](#teenew) | Makes a T shape: one flange on top of a stem. |
| [`Tee::shear_centre_y`](#teeshear_centre_y) | Tells you the height of the shear centre of a T shape. |
| [`Angle::new`](#anglenew) | Makes an L-shaped angle with two legs that can differ. |
| [`Angle::equal`](#angleequal) | Makes an L-shaped angle with two equal legs. |
| [`Angle::leg_x`](#angleleg_x) | Tells you the leg length along x that the shape stores. |
| [`Angle::leg_y`](#angleleg_y) | Tells you the leg length along y that the shape stores. |
| [`Angle::thickness`](#anglethickness) | Tells you the thickness that the shape stores. |
| [`Angle::shear_centre`](#angleshear_centre) | Tells you where the shear centre of an angle lies. |
| [`ZShape::new`](#zshapenew) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`ZShape::depth`](#zshapedepth) | Tells you the total depth that the shape stores. |
| [`ZShape::flange_width`](#zshapeflange_width) | Tells you the flange width that the shape stores. |
| [`ZShape::flange_thickness`](#zshapeflange_thickness) | Tells you the flange thickness that the shape stores. |
| [`ZShape::web_thickness`](#zshapeweb_thickness) | Tells you the web thickness that the shape stores. |
| [`ZShape::shear_centre`](#zshapeshear_centre) | Tells you where the shear centre of a Z shape lies. |
| [`ZShape::warping_constant`](#zshapewarping_constant) | Tells you how strongly the Z shape resists out-of-plane bending when it twists. |
| [`polygon`](#polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`polygon_plastic`](#polygon_plastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`Composite::new`](#compositenew) | Starts an empty composite section. |
| [`Composite::add`](#compositeadd) | Adds one part to a composite section, in a place that you choose. |
| [`Composite::section`](#compositesection) | Gives the section numbers of all parts together. |
| [`shift`](#shift) | Moves second moments from the centroid to a parallel axis. |
| [`rotate`](#rotate) | Turns the axes by an angle and gives the new second moments. |
| [`principal`](#principal) | Finds the largest and smallest second moments and the angle of the largest. |
| [`torsion_circle`](#torsion_circle) | Tells you how well a solid round bar resists twisting. |
| [`torsion_hollow_circle`](#torsion_hollow_circle) | Tells you how well a round pipe resists twisting. |
| [`torsion_ellipse`](#torsion_ellipse) | Tells you how well a solid oval bar resists twisting. |
| [`torsion_equilateral_triangle`](#torsion_equilateral_triangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`torsion_rectangle`](#torsion_rectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`torsion_thin_wall_closed`](#torsion_thin_wall_closed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) | Gives a close value for how well a thin open section resists twisting. |
| [`polygon_batch`](#polygon_batch) | Computes many polygons that have the same number of corners in one call. |
| [`rectangle_batch`](#rectangle_batch) | Computes many solid rectangles in one call. |
| [`batch_kernel`](#batch_kernel) | Tells you which code path the batch functions use in this build. |

The root also has the types `Section`, `Plastic`, `Moments`, `Principal` and `Error`.
It has the traits `Shape` and `Float`, and the constant `VERSION`.
Shape types also have read functions with the names of their dimensions. They are in the index above.

To find a task, see the [guide index and function map](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/index.md).

### What you can calculate

- [Area, centroid and moment of inertia of standard shapes](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/area-centroid-and-moment-of-inertia-of-standard-shapes.md): rectangle, circle, pipe, box, ellipse, triangle, trapezoid, regular polygon, sector, segment, I, channel, tee, angle, Z.
- [Elastic and plastic section modulus](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/section-modulus-and-plastic-section-modulus.md): `zx`, `zy`, `zpx`, `zpy` and the equal-area (plastic neutral) axes.
- [Moment of inertia of a polygon or a composite section](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/moment-of-inertia-of-polygons-and-composite-sections.md): any simple polygon, holes, and parts weighted by a modular ratio.
- [Principal axes and the parallel-axis theorem](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/principal-axes-and-parallel-axis-theorem.md): shift, rotate and principal second moments (Mohr's circle relations).
- [St. Venant torsion constant](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/st-venant-torsion-constant.md): solid and hollow circle, ellipse, equilateral triangle, rectangle, closed and open thin-walled sections.

### `Shape::section`

- **In plain words:** Gives all the section numbers of a shape that you made. Use it when you want the area, the centroid, the moments and the moduli.

- **Call:**

  ```rust
  // in impl<T: Float> Shape<T>
  pub fn section(&self) -> Result<Section<T>, Error>
  ```

- **Inputs:**

  - the value (`&self`, no unit): The shape. You call it on a value such as a `Rectangle` or an `IShape`. Limits: a valid shape.

- **Result:** type `Result<Section<T>, Error>`; unit: L², L³, L⁴. A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. Some plastic fields are `None` when this crate has no closed form for the shape.

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `area` | `T` | L² | area |
  | `cx`, `cy` | `T` | L | centroid |
  | `ixx`, `iyy`, `ixy` | `T` | L⁴ | second moments and product of inertia about the centroidal axes |
  | `polar` | `T` | L⁴ | polar second moment `ixx + iyy` (not the torsion constant) |
  | `i1`, `i2` | `T` | L⁴ | principal second moments |
  | `theta` | `T` | rad | angle of the `i1` axis |
  | `rx`, `ry`, `r1`, `r2` | `T` | L | radii of gyration |
  | `c_left`, `c_right`, `c_bottom`, `c_top` | `T` | L | extreme fibre distances to the bounding box |
  | `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | `T` | L³ | elastic section moduli |
  | `zpx`, `zpy` | `Option<T>` | L³ | plastic section moduli; `None` where the crate has no closed form |

  The lower-left corner of the bounding box of a standard shape is at the origin.

  `Error` is described in [Errors](#errors).

- **Errors:** It fails with `OutOfRange` when a result is not a finite number, or is too small for the number type (for example, very large or very small sizes in `f32`).
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::{Rectangle, Shape};

  let s = Rectangle::new(4.0_f64, 2.0)?.section()?;
  println!("area {:.4}, ixx {:.4}, zx_top {:.4}", s.area, s.ixx, s.zx_top);
  ```

  ```text
  area 8.0000, ixx 2.6667, zx_top 2.6667
  ```

- **Method:** Each shape type uses its own closed formula, then a shared step fills the derived fields (principal moments, radii, moduli).

### `Rectangle::new`

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:**

  ```rust
  // in impl<T: Float> Rectangle<T>
  pub fn new(width: T, height: T) -> Result<Rectangle<T>, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): the size along x; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the size along y; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<Rectangle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Rectangle, Shape};

  let s = Rectangle::new(4.0_f64, 2.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 8.0000, ixx 2.6667
  ```

- **Method:** It checks the inputs and stores them.

### `Rectangle::width`

- **In plain words:** Tells you the width that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Rectangle<T>
  pub fn width(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Rectangle;

  let shape = Rectangle::new(4.0_f64, 2.0)?;
  println!("{:?}", shape.width());
  ```

  ```text
  4.0
  ```

- **Method:** It returns the stored value.

### `Rectangle::height`

- **In plain words:** Tells you the height that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Rectangle<T>
  pub fn height(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The height, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Rectangle;

  let shape = Rectangle::new(4.0_f64, 2.0)?;
  println!("{:?}", shape.height());
  ```

  ```text
  2.0
  ```

- **Method:** It returns the stored value.

### `Circle::new`

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:**

  ```rust
  // in impl<T: Float> Circle<T>
  pub fn new(diameter: T) -> Result<Circle<T>, Error>
  ```

- **Inputs:**

  - `diameter` (`T`, unit L): the width of the circle; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<Circle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Circle, Shape};

  let s = Circle::new(10.0_f64)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 78.5398, ixx 490.8739
  ```

- **Method:** It checks the input and stores it.

### `Circle::diameter`

- **In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Circle<T>
  pub fn diameter(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The diameter, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Circle;

  let shape = Circle::new(10.0_f64)?;
  println!("{:?}", shape.diameter());
  ```

  ```text
  10.0
  ```

- **Method:** It returns the stored value.

### `HollowCircle::new`

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:**

  ```rust
  // in impl<T: Float> HollowCircle<T>
  pub fn new(diameter: T, thickness: T) -> Result<HollowCircle<T>, Error>
  ```

- **Inputs:**

  - `diameter` (`T`, unit L): the outer width; a length. Limits: It must be a finite number greater than 0.
  - `thickness` (`T`, unit L): the wall; a length. Limits: It must be a finite number greater than 0.
  - the value (`&self`, no unit): `thickness` must be less than half of `diameter`. Limits: a valid shape.

- **Result:** type `Result<HollowCircle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{HollowCircle, Shape};

  let s = HollowCircle::new(10.0_f64, 1.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 28.2743, ixx 289.8119
  ```

- **Method:** It checks the inputs and stores them.

### `HollowCircle::diameter`

- **In plain words:** Tells you the outer diameter that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> HollowCircle<T>
  pub fn diameter(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The outer diameter, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::HollowCircle;

  let shape = HollowCircle::new(10.0_f64, 1.0)?;
  println!("{:?}", shape.diameter());
  ```

  ```text
  10.0
  ```

- **Method:** It returns the stored value.

### `HollowCircle::thickness`

- **In plain words:** Tells you the wall thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> HollowCircle<T>
  pub fn thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The wall thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::HollowCircle;

  let shape = HollowCircle::new(10.0_f64, 1.0)?;
  println!("{:?}", shape.thickness());
  ```

  ```text
  1.0
  ```

- **Method:** It returns the stored value.

### `HollowRectangle::new`

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:**

  ```rust
  // in impl<T: Float> HollowRectangle<T>
  pub fn new(
      width: T,
      height: T,
      thickness: T,
  ) -> Result<HollowRectangle<T>, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): the outer size along x; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the outer size along y; a length. Limits: It must be a finite number greater than 0.
  - `thickness` (`T`, unit L): the wall; a length. Limits: It must be a finite number greater than 0.
  - the value (`&self`, no unit): `thickness` must be less than half of `width` and less than half of `height`. Limits: a valid shape.

- **Result:** type `Result<HollowRectangle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{HollowRectangle, Shape};

  let s = HollowRectangle::new(10.0_f64, 6.0, 1.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 28.0000, ixx 137.3333
  ```

- **Method:** It checks the inputs and stores them.

### `HollowRectangle::rounded`

- **In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:**

  ```rust
  // in impl<T: Float> HollowRectangle<T>
  pub fn rounded(
      width: T,
      height: T,
      thickness: T,
      outer_radius: T,
  ) -> Result<HollowRectangle<T>, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): the outer size along x; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the outer size along y; a length. Limits: It must be a finite number greater than 0.
  - `thickness` (`T`, unit L): the wall; a length. Limits: It must be a finite number greater than 0.
  - `outer_radius` (`T`, unit L): the radius of the outer corners; a length. Limits: It must be a finite number greater than 0.
  - the value (`&self`, no unit): `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`. Limits: a valid shape.

- **Result:** type `Result<HollowRectangle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness, outer_radius). Also fails when `outer_radius` is not greater than `thickness`, or not less than half of both outer sizes.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{HollowRectangle, Shape};

  let s = HollowRectangle::rounded(10.0_f64, 6.0, 1.0, 2.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 25.4248, ixx 117.2058
  ```

- **Method:** It checks the inputs and stores them.

### `Ellipse::new`

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:**

  ```rust
  // in impl<T: Float> Ellipse<T>
  pub fn new(width: T, height: T) -> Result<Ellipse<T>, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): the full size along x; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the full size along y; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<Ellipse<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Ellipse, Shape};

  let s = Ellipse::new(8.0_f64, 4.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 25.1327, ixx 25.1327
  ```

- **Method:** It checks the inputs and stores them.

### `HollowEllipse::new`

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:**

  ```rust
  // in impl<T: Float> HollowEllipse<T>
  pub fn new(
      width: T,
      height: T,
      inner_width: T,
      inner_height: T,
  ) -> Result<HollowEllipse<T>, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): the outer size along x; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the outer size along y; a length. Limits: It must be a finite number greater than 0.
  - `inner_width` (`T`, unit L): the inner size along x; a length. Limits: less than `width`; It must be a finite number greater than 0.
  - `inner_height` (`T`, unit L): the inner size along y; a length. Limits: less than `height`; It must be a finite number greater than 0.

- **Result:** type `Result<HollowEllipse<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{HollowEllipse, Shape};

  let s = HollowEllipse::new(8.0_f64, 4.0, 6.0, 2.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 15.7080, ixx 22.7765
  ```

- **Method:** It checks the inputs and stores them.

### `Triangle::new`

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:**

  ```rust
  // in impl<T: Float> Triangle<T>
  pub fn new(
      base: T,
      height: T,
      apex_offset: T,
  ) -> Result<Triangle<T>, Error>
  ```

- **Inputs:**

  - `base` (`T`, unit L): the bottom edge; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the height; a length. Limits: It must be a finite number greater than 0.
  - `apex_offset` (`T`, no unit): the sideways position of the top point. Limits: any finite number.

- **Result:** type `Result<Triangle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Shape, Triangle};

  let s = Triangle::new(6.0_f64, 4.0, 1.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 12.0000, ixx 10.6667
  ```

- **Method:** It checks the inputs and stores them.

### `Trapezoid::new`

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:**

  ```rust
  // in impl<T: Float> Trapezoid<T>
  pub fn new(
      bottom_width: T,
      top_width: T,
      height: T,
  ) -> Result<Trapezoid<T>, Error>
  ```

- **Inputs:**

  - `bottom_width` (`T`, unit L): the bottom edge; a length. Limits: It must be a finite number greater than 0.
  - `top_width` (`T`, unit L): the top edge; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the height; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<Trapezoid<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Shape, Trapezoid};

  let s = Trapezoid::new(8.0_f64, 4.0, 3.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 18.0000, ixx 13.0000
  ```

- **Method:** It checks the inputs and stores them.

### `RegularPolygon::new`

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:**

  ```rust
  // in impl<T: Float> RegularPolygon<T>
  pub fn new(
      sides: u32,
      circumradius: T,
  ) -> Result<RegularPolygon<T>, Error>
  ```

- **Inputs:**

  - `sides` (`u32`, no unit): the number of sides, a whole number of 3 or more. Limits: no further limit.
  - `circumradius` (`T`, unit L): the distance from the middle to a corner; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<RegularPolygon<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{RegularPolygon, Shape};

  let s = RegularPolygon::new(6, 2.0_f64)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 10.3923, ixx 8.6603
  ```

- **Method:** It checks the inputs and stores them.

### `CircularSector::new`

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSector<T>
  pub fn new(radius: T, half_angle: T) -> Result<CircularSector<T>, Error>
  ```

- **Inputs:**

  - `radius` (`T`, unit L): the radius; a length. Limits: It must be a finite number greater than 0.
  - `half_angle` (`T`, unit rad): half of the opening angle, in radians. Limits: greater than 0 and not more than pi.

- **Result:** type `Result<CircularSector<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{CircularSector, Shape};

  let s = CircularSector::new(5.0_f64, 1.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 25.0000, ixx 30.6018
  ```

- **Method:** It checks the inputs and stores them.

### `CircularSector::annular`

- **In plain words:** Makes a pie slice with the middle cut out. Use it for a part of a ring.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSector<T>
  pub fn annular(
      radius: T,
      inner_radius: T,
      half_angle: T,
  ) -> Result<CircularSector<T>, Error>
  ```

- **Inputs:**

  - `radius` (`T`, unit L): the outer radius; a length. Limits: It must be a finite number greater than 0.
  - `half_angle` (`T`, unit rad): half of the opening angle, in radians. Limits: greater than 0 and not more than pi.
  - `inner_radius` (`T`, no unit): the radius of the cut-out. Limits: greater than 0 and less than `radius`.

- **Result:** type `Result<CircularSector<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle, inner_radius). Also fails when `inner_radius` is not greater than 0 and less than `radius`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{CircularSector, Shape};

  let s = CircularSector::annular(5.0_f64, 3.0, 1.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 16.0000, ixx 8.9340
  ```

- **Method:** It checks the inputs and removes the inner sector.

### `CircularSector::inner_radius`

- **In plain words:** Tells you the inner radius that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSector<T>
  pub fn inner_radius(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The inner radius, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::CircularSector;

  let shape = CircularSector::annular(5.0_f64, 3.0, 1.0)?;
  println!("{:?}", shape.inner_radius());
  ```

  ```text
  3.0
  ```

- **Method:** It returns the stored value.

### `CircularSector::radius`

- **In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSector<T>
  pub fn radius(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The radius, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::CircularSector;

  let shape = CircularSector::new(5.0_f64, 1.0)?;
  println!("{:?}", shape.radius());
  ```

  ```text
  5.0
  ```

- **Method:** It returns the stored value.

### `CircularSector::half_angle`

- **In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSector<T>
  pub fn half_angle(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: rad. The half angle, in the length unit that you used. It is in radians.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::CircularSector;

  let shape = CircularSector::new(5.0_f64, 1.0)?;
  println!("{:?}", shape.half_angle());
  ```

  ```text
  1.0
  ```

- **Method:** It returns the stored value.

### `Semicircle::new`

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:**

  ```rust
  // in impl<T: Float> Semicircle<T>
  pub fn new(diameter: T) -> Result<Semicircle<T>, Error>
  ```

- **Inputs:**

  - `diameter` (`T`, unit L): the width of the full circle; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<Semicircle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Semicircle, Shape};

  let s = Semicircle::new(10.0_f64)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 39.2699, ixx 68.5981
  ```

- **Method:** It checks the input and stores it.

### `Semicircle::diameter`

- **In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Semicircle<T>
  pub fn diameter(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The diameter, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Semicircle;

  let shape = Semicircle::new(10.0_f64)?;
  println!("{:?}", shape.diameter());
  ```

  ```text
  10.0
  ```

- **Method:** It returns the stored value.

### `CircularSegment::new`

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSegment<T>
  pub fn new(
      radius: T,
      half_angle: T,
  ) -> Result<CircularSegment<T>, Error>
  ```

- **Inputs:**

  - `radius` (`T`, unit L): the radius; a length. Limits: It must be a finite number greater than 0.
  - `half_angle` (`T`, unit rad): half of the angle that the cut spans, in radians. Limits: greater than 0 and not more than pi.

- **Result:** type `Result<CircularSegment<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{CircularSegment, Shape};

  let s = CircularSegment::new(5.0_f64, 1.0)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 13.6338, ixx 4.9886
  ```

- **Method:** It checks the inputs and stores them.

### `CircularSegment::radius`

- **In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSegment<T>
  pub fn radius(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The radius, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::CircularSegment;

  let shape = CircularSegment::new(5.0_f64, 1.0)?;
  println!("{:?}", shape.radius());
  ```

  ```text
  5.0
  ```

- **Method:** It returns the stored value.

### `CircularSegment::half_angle`

- **In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> CircularSegment<T>
  pub fn half_angle(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: rad. The half angle, in the length unit that you used. It is in radians.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::CircularSegment;

  let shape = CircularSegment::new(5.0_f64, 1.0)?;
  println!("{:?}", shape.half_angle());
  ```

  ```text
  1.0
  ```

- **Method:** It returns the stored value.

### `IShape::new`

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn new(
      depth: T,
      top_width: T,
      top_thickness: T,
      bottom_width: T,
      bottom_thickness: T,
      web_thickness: T,
  ) -> Result<IShape<T>, Error>
  ```

- **Inputs:**

  - `depth` (`T`, unit L): the total height; a length. Limits: It must be a finite number greater than 0.
  - `top_width` (`T`, unit L): the top flange width; a length. Limits: It must be a finite number greater than 0.
  - `top_thickness` (`T`, unit L): the top flange thickness; a length. Limits: It must be a finite number greater than 0.
  - `bottom_width` (`T`, unit L): the bottom flange width; a length. Limits: It must be a finite number greater than 0.
  - `bottom_thickness` (`T`, unit L): the bottom flange thickness; a length. Limits: It must be a finite number greater than 0.
  - `web_thickness` (`T`, unit L): the web thickness; a length. Limits: It must be a finite number greater than 0.
  - the value (`&self`, no unit): The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width. Limits: a valid shape.

- **Result:** type `Result<IShape<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{IShape, Shape};

  let s = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 14.0000, ixx 218.8810
  ```

- **Method:** It checks the inputs and stores them.

### `IShape::symmetric`

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn symmetric(
      depth: T,
      flange_width: T,
      flange_thickness: T,
      web_thickness: T,
  ) -> Result<IShape<T>, Error>
  ```

- **Inputs:**

  - `depth` (`T`, unit L): the total height, with both flanges; a length. Limits: It must be a finite number greater than 0.
  - `flange_width` (`T`, unit L): the width of the flange, with the web; a length. Limits: It must be a finite number greater than 0.
  - `flange_thickness` (`T`, unit L): the thickness of a flange; a length. Limits: less than half of `depth`; It must be a finite number greater than 0.
  - `web_thickness` (`T`, unit L): the thickness of the web; a length. Limits: less than `flange_width`; It must be a finite number greater than 0.

- **Result:** type `Result<IShape<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{IShape, Shape};

  let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 16.0000, ixx 265.3333
  ```

- **Method:** It checks the inputs and stores them.

### `IShape::symmetric_filleted`

- **In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn symmetric_filleted(
      depth: T,
      flange_width: T,
      flange_thickness: T,
      web_thickness: T,
      root_radius: T,
  ) -> Result<IShape<T>, Error>
  ```

- **Inputs:**

  - `depth` (`T`, unit L): the total height, with both flanges; a length. Limits: It must be a finite number greater than 0.
  - `flange_width` (`T`, unit L): the width of the flange, with the web; a length. Limits: It must be a finite number greater than 0.
  - `flange_thickness` (`T`, unit L): the thickness of a flange; a length. Limits: less than half of `depth`; It must be a finite number greater than 0.
  - `web_thickness` (`T`, unit L): the thickness of the web; a length. Limits: less than `flange_width`; It must be a finite number greater than 0.
  - `root_radius` (`T`, unit L): the radius of the four inside corners; a length. Limits: It must be a finite number greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`.

- **Result:** type `Result<IShape<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness, root_radius). Also fails when `root_radius` is too large for the web and the flanges.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{IShape, Shape};

  let s = IShape::symmetric_filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 16.1373, ixx 267.4346
  ```

- **Method:** It checks the inputs.

### `IShape::root_radius`

- **In plain words:** Tells you the root radius of the fillets that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn root_radius(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The root radius of the fillets, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::symmetric_filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?;
  println!("{:?}", shape.root_radius());
  ```

  ```text
  0.4
  ```

- **Method:** It returns the stored value.

### `IShape::depth`

- **In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn depth(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The total depth, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.depth());
  ```

  ```text
  10.0
  ```

- **Method:** It returns the stored value.

### `IShape::top_width`

- **In plain words:** Tells you the top flange width that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn top_width(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The top flange width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.top_width());
  ```

  ```text
  6.0
  ```

- **Method:** It returns the stored value.

### `IShape::top_thickness`

- **In plain words:** Tells you the top flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn top_thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The top flange thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.top_thickness());
  ```

  ```text
  1.0
  ```

- **Method:** It returns the stored value.

### `IShape::bottom_width`

- **In plain words:** Tells you the bottom flange width that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn bottom_width(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The bottom flange width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.bottom_width());
  ```

  ```text
  4.0
  ```

- **Method:** It returns the stored value.

### `IShape::bottom_thickness`

- **In plain words:** Tells you the bottom flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn bottom_thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The bottom flange thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.bottom_thickness());
  ```

  ```text
  1.0
  ```

- **Method:** It returns the stored value.

### `IShape::web_thickness`

- **In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn web_thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The web thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.web_thickness());
  ```

  ```text
  0.5
  ```

- **Method:** It returns the stored value.

### `IShape::shear_centre_y`

- **In plain words:** Tells you the height of the shear centre above the bottom face. Use it when a sideways load must cause no twist.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn shear_centre_y(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The distance from the bottom face to the shear centre, in your length unit.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.shear_centre_y());
  ```

  ```text
  7.442857142857143
  ```

- **Method:** It uses the thin-wall midline model with the two flange stiffnesses.

### `IShape::warping_constant`

- **In plain words:** Tells you how strongly the I beam resists out-of-plane bending when it twists. Use it for a lateral buckling check.

- **Call:**

  ```rust
  // in impl<T: Float> IShape<T>
  pub fn warping_constant(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L⁶. The warping constant, in unit^6.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::IShape;

  let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
  println!("{:?}", shape.warping_constant());
  ```

  ```text
  333.25714285714287
  ```

- **Method:** It uses the thin-wall midline model.

### `Channel::new`

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:**

  ```rust
  // in impl<T: Float> Channel<T>
  pub fn new(
      depth: T,
      flange_width: T,
      flange_thickness: T,
      web_thickness: T,
  ) -> Result<Channel<T>, Error>
  ```

- **Inputs:**

  - `depth` (`T`, unit L): the total height, with both flanges; a length. Limits: It must be a finite number greater than 0.
  - `flange_width` (`T`, unit L): the width of the flange, with the web; a length. Limits: It must be a finite number greater than 0.
  - `flange_thickness` (`T`, unit L): the thickness of a flange; a length. Limits: less than half of `depth`; It must be a finite number greater than 0.
  - `web_thickness` (`T`, unit L): the thickness of the web; a length. Limits: less than `flange_width`; It must be a finite number greater than 0.

- **Result:** type `Result<Channel<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Channel, Shape};

  let s = Channel::new(10.0_f64, 4.0, 0.6, 0.4)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 8.3200, ixx 128.8917
  ```

- **Method:** It checks the inputs and stores them.

### `Channel::shear_centre_x`

- **In plain words:** Tells you where the shear centre of a channel lies. It is outside the web, so a load through the web makes the channel twist.

- **Call:**

  ```rust
  // in impl<T: Float> Channel<T>
  pub fn shear_centre_x(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The distance of the shear centre from the web face, in your length unit.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Channel;

  let shape = Channel::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.shear_centre_x());
  ```

  ```text
  -1.290366972477064
  ```

- **Method:** It uses the thin-wall midline model.

### `Channel::warping_constant`

- **In plain words:** Tells you how strongly the channel resists out-of-plane bending when it twists.

- **Call:**

  ```rust
  // in impl<T: Float> Channel<T>
  pub fn warping_constant(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L⁶. The warping constant, in unit^6.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Channel;

  let shape = Channel::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.warping_constant());
  ```

  ```text
  199.61099555963295
  ```

- **Method:** It uses the thin-wall midline model.

### `Tee::new`

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:**

  ```rust
  // in impl<T: Float> Tee<T>
  pub fn new(
      depth: T,
      flange_width: T,
      flange_thickness: T,
      web_thickness: T,
  ) -> Result<Tee<T>, Error>
  ```

- **Inputs:**

  - `depth` (`T`, unit L): the total height, with both flanges; a length. Limits: It must be a finite number greater than 0.
  - `flange_width` (`T`, unit L): the width of the flange, with the web; a length. Limits: It must be a finite number greater than 0.
  - `flange_thickness` (`T`, unit L): the thickness of a flange; a length. Limits: less than `depth`; It must be a finite number greater than 0.
  - `web_thickness` (`T`, unit L): the thickness of the web; a length. Limits: less than `flange_width`; It must be a finite number greater than 0.

- **Result:** type `Result<Tee<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Shape, Tee};

  let s = Tee::new(8.0_f64, 6.0, 1.0, 0.5)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 9.5000, ixx 50.1601
  ```

- **Method:** It checks the inputs and stores them.

### `Tee::shear_centre_y`

- **In plain words:** Tells you the height of the shear centre of a T shape.

- **Call:**

  ```rust
  // in impl<T: Float> Tee<T>
  pub fn shear_centre_y(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The distance of the shear centre from the stem end, in your length unit.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Tee;

  let shape = Tee::new(8.0_f64, 6.0, 1.0, 0.5)?;
  println!("{:?}", shape.shear_centre_y());
  ```

  ```text
  7.5
  ```

- **Method:** It uses the thin-wall midline model.

### `Angle::new`

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:**

  ```rust
  // in impl<T: Float> Angle<T>
  pub fn new(leg_x: T, leg_y: T, thickness: T) -> Result<Angle<T>, Error>
  ```

- **Inputs:**

  - `leg_x` (`T`, unit L): the length of the leg along x, with the corner; a length. Limits: It must be a finite number greater than 0.
  - `leg_y` (`T`, unit L): the length of the leg along y, with the corner; a length. Limits: It must be a finite number greater than 0.
  - `thickness` (`T`, unit L): the thickness of both legs; a length. Limits: less than both legs; It must be a finite number greater than 0.

- **Result:** type `Result<Angle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Angle, Shape};

  let s = Angle::new(6.0_f64, 4.0, 0.5)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 4.7500, ixx 6.2700
  ```

- **Method:** It checks the inputs and stores them.

### `Angle::equal`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:**

  ```rust
  // in impl<T: Float> Angle<T>
  pub fn equal(leg: T, thickness: T) -> Result<Angle<T>, Error>
  ```

- **Inputs:**

  - `leg` (`T`, unit L): the length of each leg, with the corner; a length. Limits: It must be a finite number greater than 0.
  - `thickness` (`T`, unit L): the thickness; a length. Limits: less than `leg`; It must be a finite number greater than 0.

- **Result:** type `Result<Angle<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Angle, Shape};

  let s = Angle::equal(4.0_f64, 0.5)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 3.7500, ixx 5.5615
  ```

- **Method:** It checks the inputs and stores them.

### `Angle::leg_x`

- **In plain words:** Tells you the leg length along x that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Angle<T>
  pub fn leg_x(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The leg length along x, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Angle;

  let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
  println!("{:?}", shape.leg_x());
  ```

  ```text
  6.0
  ```

- **Method:** It returns the stored value.

### `Angle::leg_y`

- **In plain words:** Tells you the leg length along y that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Angle<T>
  pub fn leg_y(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The leg length along y, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Angle;

  let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
  println!("{:?}", shape.leg_y());
  ```

  ```text
  4.0
  ```

- **Method:** It returns the stored value.

### `Angle::thickness`

- **In plain words:** Tells you the thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> Angle<T>
  pub fn thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Angle;

  let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
  println!("{:?}", shape.thickness());
  ```

  ```text
  0.5
  ```

- **Method:** It returns the stored value.

### `Angle::shear_centre`

- **In plain words:** Tells you where the shear centre of an angle lies. It lies at the corner point, half a thickness from each outer face.

- **Call:**

  ```rust
  // in impl<T: Float> Angle<T>
  pub fn shear_centre(&self) -> [T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `[T`; unit: L. Two numbers `[x, y]`, in your length unit.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::Angle;

  let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
  println!("{:?}", shape.shear_centre());
  ```

  ```text
  [0.25, 0.25]
  ```

- **Method:** It uses the thin-wall midline model.

### `ZShape::new`

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn new(
      depth: T,
      flange_width: T,
      flange_thickness: T,
      web_thickness: T,
  ) -> Result<ZShape<T>, Error>
  ```

- **Inputs:**

  - `depth` (`T`, unit L): the total height, with both flanges; a length. Limits: It must be a finite number greater than 0.
  - `flange_width` (`T`, unit L): the width of the flange, with the web; a length. Limits: It must be a finite number greater than 0.
  - `flange_thickness` (`T`, unit L): the thickness of a flange; a length. Limits: less than half of `depth`; It must be a finite number greater than 0.
  - `web_thickness` (`T`, unit L): the thickness of the web; a length. Limits: less than `flange_width`; It must be a finite number greater than 0.

- **Result:** type `Result<ZShape<T>, Error>`; unit: none. A shape value. Call `Shape::section` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Shape, ZShape};

  let s = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?.section()?;
  println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
  ```

  ```text
  area 8.3200, ixx 128.8917
  ```

- **Method:** It checks the inputs and stores them.

### `ZShape::depth`

- **In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn depth(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The total depth, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::ZShape;

  let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.depth());
  ```

  ```text
  10.0
  ```

- **Method:** It returns the stored value.

### `ZShape::flange_width`

- **In plain words:** Tells you the flange width that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn flange_width(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The flange width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::ZShape;

  let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.flange_width());
  ```

  ```text
  4.0
  ```

- **Method:** It returns the stored value.

### `ZShape::flange_thickness`

- **In plain words:** Tells you the flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn flange_thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The flange thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::ZShape;

  let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.flange_thickness());
  ```

  ```text
  0.6
  ```

- **Method:** It returns the stored value.

### `ZShape::web_thickness`

- **In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn web_thickness(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L. The web thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::ZShape;

  let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.web_thickness());
  ```

  ```text
  0.4
  ```

- **Method:** It returns the stored value.

### `ZShape::shear_centre`

- **In plain words:** Tells you where the shear centre of a Z shape lies.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn shear_centre(&self) -> [T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `[T`; unit: L. Two numbers `[x, y]`, in your length unit.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::ZShape;

  let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.shear_centre());
  ```

  ```text
  [3.8, 5.0]
  ```

- **Method:** It uses the thin-wall midline model.

### `ZShape::warping_constant`

- **In plain words:** Tells you how strongly the Z shape resists out-of-plane bending when it twists.

- **Call:**

  ```rust
  // in impl<T: Float> ZShape<T>
  pub fn warping_constant(&self) -> T
  ```

- **Inputs:**

  None. You call it on a shape that you made.

- **Result:** type `T`; unit: L⁶. The warping constant, in unit^6.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::ZShape;

  let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
  println!("{:?}", shape.warping_constant());
  ```

  ```text
  285.5480842307692
  ```

- **Method:** It uses the thin-wall midline model.

### `polygon`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:**

  ```rust
  pub fn polygon<T: Float>(
      vertices: &[[T; 2]],
  ) -> Result<Section<T>, Error>
  ```

- **Inputs:**

  - `vertices` (`&[[T; 2]]`, unit L): a list of at least 3 corner points `[x, y]`, in one length unit. Limits: List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

- **Result:** type `Result<Section<T>, Error>`; unit: L², L³, L⁴. A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`.

- **Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `TooFewVertices`: The polygon has fewer than 3 points. Give at least 3 points.
  - `ZeroArea`: The area is 0 or not above 0. Change the points or the parts so that they enclose an area.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::polygon;

  let s = polygon(&[[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]])?;
  println!("area {:.4}, cx {:.4}, cy {:.4}, ixx {:.4}", s.area, s.cx, s.cy, s.ixx);
  ```

  ```text
  area 8.0000, cx 2.0000, cy 1.0000, ixx 2.6667
  ```

- **Method:** It applies Green's theorem to the edges.

### Polygon, torsion and transform functions

The functions from `polygon_plastic` to `principal` work on polygons, composite sections, torsion constants and second moments.

### `polygon_plastic`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:**

  ```rust
  pub fn polygon_plastic<T: Float>(
      vertices: &[[T; 2]],
  ) -> Result<Plastic<T>, Error>
  ```

- **Inputs:**

  - `vertices` (`&[[T; 2]]`, unit L): a list of at least 3 corner points `[x, y]`, in one length unit. Limits: List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

- **Result:** type `Result<Plastic<T>, Error>`; unit: L³. A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `zpx`, `zpy` | `T` | L³ | plastic section moduli |
  | `x_pna`, `y_pna` | `T` | L | positions of the plastic neutral axes (the lines that split the area in two equal halves) |

- **Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `TooFewVertices`: The polygon has fewer than 3 points. Give at least 3 points.
  - `ZeroArea`: The area is 0 or not above 0. Change the points or the parts so that they enclose an area.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::polygon_plastic;

  let p = polygon_plastic(&[[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]])?;
  println!("zpx {:.4}, zpy {:.4}, x_pna {:.4}, y_pna {:.4}", p.zpx, p.zpy, p.x_pna, p.y_pna);
  ```

  ```text
  zpx 4.0000, zpy 8.0000, x_pna 2.0000, y_pna 1.0000
  ```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `Composite::new`

- **In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

- **Call:**

  ```rust
  // in impl<T: Float> Composite<T>
  pub fn new() -> Composite<T>
  ```

- **Inputs:**

  None.

- **Result:** type `Composite<T>`; unit: none. An empty `Composite`.

- **Errors:** It never fails. Asking for `section` before you add a part gives `ZeroArea`.
  - `ZeroArea`: The area is 0 or not above 0. Change the points or the parts so that they enclose an area.

- **Example:**

  ```rust
  use ricemath_sections::Composite;

  let c = Composite::<f64>::new();
  println!("{:?}", c.section().err());
  ```

  ```text
  Some(ZeroArea)
  ```

- **Method:** It sets all sums to 0.

### `Composite::add`

- **In plain words:** Adds one part to a composite section, in a place that you choose. Use it once for each part. Give a hole a weight of -1.

- **Call:**

  ```rust
  // in impl<T: Float> Composite<T>
  pub fn add(
      &mut self,
      part: &Section<T>,
      dx: T,
      dy: T,
      angle: T,
      weight: T,
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `part` (`&Section<T>`, no unit): the `Section` of the part. Limits: no further limit.
  - `dx` (`T`, unit L): how far the part moves along x and y, in your length unit. Limits: finite.
  - `dy` (`T`, unit L): how far the part moves along x and y, in your length unit. Limits: finite.
  - `angle` (`T`, unit rad): the turn of the part, in radians, counterclockwise. Limits: finite.
  - `weight` (`T`, no unit): 1 for solid, -1 for a hole, or a ratio for a different material. Limits: finite and not 0.

- **Result:** type `Result<(), Error>`; unit: none. Nothing. The part is added to the sum.

- **Errors:** `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0 (`InvalidInput`). A refused part changes nothing.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.

- **Example:**

  ```rust
  use ricemath_sections::{Circle, Composite, Rectangle, Shape};

  let plate = Rectangle::new(10.0_f64, 2.0)?.section()?;
  let hole = Circle::new(1.0_f64)?.section()?;
  let mut c = Composite::new();
  c.add(&plate, 0.0, 0.0, 0.0, 1.0)?;
  c.add(&hole, 4.0, 0.5, 0.0, -1.0)?;
  let s = c.section()?;
  println!("area {:.4}", s.area);
  ```

  ```text
  area 19.2146
  ```

- **Method:** It moves the part, then adds its weighted area and moments to the sums.

### `Composite::section`

- **In plain words:** Gives the section numbers of all parts together.

- **Call:**

  ```rust
  // in impl<T: Float> Composite<T>
  pub fn section(&self) -> Result<Section<T>, Error>
  ```

- **Inputs:**

  None. You call it on a `Composite`.

- **Result:** type `Result<Section<T>, Error>`; unit: L², L³, L⁴. A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4.

- **Errors:** There is no part, or the weighted area is not greater than 0 (`ZeroArea`); or a result is out of range, or the centroid is outside the box of the parts (`OutOfRange`).
  - `ZeroArea`: The area is 0 or not above 0. Change the points or the parts so that they enclose an area.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::{Circle, Composite, Rectangle, Shape};

  let plate = Rectangle::new(10.0_f64, 2.0)?.section()?;
  let hole = Circle::new(1.0_f64)?.section()?;
  let mut c = Composite::new();
  c.add(&plate, 0.0, 0.0, 0.0, 1.0)?;
  c.add(&hole, 4.0, 0.5, 0.0, -1.0)?;
  let s = c.section()?;
  println!("cx {:.4}, cy {:.4}", s.cx, s.cy);
  ```

  ```text
  cx 5.0204, cy 1.0000
  ```

- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

### `shift`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:**

  ```rust
  pub fn shift<T: Float>(
      m: Moments<T>,
      area: T,
      dx: T,
      dy: T,
  ) -> Moments<T>
  ```

- **Inputs:**

  - `m` (`Moments<T>`, unit L⁴): a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Limits: Use finite numbers.
  - `area` (`T`, unit L²): the area of the shape, in unit^2. Limits: no further limit.
  - `dx` (`T`, unit L): the distance between the new axes and the centroid, in your length unit. Limits: no further limit.
  - `dy` (`T`, unit L): the distance between the new axes and the centroid, in your length unit. Limits: no further limit.

- **Result:** type `Moments<T>`; unit: none. A `Moments` record about the new axes.

  `Moments` has three fields, all of type `T` and in L⁴:

  | Field | Meaning |
  |---|---|
  | `ixx` | the integral of `y²` (about the x axis) |
  | `iyy` | the integral of `x²` (about the y axis) |
  | `ixy` | the product of inertia, the integral of `x y` |

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

  ```rust
  use ricemath_sections::{Moments, shift};

  let m = Moments {
      ixx: 10.0_f64,
      iyy: 4.0,
      ixy: 2.0,
  };
  let n = shift(m, 5.0, 2.0, 1.0);
  println!("{:?}", n);
  ```

  ```text
  Moments { ixx: 15.0, iyy: 24.0, ixy: 12.0 }
  ```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:**

  ```rust
  pub fn rotate<T: Float>(m: Moments<T>, angle: T) -> Moments<T>
  ```

- **Inputs:**

  - `m` (`Moments<T>`, unit L⁴): a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Limits: Use finite numbers.
  - `angle` (`T`, unit rad): the turn of the axes, in radians, counterclockwise. Limits: no further limit.

- **Result:** type `Moments<T>`; unit: none. A `Moments` record about the turned axes.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

  ```rust
  use ricemath_sections::{Moments, rotate};

  let m = Moments {
      ixx: 10.0_f64,
      iyy: 4.0,
      ixy: 2.0,
  };
  let n = rotate(m, 0.5);
  println!("{:?}", n);
  ```

  ```text
  Moments { ixx: 6.937964947988625, iyy: 7.062035052011375, ixy: 3.605017566159969 }
  ```

- **Method:** It applies the tensor rotation formulas.

### `principal`

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:**

  ```rust
  pub fn principal<T: Float>(m: Moments<T>) -> Principal<T>
  ```

- **Inputs:**

  - `m` (`Moments<T>`, unit L⁴): a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Limits: Use finite numbers.

- **Result:** type `Principal<T>`; unit: rad. A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2].

  `Principal` has three fields, all of type `T`:

  | Field | Unit | Meaning |
  |---|---|---|
  | `i1` | L⁴ | the larger principal moment |
  | `i2` | L⁴ | the smaller principal moment (`i2 <= i1`) |
  | `theta` | rad | the angle from the x axis to the axis of `i1`, counterclockwise, in (-pi/2, pi/2] |

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

  ```rust
  use ricemath_sections::{Moments, principal};

  let m = Moments {
      ixx: 10.0_f64,
      iyy: 4.0,
      ixy: 2.0,
  };
  let p = principal(m);
  println!("{:?}", p);
  ```

  ```text
  Principal { i1: 10.60555127546399, i2: 3.394448724536011, theta: -0.29400130177378375 }
  ```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### `torsion_circle`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:**

  ```rust
  pub fn torsion_circle<T: Float>(diameter: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `diameter` (`T`, unit L): the width of the bar; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_circle;

  let j = torsion_circle(10.0_f64)?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 981.7477
  ```

- **Method:** It uses the exact formula for a circle.

### `torsion_hollow_circle`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:**

  ```rust
  pub fn torsion_hollow_circle<T: Float>(
      diameter: T,
      thickness: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `diameter` (`T`, unit L): the outer width; a length. Limits: It must be a finite number greater than 0.
  - `thickness` (`T`, unit L): the wall; a length. Limits: less than half of `diameter`; It must be a finite number greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_hollow_circle;

  let j = torsion_hollow_circle(10.0_f64, 1.0)?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 579.6238
  ```

- **Method:** It uses the exact formula for a ring.

### `torsion_ellipse`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:**

  ```rust
  pub fn torsion_ellipse<T: Float>(
      width: T,
      height: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): the full size along x; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the full size along y; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_ellipse;

  let j = torsion_ellipse(8.0_f64, 4.0)?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 80.4248
  ```

- **Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:**

  ```rust
  pub fn torsion_equilateral_triangle<T: Float>(
      side: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `side` (`T`, unit L): the length of one side; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_equilateral_triangle;

  let j = torsion_equilateral_triangle(6.0_f64)?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 28.0592
  ```

- **Method:** It uses the exact formula for an equilateral triangle.

### `torsion_rectangle`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:**

  ```rust
  pub fn torsion_rectangle<T: Float>(
      width: T,
      height: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `width` (`T`, unit L): one side; a length. Limits: It must be a finite number greater than 0.
  - `height` (`T`, unit L): the other side; a length. Limits: It must be a finite number greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_rectangle;

  let j = torsion_rectangle(4.0_f64, 2.0)?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 7.3178
  ```

- **Method:** It sums an exact series.

### `torsion_thin_wall_closed`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:**

  ```rust
  pub fn torsion_thin_wall_closed<T: Float>(
      enclosed_area: T,
      segments: &[[T; 2]],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `enclosed_area` (`T`, unit L²): the area inside the wall midline, in unit^2. Limits: finite and greater than 0.
  - `segments` (`&[[T; 2]]`, unit L): a list of `[length, thickness]` pairs for the wall pieces, in your length unit. Limits: The list must not be empty. Each number is finite and greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_thin_wall_closed;

  let j = torsion_thin_wall_closed(
      100.0_f64,
      &[[10.0, 0.5], [10.0, 0.5], [10.0, 0.5], [10.0, 0.5]],
  )?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 500.0000
  ```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:**

  ```rust
  pub fn torsion_thin_wall_open_approx<T: Float>(
      segments: &[[T; 2]],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `segments` (`&[[T; 2]]`, unit L): a list of `[length, thickness]` pairs for the strips, in your length unit. Limits: The list must not be empty. Each number is finite and greater than 0.

- **Result:** type `Result<T, Error>`; unit: L⁴. The the torsion constant, in unit^4.

- **Errors:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin.
  - `InvalidInput`: An input is NaN, infinite or outside its limit. Change the input that `name` names in the error.
  - `OutOfRange`: A result is not finite, or it is too small for the number type. Use sizes nearer to 1, or use `f64`.

- **Example:**

  ```rust
  use ricemath_sections::torsion_thin_wall_open_approx;

  let j = torsion_thin_wall_open_approx(&[[10.0_f64, 1.0], [8.0, 0.5]])?;
  println!("J = {:.4}", j);
  ```

  ```text
  J = 3.6667
  ```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

### `polygon_batch`

- **In plain words:** Computes many polygons that have the same number of corners in one call. Use it when you have thousands of shapes.

- **Call:**

  ```rust
  pub fn polygon_batch<T: Float>(
      x: &[T],
      y: &[T],
      polygons: usize,
      out: &mut [Result<Section<T>, Error>],
  ) -> Result<(), BatchError>
  ```

- **Inputs:**

  - `x` (`&[T]`, no unit): the corner coordinates of all polygons. Limits: Corner i of polygon k is at place `i * polygons + k`.
  - `y` (`&[T]`, no unit): the corner coordinates of all polygons. Limits: Corner i of polygon k is at place `i * polygons + k`.
  - `polygons` (`usize`, no unit): the number of polygons. Limits: no further limit.
  - `out` (`&mut [Result<Section<T>, Error>]`, no unit): a list of `polygons` result slots that the call fills. Limits: no further limit.

- **Result:** type `Result<(), BatchError>`; unit: none. The call fills `out`. Each slot holds the same `Section` that `polygon` gives, or its error.

  `BatchError` has the variant `LengthMismatch { argument, expected, found }`: `argument` is the name of the list (`&'static str`), `expected` is the length that the call needs (`usize`) and `found` is the length that you gave (`usize`).

- **Errors:** The lists have wrong lengths, or `x.len()` is not a multiple of `polygons` (`BatchError`). Nothing is written then. A slot holds the error of its own polygon.
  - `BatchError`: A list has the wrong length. Give lists whose lengths match the call.

- **Example:**

  ```rust
  use ricemath_sections::Error;
  use ricemath_sections::batch::polygon_batch;

  let x = [0.0_f64, 0.0, 4.0, 8.0, 4.0, 8.0, 0.0, 0.0];
  let y = [0.0_f64, 0.0, 0.0, 0.0, 2.0, 4.0, 2.0, 4.0];
  let mut out = [Err(Error::ZeroArea), Err(Error::ZeroArea)];
  polygon_batch(&x, &y, 2, &mut out)?;
  for s in out.iter().flatten() {
      println!("area {:.4}", s.area);
  }
  ```

  ```text
  area 8.0000
  area 32.0000
  ```

- **Method:** It runs the same steps as `polygon` for each slot, and gives the same bits.

### `rectangle_batch`

- **In plain words:** Computes many solid rectangles in one call.

- **Call:**

  ```rust
  pub fn rectangle_batch<T: Float>(
      width: &[T],
      height: &[T],
      out: &mut [Result<Section<T>, Error>],
  ) -> Result<(), BatchError>
  ```

- **Inputs:**

  - `width` (`&[T]`, unit L): the sizes of the rectangles, in your length unit. Limits: no further limit.
  - `height` (`&[T]`, unit L): the sizes of the rectangles, in your length unit. Limits: no further limit.
  - `out` (`&mut [Result<Section<T>, Error>]`, no unit): a list of result slots, one for each rectangle. Limits: no further limit.

- **Result:** type `Result<(), BatchError>`; unit: none. The call fills `out`. Each slot holds the same `Section` that a `Rectangle` gives, or its error.

- **Errors:** `height` or `out` has a different length from `width` (`BatchError`). Nothing is written then. A slot holds the error of its own rectangle.
  - `BatchError`: A list has the wrong length. Give lists whose lengths match the call.

- **Example:**

  ```rust
  use ricemath_sections::Error;
  use ricemath_sections::batch::rectangle_batch;

  let mut out = [Err(Error::ZeroArea), Err(Error::ZeroArea)];
  rectangle_batch(&[4.0_f64, 6.0], &[2.0, 3.0], &mut out)?;
  for s in out.iter().flatten() {
      println!("area {:.4}", s.area);
  }
  ```

  ```text
  area 8.0000
  area 18.0000
  ```

- **Method:** It runs the same steps as `Rectangle`, and gives the same bits.

### `batch_kernel`

- **In plain words:** Tells you which code path the batch functions use in this build.

- **Call:**

  ```rust
  pub fn batch_kernel() -> &'static str
  ```

- **Inputs:**

  None.

- **Result:** type `&'static str`; unit: none. A text: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`. Without the `simd` feature it is always `scalar`.

- **Errors:** It never fails.

- **Example:**

  ```rust
  use ricemath_sections::batch::batch_kernel;

  println!("{}", batch_kernel());
  ```

  ```text
  scalar
  ```

- **Method:** It returns the name of the kernel that was chosen at build time.

## Errors

### Handle invalid dimensions and other errors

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

## Number types

For a function named `name`, `name` takes `f64`, `name_f32` takes `f32` and rounds its result once, and `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. Its result is exact when the calculation has a listed exact formula; otherwise it rounds each ratio once and returns the plain function's `f64` result. An integer that `f64` cannot represent exactly, such as `9_007_199_254_740_993_i64`, is an error.

For example, `torsion_circle(2.0)` returns `Ok(1.5707963267948966)`, `torsion_circle_f32(2.0_f32)` returns `Ok(1.5707964_f32)`, `torsion_circle_u(Measured::new(2.0, 0.1)?)` returns a measured result, and `torsion_rectangle_ratio(4, 2)` returns the rounded `f64` result `Ok(5.333333333333333)`. The complete list of functions and their supported forms is in `docs/number-forms.tsv`.

The crate is `no_std` without the default feature `std`, and it allocates nothing.
The crate has two dependencies: `libm`, for elementary functions, and `ricemath-core`, for shared numeric and measured-value types.
All transcendental math goes through `libm`, so the results have the same bits on every platform.
The default build forbids unsafe code.

### Batch functions and SIMD

`polygon_batch` calculates many polygons of one vertex count in vertex-major layout.
`rectangle_batch` calculates many rectangle sections in one call.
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
See the [measured benchmarks](https://github.com/ricemath/ricemath-sections/blob/main/docs/benchmarks.md).

## Numbers with an uncertainty

Use this section only if you have measured numbers with a standard deviation. The plain calls above stay the same.
The torsion functions, `shift` and `rotate` have a form that ends in `_u`. Give one `Measured` (value, `std_dev`) for each input, in the same order.
The value is the same as the plain result. The result also has a `std_dev`, and a warning when an input is near its limit.

```text
plain call:      torsion_rectangle(6.0, 4.0)?
uncertain call:  torsion_rectangle_u(Measured::new(6.0, 0.1)?, Measured::new(4.0, 0.1)?)?
```

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example, warnings, linked inputs and the limits of the method.

## Accuracy

Each result was compared with a value that a high-precision tool (mpmath, 60 digits) calculated.
The [validation report](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation-report.json) covers 29 reference sets.
The sets have 669 `f64` rows and 669 `f32` rows in total.
Of these rows, 346 `f64` rows and 398 `f32` rows must return an error.
The report gives for each set the largest error as a fraction of the allowed error. The limit is 1.
The largest fraction is 0.1788 for `f64` and 0.2115 for `f32`.

The checks use three ways:

- The closed form, calculated at 60 digits.
- A second calculation that does not use the closed form.
- Checks of properties: parallel axis, turned axes and cut parts.

`shift`, `rotate` and `principal` have no reference rows of their own.
See the [validation pages](https://github.com/ricemath/ricemath-sections/blob/main/docs/validation/README.md).

## Sources

The methods are closed forms for each shape, Green's theorem for polygons, the parallel-axis theorem, the rotation of the second-moment tensor, the Prandtl stress function for torsion and Bredt's thin-wall formulas.
The authors wrote the code new from these formulas.
The formulas come from textbooks on mechanics of materials.
The authors did not read those books for the first release, so the crate records no page or equation number for them.
The crate has no code of another section-property library and no table of commercial shapes.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-sections/blob/main/PROVENANCE.md) for each source, with the "Read" column.
See [NOTICE](https://github.com/ricemath/ricemath-sections/blob/main/NOTICE) for the third-party material that checks the crate.

## Release notes

### Rust 0.1.2 - 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Rust 0.1.1 - 2026-12-08

- Each function now says which number type it uses for its work. Closed-form shapes compute in your type (`f32` or `f64`), not in `f64`.
- Better text in the documentation of the functions and in the README.
- No change to the names or the inputs of the functions.

### Rust 0.1.0 - 2026-12-08

First release of the crate `ricemath-sections` on crates.io.

- Types: the sealed `Float` trait (f32 and f64), `Error`, the result types `Section` and `Plastic`, and the trait `Shape`.
- Transform rules: `shift` (parallel-axis rule), `rotate` and `principal`.
- Shapes: `Rectangle`, `Circle`, `HollowCircle`, `HollowRectangle`, `Ellipse`, `HollowEllipse`, `Triangle`, `Trapezoid`, `RegularPolygon`, `CircularSector`, `Semicircle`, `CircularSegment`, `IShape`, `Channel`, `Tee`, `Angle` and `ZShape`.
- Polygon sections: `polygon` (Green's theorem) and `polygon_plastic` (plastic moduli and equal-area axes).
- Composite sections: the accumulator `Composite`.
- Thin-wall results: the shear centre of `Angle`, `ZShape`, `Channel`, `Tee` and `IShape`, and the warping constant of `ZShape`, `Channel` and `IShape`.
- Batch functions `polygon_batch` and `rectangle_batch`. The SIMD kernels need the opt-in `simd` feature. The default build forbids unsafe code and uses scalar kernels.
- Torsion constants: `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle`, `torsion_thin_wall_closed` and `torsion_thin_wall_open_approx`.
- Every function is checked against high-precision reference values, and a validation report in `docs/validation-report.json` lists the results.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Circular roots and sloping flanges

### Channel::filleted

**In plain words:** Makes a channel with two rounded inside corners.

See the [inputs, errors and example](docs/pages/functions.md#channelfilleted). Available in Rust, C, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL.

### Tee::filleted

**In plain words:** Makes a tee with two rounded corners below the flange.

See the [inputs, errors and example](docs/pages/functions.md#teefilleted). Available in Rust, C, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL.

### Angle::filleted

**In plain words:** Makes an angle with one rounded inside corner.

See the [inputs, errors and example](docs/pages/functions.md#anglefilleted). Available in Rust, C, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL.

### IShape::symmetric_tapered

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

See the [inputs, errors and example](docs/pages/functions.md#ishapesymmetric_tapered). Available in Rust, C, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL.

### Channel::tapered

**In plain words:** Makes a channel with flanges that thicken toward the web.

See the [inputs, errors and example](docs/pages/functions.md#channeltapered). Available in Rust, C, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL.


The [bibliography](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/bibliography.md) names the source of each function.

See [Worked examples](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/examples.md) for daily work examples in Rust and Python.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
