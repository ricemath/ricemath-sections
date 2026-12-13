# Math::RiceMath::Sections, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

This page is for the Perl module `Math::RiceMath::Sections`. It calls the Rust library through its C library with FFI::Platypus. The module does the calculation in the C library; it does not copy the formulas into Perl.

## Install

The module is not on CPAN. It is in this repository only. Build it from a checkout.

```sh
git clone https://github.com/ricemath/ricemath-sections
cd ricemath-sections
cargo build --offline --locked -j 2 --release -p ricemath-sections-capi
export RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so"
perl -I perl/lib perl/examples/example.pl
```

- **Perl version:** 5.20 or newer.
- **Dependency:** FFI::Platypus 2.00 or newer. The tests use Test2::V0.
- **Platforms:** Linux (`.so`) and macOS (`libricemath_sections_capi.dylib`). The operating system must be able to load the C library.
- **Find the C library:** the module uses the file that `RICEMATH_SECTIONS_LIB` names. If that is not set, it tries `target/release/` of the checkout. If it finds no file, it throws `Math::RiceMath::Sections::Error::LibraryNotFound`.
- **Install the modules:** from `perl/`, run `perl Makefile.PL INSTALL_BASE="$HOME/perl5"`, then `make` and `make install`. Add the library directory to `PERL5LIB`. Keep `RICEMATH_SECTIONS_LIB` set to the absolute path of the C library.
- **Import line:** `use Math::RiceMath::Sections qw(rectangle polygon);`. Nothing is exported by default.

## Quick start

A complete program that gets results and also catches one error. Run it with the command in Install.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                     ();
use Scalar::Util             qw(blessed);
use Math::RiceMath::Sections qw(hollow_circle i_shape_symmetric_f32 polygon
    torsion_rectangle principal rectangle);

my $pipe = hollow_circle( 100, 5 );
printf "pipe: area=%.17g ixx=%.17g\n", @{$pipe}{qw(area ixx)};
my $beam = i_shape_symmetric_f32( 10, 6, 1, 0.5 );
printf "i_shape f32: area=%.9g ixx=%.9g\n", @{$beam}{qw(area ixx)};
my $outline = polygon( [ [ 0, 0 ], [ 4, 0 ], [ 4, 6 ], [ 0, 6 ] ] );
printf "polygon: area=%.17g cx=%.17g cy=%.17g\n", @{$outline}{qw(area cx cy)};
printf "torsion rectangle: j=%.17g\n",            torsion_rectangle( 4, 6 );
my $axes = principal( { ixx => 4, iyy => 1, ixy => 0.5 } );
printf "principal: i1=%.17g i2=%.17g theta=%.17g\n", @{$axes}{qw(i1 i2 theta)};

my $ok = eval { rectangle( 0, 6 ); 1 };
if ( !$ok ) {
    my $error = $@;
    Carp::croak($error)
        if !blessed($error) || !$error->isa('Math::RiceMath::Sections::Error::InvalidInput');
    printf "bad rectangle: kind=%s field=%s reason=%s\n",
        $error->kind_name, $error->field, $error->reason;
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
pipe: area=1492.2565104551518 ixx=1688115.1774523905
i_shape f32: area=16 ixx=265.333313
polygon: area=24 cx=2 cy=3
torsion rectangle: j=75.172112208208901
principal: i1=4.08113883008419 i2=0.91886116991581024 theta=-0.16087527719832109
bad rectangle: kind=invalid_input field=width reason=must be finite and greater than 0
```

A short program that shows an error: a rectangle with a negative height.

```perl
use Math::RiceMath::Sections qw(rectangle);
my $ok = eval { rectangle( 3, -2 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "bad rectangle: kind=%s field=%s reason=%s\n", $error->kind_name, $error->field, $error->reason;
}
```

```text
bad rectangle: kind=invalid_input field=height reason=must be finite and greater than 0
```

## Words to know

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

## Functions

Each function returns one value and throws an object on error. Each name has a single-precision twin that ends in `_f32`. The examples print 6 significant digits.

| Function | What it does |
|---|---|
| [`rectangle`](#rectangle) | Makes a solid rectangle. |
| [`circle`](#circle) | Makes a solid round bar. |
| [`hollow_circle`](#hollow_circle) | Makes a round pipe. |
| [`hollow_rectangle`](#hollow_rectangle) | Makes a rectangular tube with sharp corners. |
| [`ellipse`](#ellipse) | Makes a solid oval. |
| [`hollow_ellipse`](#hollow_ellipse) | Makes an oval tube. |
| [`triangle`](#triangle) | Makes a triangle. |
| [`trapezoid`](#trapezoid) | Makes a trapezoid with two parallel edges. |
| [`regular_polygon`](#regular_polygon) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`circular_sector`](#circular_sector) | Makes a pie slice of a disc. |
| [`semicircle`](#semicircle) | Makes a half disc. |
| [`circular_segment`](#circular_segment) | Makes the cap of a disc that a straight cut leaves. |
| [`i_shape`](#i_shape) | Makes an I beam whose top and bottom flanges can differ. |
| [`i_shape_symmetric`](#i_shape_symmetric) | Makes an I beam with two equal flanges. |
| [`channel`](#channel) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`tee`](#tee) | Makes a T shape: one flange on top of a stem. |
| [`angle`](#angle) | Makes an L-shaped angle with two legs that can differ. |
| [`angle_equal`](#angle_equal) | Makes an L-shaped angle with two equal legs. |
| [`z_shape`](#z_shape) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`polygon`](#polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`polygon_plastic`](#polygon_plastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`Composite::section`](#compositesection-perl-composite) | Gives the section numbers of all parts together. |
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

Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::new, Composite::add, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch and batch_kernel.

Not in this language means that the Perl module has no such function. For the shapes, each function returns the section directly, so `Shape::section`, `Composite::new` and `Composite::add` have no Perl function. Use the Perl function `composite` with a list of parts. Use Rust for the accessors, the shear centres, the warping constants, the filleted I shape and the batch functions.

### `rectangle`

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `rectangle( $width, $height )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(rectangle);`). Single precision: `rectangle_f32( $width, $height )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length | the size along x; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the size along y; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: width, height).
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(rectangle);
my $s = rectangle(4, 6);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=24 cy=3 ixx=72
```

- **Method:** It checks the inputs and stores them.

### `circle`

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `circle( $diameter )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(circle);`). Single precision: `circle_f32( $diameter )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length | the width of the circle; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: diameter).
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(circle);
my $s = circle(100);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=7853.98 cy=50 ixx=4.90874e+06
```

- **Method:** It checks the input and stores it.

### `hollow_circle`

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `hollow_circle( $diameter, $thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(hollow_circle);`). Single precision: `hollow_circle_f32( $diameter, $thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length | the outer width; a length. | It must be a finite number greater than 0. |
  | `thickness` | number | length | the wall; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(hollow_circle);
my $s = hollow_circle(100, 5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=1492.26 cy=50 ixx=1.68812e+06
```

- **Method:** It checks the inputs and stores them.

### `hollow_rectangle`

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `hollow_rectangle( $width, $height, $thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(hollow_rectangle);`). Single precision: `hollow_rectangle_f32( $width, $height, $thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length | the outer size along x; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the outer size along y; a length. | It must be a finite number greater than 0. |
  | `thickness` | number | length | the wall; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(hollow_rectangle);
my $s = hollow_rectangle(4, 6, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=9 cy=3 ixx=40.75
```

- **Method:** It checks the inputs and stores them.

### `ellipse`

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `ellipse( $width, $height )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(ellipse);`). Single precision: `ellipse_f32( $width, $height )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length | the full size along x; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the full size along y; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: width, height).
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(ellipse);
my $s = ellipse(4, 6);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=18.8496 cy=3 ixx=42.4115
```

- **Method:** It checks the inputs and stores them.

### `hollow_ellipse`

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `hollow_ellipse( $width, $height, $inner_width, $inner_height )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(hollow_ellipse);`). Single precision: `hollow_ellipse_f32( $width, $height, $inner_width, $inner_height )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length | the outer size along x; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the outer size along y; a length. | It must be a finite number greater than 0. |
  | `inner_width` | number | length | the inner size along x; less than `width`; a length. | It must be a finite number greater than 0. |
  | `inner_height` | number | length | the inner size along y; less than `height`; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(hollow_ellipse);
my $s = hollow_ellipse(4, 6, 2, 3);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=14.1372 cy=3 ixx=39.7608
```

- **Method:** It checks the inputs and stores them.

### `triangle`

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `triangle( $base, $height, $apex_offset )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(triangle);`). Single precision: `triangle_f32( $base, $height, $apex_offset )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | number | length | the bottom edge; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the height; a length. | It must be a finite number greater than 0. |
  | `apex_offset` | number | length | the sideways position of the top point. | any finite number. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(triangle);
my $s = triangle(4, 6, 1);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=12 cy=2 ixx=24
```

- **Method:** It checks the inputs and stores them.

### `trapezoid`

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `trapezoid( $bottom_width, $top_width, $height )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(trapezoid);`). Single precision: `trapezoid_f32( $bottom_width, $top_width, $height )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bottom_width` | number | length | the bottom edge; a length. | It must be a finite number greater than 0. |
  | `top_width` | number | length | the top edge; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the height; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(trapezoid);
my $s = trapezoid(6, 4, 3);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=15 cy=1.4 ixx=11.1
```

- **Method:** It checks the inputs and stores them.

### `regular_polygon`

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `regular_polygon( $sides, $circumradius )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(regular_polygon);`). Single precision: `regular_polygon_f32( $sides, $circumradius )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sides` | integer | count | the number of sides, a whole number of 3 or more. | none |
  | `circumradius` | number | length | the distance from the middle to a corner; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(regular_polygon);
my $s = regular_polygon(6, 10);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=259.808 cy=8.66025 ixx=5412.66
```

- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

### `circular_sector`

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `circular_sector( $radius, $half_angle )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(circular_sector);`). Single precision: `circular_sector_f32( $radius, $half_angle )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | length | the radius; a length. | It must be a finite number greater than 0. |
  | `half_angle` | number | radians | half of the opening angle, in radians. | greater than 0 and not more than pi. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(circular_sector);
my $s = circular_sector(10, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=50 cy=6.39234 ixx=258.738
```

- **Method:** It checks the inputs and stores them.

### `semicircle`

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `semicircle( $diameter )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(semicircle);`). Single precision: `semicircle_f32( $diameter )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length | the width of the full circle; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: diameter).
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(semicircle);
my $s = semicircle(10);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=39.2699 cy=2.12207 ixx=68.5981
```

- **Method:** It checks the input and stores it.

### `circular_segment`

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `circular_segment( $radius, $half_angle )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(circular_segment);`). Single precision: `circular_segment_f32( $radius, $half_angle )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | length | the radius; a length. | It must be a finite number greater than 0. |
  | `half_angle` | number | radians | half of the angle that the cut spans, in radians. | greater than 0 and not more than pi. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(circular_segment);
my $s = circular_segment(10, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=7.92645 cy=0.492333 ixx=0.816748
```

- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `i_shape`

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `i_shape( $depth, $top_width, $top_thickness, $bottom_width, $bottom_thickness, $web_thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(i_shape);`). Single precision: `i_shape_f32( $depth, $top_width, $top_thickness, $bottom_width, $bottom_thickness, $web_thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length | the total height; a length. | It must be a finite number greater than 0. |
  | `top_width` | number | length | the top flange width; a length. | It must be a finite number greater than 0. |
  | `top_thickness` | number | length | the top flange thickness; a length. | It must be a finite number greater than 0. |
  | `bottom_width` | number | length | the bottom flange width; a length. | It must be a finite number greater than 0. |
  | `bottom_thickness` | number | length | the bottom flange thickness; a length. | It must be a finite number greater than 0. |
  | `web_thickness` | number | length | the web thickness; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(i_shape);
my $s = i_shape(10, 6, 1, 4, 1, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=14 cy=5.64286 ixx=218.881
```

- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric`

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `i_shape_symmetric( $depth, $flange_width, $flange_thickness, $web_thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(i_shape_symmetric);`). Single precision: `i_shape_symmetric_f32( $depth, $flange_width, $flange_thickness, $web_thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flange_width` | number | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length | the thickness of a flange; less than half of `depth`; a length. | It must be a finite number greater than 0. |
  | `web_thickness` | number | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(i_shape_symmetric);
my $s = i_shape_symmetric(10, 6, 1, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=16 cy=5 ixx=265.333
```

- **Method:** It checks the inputs and stores them.

### `channel`

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `channel( $depth, $flange_width, $flange_thickness, $web_thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(channel);`). Single precision: `channel_f32( $depth, $flange_width, $flange_thickness, $web_thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flange_width` | number | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length | the thickness of a flange; less than half of `depth`; a length. | It must be a finite number greater than 0. |
  | `web_thickness` | number | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(channel);
my $s = channel(10, 5, 1, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=14 cy=5 ixx=224.667
```

- **Method:** It checks the inputs and stores them.

### `tee`

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `tee( $depth, $flange_width, $flange_thickness, $web_thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(tee);`). Single precision: `tee_f32( $depth, $flange_width, $flange_thickness, $web_thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flange_width` | number | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length | the thickness of a flange; less than `depth`; a length. | It must be a finite number greater than 0. |
  | `web_thickness` | number | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(tee);
my $s = tee(10, 6, 1, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=10.5 cy=7.35714 ixx=95.1607
```

- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `angle`

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `angle( $leg_x, $leg_y, $thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(angle);`). Single precision: `angle_f32( $leg_x, $leg_y, $thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg_x` | number | length | the length of the leg along x, with the corner; a length. | It must be a finite number greater than 0. |
  | `leg_y` | number | length | the length of the leg along y, with the corner; a length. | It must be a finite number greater than 0. |
  | `thickness` | number | length | the thickness of both legs; less than both legs; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(angle);
my $s = angle(6, 4, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=4.75 cy=0.986842 ixx=6.27001
```

- **Method:** It checks the inputs and stores them.

### `angle_equal`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `angle_equal( $leg, $thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(angle_equal);`). Single precision: `angle_equal_f32( $leg, $thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | number | length | the length of each leg, with the corner; a length. | It must be a finite number greater than 0. |
  | `thickness` | number | length | the thickness; less than `leg`; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(angle_equal);
my $s = angle_equal(5, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=4.75 cy=1.43421 ixx=11.2503
```

- **Method:** It checks the inputs and stores them.

### `z_shape`

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `z_shape( $depth, $flange_width, $flange_thickness, $web_thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(z_shape);`). Single precision: `z_shape_f32( $depth, $flange_width, $flange_thickness, $web_thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flange_width` | number | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length | the thickness of a flange; less than half of `depth`; a length. | It must be a finite number greater than 0. |
  | `web_thickness` | number | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(z_shape);
my $s = z_shape(10, 5, 1, 0.5);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=14 cy=5 ixx=224.667
```

- **Method:** It checks the inputs and stores them.

### `polygon`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `polygon( $vertices )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(polygon);`). Single precision: `polygon_f32( $vertices )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of `[x, y]` | length | a list of at least 3 corner points `[x, y]`, in one length unit. | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** There are fewer than 3 points (`Math::RiceMath::Sections::Error::TooFewVertices`), a coordinate is NaN or infinite (`Math::RiceMath::Sections::Error::InvalidInput`), the area is 0 (`Math::RiceMath::Sections::Error::ZeroArea`), or a result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`). The library does not check that the edges cross.
  To correct: Give each input a value inside its limits in the Inputs table. Give at least 3 points. Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area). Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(polygon);
my $s = polygon([ [0, 0], [4, 0], [4, 6], [0, 6] ]);
printf "area=%.6g cx=%.6g cy=%.6g\n", @{$s}{qw(area cx cy)};
```

```text
area=24 cx=2 cy=3
```

- **Method:** It applies Green's theorem to the edges.

### `polygon_plastic`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `polygon_plastic( $vertices )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(polygon_plastic);`). Single precision: `polygon_plastic_f32( $vertices )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of `[x, y]` | length | a list of at least 3 corner points `[x, y]`, in one length unit. | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** A hash ref with keys `zpx`, `zpy` (length^3) and `x_pna`, `y_pna` (length, the lines that split the area into equal halves).

- **Errors:** There are fewer than 3 points (`Math::RiceMath::Sections::Error::TooFewVertices`), a coordinate is NaN or infinite (`Math::RiceMath::Sections::Error::InvalidInput`), the area is 0 (`Math::RiceMath::Sections::Error::ZeroArea`), or a result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Give at least 3 points. Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area). Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(polygon_plastic);
my $p = polygon_plastic([ [0, 0], [4, 0], [4, 6], [0, 6] ]);
printf "zpx=%.6g zpy=%.6g x_pna=%.6g y_pna=%.6g\n", @{$p}{qw(zpx zpy x_pna y_pna)};
```

```text
zpx=36 zpy=24 x_pna=2 y_pna=3
```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `Composite::section` (Perl: `composite`)

- **In plain words:** Gives the section numbers of all parts together.

- **Call:** `composite( $parts )` in module `Math::RiceMath::Sections`. Single precision: `composite_f32( $parts )`. It also does the work of the Rust steps that make, fill and read a composite.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `parts` | array ref of hash refs | none | The parts of the section. Each hash ref has `shape`, `params`, `dx`, `dy`, `angle`, `weight`. | At least one part; every key is required; the weighted area must be greater than 0. |
  | `shape` | integer | none | The number of the shape in the [C shape table](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md#shapes-and-parts). 0 is a rectangle. | A shape number from that table. |
  | `params` | array ref of numbers | length | Up to 6 numbers for the shape, in the order of the C table. Pad unused places with 0. | Valid for that shape. |
  | `dx`, `dy` | number | length | How far the part moves along x and y. | Finite. |
  | `angle` | number | radians | The turn of the part about its own origin, counterclockwise. | Finite. |
  | `weight` | number | none | 1 for solid, -1 for a hole, or a ratio for another material. | Finite and not 0. |

- **Result:** A hash ref (a **section**) with 24 keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none).

- **Errors:** There is no part, or the weighted area is not greater than 0 (`Math::RiceMath::Sections::Error::ZeroArea`); or a result is out of range, or the centroid is outside the box of the parts (`Math::RiceMath::Sections::Error::OutOfRange`). `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0 (`Math::RiceMath::Sections::Error::InvalidInput`). A refused part changes nothing.
  To correct: Give each input a value inside its limits in the Inputs table. Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area). Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(composite);
my $parts = [
    { shape => 0, params => [ 4, 6 ], dx => 0, dy => 0, angle => 0, weight => 1 },
    { shape => 0, params => [ 2, 2 ], dx => 1, dy => 2, angle => 0, weight => -1 },
];
my $s = composite($parts);
printf "area=%.6g cy=%.6g ixx=%.6g\n", @{$s}{qw(area cy ixx)};
```

```text
area=20 cy=3 ixx=70.6667
```

- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

### `shift`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `shift( $m, $area, $dx, $dy )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(shift);`). Single precision: `shift_f32( $m, $area, $dx, $dy )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers. Call it by its full name, `Math::RiceMath::Sections::shift(...)`: `shift` is also a Perl built-in word.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | hash ref (`ixx`, `iyy`, `ixy`) | length^4 | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. | Use finite numbers. |
  | `area` | number | length^2 | the area of the shape, in unit^2. | none |
  | `dx` | number | length | the distance between the new axes and the centroid, in your length unit. | none |
  | `dy` | number | length | the distance between the new axes and the centroid, in your length unit. | none |

- **Result:** A hash ref with keys `ixx`, `iyy`, `ixy` (length^4), about the new axes.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

```perl
use Math::RiceMath::Sections ();
my $m = Math::RiceMath::Sections::shift( { ixx => 4, iyy => 1, ixy => 0.5 }, 24, 1, 2 );
printf "ixx=%.6g iyy=%.6g ixy=%.6g\n", @{$m}{qw(ixx iyy ixy)};
```

```text
ixx=100 iyy=25 ixy=48.5
```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `rotate( $m, $angle )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(rotate);`). Single precision: `rotate_f32( $m, $angle )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | hash ref (`ixx`, `iyy`, `ixy`) | length^4 | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. | Use finite numbers. |
  | `angle` | number | radians | the turn of the axes, in radians, counterclockwise. | none |

- **Result:** A hash ref with keys `ixx`, `iyy`, `ixy` (length^4), about the new axes.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

```perl
use Math::RiceMath::Sections qw(rotate);
my $m = rotate({ ixx => 4, iyy => 1, ixy => 0.5 }, 0.5);
printf "ixx=%.6g iyy=%.6g ixy=%.6g\n", @{$m}{qw(ixx iyy ixy)};
```

```text
ixx=2.88972 iyy=2.11028 ixy=1.53236
```

- **Method:** It applies the tensor rotation formulas.

### `principal`

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `principal( $m )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(principal);`). Single precision: `principal_f32( $m )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | hash ref (`ixx`, `iyy`, `ixy`) | length^4 | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. | Use finite numbers. |

- **Result:** A hash ref with keys `i1` (larger), `i2` (smaller) in length^4, and `theta` in radians, from the x axis to the axis of `i1`, in (-pi/2, pi/2].

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

```perl
use Math::RiceMath::Sections qw(principal);
my $p = principal({ ixx => 4, iyy => 1, ixy => 0.5 });
printf "i1=%.6g i2=%.6g theta=%.6g\n", @{$p}{qw(i1 i2 theta)};
```

```text
i1=4.08114 i2=0.918861 theta=-0.160875
```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### `torsion_circle`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `torsion_circle( $diameter )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_circle);`). Single precision: `torsion_circle_f32( $diameter )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length | the width of the bar; a length. | It must be a finite number greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** `diameter` is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_circle);
printf "j=%.6g\n", torsion_circle(100);
```

```text
j=9.81748e+06
```

- **Method:** It uses the exact formula for a circle.

### `torsion_hollow_circle`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `torsion_hollow_circle( $diameter, $thickness )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_hollow_circle);`). Single precision: `torsion_hollow_circle_f32( $diameter, $thickness )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length | the outer width; a length. | It must be a finite number greater than 0. |
  | `thickness` | number | length | the wall; less than half of `diameter`; a length. | It must be a finite number greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_hollow_circle);
printf "j=%.6g\n", torsion_hollow_circle(100, 5);
```

```text
j=3.37623e+06
```

- **Method:** It uses the exact formula for a ring.

### `torsion_ellipse`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `torsion_ellipse( $width, $height )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_ellipse);`). Single precision: `torsion_ellipse_f32( $width, $height )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length | the full size along x; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the full size along y; a length. | It must be a finite number greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_ellipse);
printf "j=%.6g\n", torsion_ellipse(4, 6);
```

```text
j=52.1988
```

- **Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `torsion_equilateral_triangle( $side )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_equilateral_triangle);`). Single precision: `torsion_equilateral_triangle_f32( $side )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | number | length | the length of one side; a length. | It must be a finite number greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** `side` is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_equilateral_triangle);
printf "j=%.6g\n", torsion_equilateral_triangle(10);
```

```text
j=216.506
```

- **Method:** It uses the exact formula for an equilateral triangle.

### `torsion_rectangle`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `torsion_rectangle( $width, $height )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_rectangle);`). Single precision: `torsion_rectangle_f32( $width, $height )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length | one side; a length. | It must be a finite number greater than 0. |
  | `height` | number | length | the other side; a length. | It must be a finite number greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0 (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is out of range (`Math::RiceMath::Sections::Error::OutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_rectangle);
printf "j=%.6g\n", torsion_rectangle(4, 6);
```

```text
j=75.1721
```

- **Method:** It sums an exact series.

### `torsion_thin_wall_closed`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `torsion_thin_wall_closed( $enclosed_area, $segments )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_thin_wall_closed);`). Single precision: `torsion_thin_wall_closed_f32( $enclosed_area, $segments )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosed_area` | number | length^2 | the area inside the wall midline, in unit^2. | finite and greater than 0. |
  | `segments` | array ref of `[length, thickness]` | length | a list of `[length, thickness]` pairs for the wall pieces, in your length unit. | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is not finite or is 0 (`Math::RiceMath::Sections::Error::OutOfRange`). The library does not check that the wall is thin or closed.
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_thin_wall_closed);
printf "j=%.6g\n", torsion_thin_wall_closed(100, [[10, 1], [10, 1], [10, 1], [10, 1]]);
```

```text
j=1000
```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `torsion_thin_wall_open_approx( $segments )` in module `Math::RiceMath::Sections` (import it with `use Math::RiceMath::Sections qw(torsion_thin_wall_open_approx);`). Single precision: `torsion_thin_wall_open_approx_f32( $segments )`; it rounds the inputs to 32-bit, computes in 32-bit and returns Perl numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | array ref of `[length, thickness]` | length | a list of `[length, thickness]` pairs for the strips, in your length unit. | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** One number: The the torsion constant, in unit^4.

- **Errors:** `segments` is empty or holds a bad number (`Math::RiceMath::Sections::Error::InvalidInput`), or the result is not finite or is 0 (`Math::RiceMath::Sections::Error::OutOfRange`). The library does not check that the strips are thin.
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To catch: `eval { ... }`, then `$@->isa('Math::RiceMath::Sections::Error::InvalidInput')` (use the class that you expect).

- **Example:**

```perl
use Math::RiceMath::Sections qw(torsion_thin_wall_open_approx);
printf "j=%.6g\n", torsion_thin_wall_open_approx([[10, 1], [10, 1]]);
```

```text
j=6.66667
```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

## Errors

Catch the exception with `eval`, then test its class with `->isa`. Each class below inherits from `Math::RiceMath::Sections::Error`. The class name ends with the suffix in the table.

| Class suffix | Cause | What to correct |
|---|---|---|
| `InvalidInput` | An input breaks a limit. | Give a value inside the limits in the Inputs table. |
| `TooFewVertices` | A polygon has fewer than 3 points. | Give at least 3 points. |
| `ZeroArea` | A polygon has area 0, or a composite has no positive weighted area. | Change the input so that the area is above 0. |
| `OutOfRange` | A result is outside the range of the float type. | Use smaller sizes, or the 64-bit function. |
| `NullPointer` | The C library got a null pointer. | Report this fault on the issues page. |
| `Panic` | The C library caught a Rust panic. | Report this fault on the issues page. |
| `UnknownError` | The C library gave an error kind that the module does not know. | Update the module and the C library together. |
| `LibraryNotFound` | The C library file was not found. | Build the library and set `RICEMATH_SECTIONS_LIB`. |

Fields of an error object (C errors):

- `status`: the encoded C code. It is `kind + 256 * (position + 1)` when a position is present.
- `kind`, `kind_name`: the error kind as a number and as a name such as `invalid_input`.
- `position`: the zero-based place of the argument, or `undef`.
- `field`: the name of the input, for example `width`.
- `reason`: the cause in words.
- `expected`, `found`, `index`, `expected_value`, `found_value`: numbers that are `undef` unless the C library marks them valid. A valid 0 is not the same as `undef`.
- `message`: the text. The object turns into this text in a string. `new(%fields)` makes an object and `throw(%fields)` throws it.
- `LibraryNotFound` has `kind_name` and `reason` only.

Perl can also raise ordinary exceptions for a wrong number of arguments or a wrong kind of value. Each call has its own buffers, so a saved exception keeps its details.

## Number types

- All numbers are Perl numbers. The function without a suffix computes in C `double` (64-bit). The `_f32` function rounds the inputs, computes in C `float` (32-bit) and returns Perl numbers.
- `sides` of `regular_polygon` is an unsigned 32-bit integer of at least 3.
- A **section** is a hash ref with these 24 numeric keys: `area` (length^2); `cx`, `cy` (length); `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2` (length^4); `theta` (radians); `rx`, `ry`, `r1`, `r2` (length); `c_left`, `c_right`, `c_bottom`, `c_top` (length); `zx_bottom`, `zx_top`, `zy_left`, `zy_right` (length^3); `zpx`, `zpy` (length^3, NaN when the shape has none). Test a missing plastic modulus with `POSIX::isnan($section->{zpx})`.
- `polygon` gives no plastic moduli. Call `polygon_plastic` for them.
- `vertices` is an array ref of `[x, y]` pairs. The last point joins the first by itself. `segments` is an array ref of `[length, thickness]` pairs. `m` is a hash ref with `ixx`, `iyy`, `ixy`.
- Use one length unit. Area is in length^2, moduli in length^3, second moments and torsion constants in length^4. Angles are in radians.

## Accuracy

The results were compared with reference values that were computed with 60 decimal digits, over 669 `f64` rows and 669 `f32` rows. The Perl module returns the same bits as the Rust library for every row. In the Rust library, the largest error is 0.1788 of the allowed error for `f64` and 0.2115 for `f32`. The Perl tests also check the error codes and the detail fields.

## Release notes

Newest first. This list holds only what a Perl user can see.

- **Perl module 0.1.1, not on CPAN.** The module is in the repository only. It has one function for each shape, for `polygon`, `polygon_plastic`, `composite`, the transforms and the seven torsion constants, each with an `_f32` twin.
- **Rust 0.1.1, 2026-12-08.** Closed-form shapes compute in your number type. The Perl module gives the same bits as the Rust library.
- **Rust 0.1.0, 2026-12-08.** First release of the Rust library on crates.io.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

FFI::Platypus calls the [C library](c-api.md), which calls the Rust core without
reimplementing the formulas. The Perl distribution has one runtime dependency,
FFI::Platypus 2.00 or later. It requires Perl 5.20 or later; tests use Test2::V0.
The C library is built separately and is not included in the distribution tarball.
The fixture replay checks every result field against the Rust core with equal bits,
including f32 results, and checks error codes and detail fields.

Run `nice -n 10 tools/gate.sh` from the repository root. The Perl steps are:

- `perl -Iperl/lib -c` for modules, tests, the example and `Makefile.PL`;
  `podchecker -warnings -warnings` for each module.
- `perlcritic --profile perl/.perlcriticrc` at severity 3. An exception must use
  `## no critic (Policy::Name) -- reason` with a named policy and a reason.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- A release C library build, generation of Rust fixture results, and
  `prove -I perl/lib -r perl/t`, with `RICEMATH_SECTIONS_LIB` and
  `RICEMATH_SECTIONS_RESULTS` set to those build outputs.

The gate reports skips when optional tools or Perl test dependencies are absent.
`20-docs.t` compares the source block below with the script, checks each output
line and names every export. `21-dist.t` copies the distribution into a temporary
directory outside the checkout, runs `perl Makefile.PL`, `make distcheck` and
`make dist`, and checks the tarball contents. It skips with a reason if `make`
is unavailable. Build products remain outside the checkout and are cleaned up.
The distribution's `MANIFEST` includes the example and both tests.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
