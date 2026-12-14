# Math::RiceMath::Sections, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

The Perl module `Math::RiceMath::Sections` calls the C library of this repository through FFI::Platypus. The C library calls the Rust core, so the formulas are the same.

## Install

The Perl module is in this repository only. It is in no package registry (not on CPAN). Build the C library and run the example from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-sections
cd ricemath-sections
cargo build --release -p ricemath-sections-capi
export RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so"
perl -I perl/lib perl/examples/example.pl
```

To install the modules, run `perl Makefile.PL INSTALL_BASE="$HOME/perl5"`, then `make` and `make install` in `perl/`. Add the library folder to `PERL5LIB`. Keep `RICEMATH_SECTIONS_LIB` set to the full path of the C library.

- **Perl version:** Perl 5.20 or later. FFI::Platypus 2.00 or later is the only run-time dependency. The tests use Test2::V0.
- **Platforms:** the C library builds on Linux (`.so`) and macOS (`.dylib`). The module reads `RICEMATH_SECTIONS_LIB`, then looks in `target/release/` of the checkout. If it finds no file, it throws `Math::RiceMath::Sections::Error::LibraryNotFound`.
- **Import line:** `use Math::RiceMath::Sections qw(rectangle polygon);` Nothing is exported by default. You can also call a function by its full name.

## Quick start

This program gets a result. It makes five calls, one of them in single precision, and catches an invalid rectangle at its end:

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

This program shows an error. The width 0 is not valid. The program catches the exception with `eval` and reads its fields:

```perl
use strict;
use warnings;
use Scalar::Util qw(blessed);
use Math::RiceMath::Sections qw(rectangle);

my $ok = eval { rectangle( 0, 6 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !blessed($error) || !$error->isa('Math::RiceMath::Sections::Error');
    printf "kind=%s field=%s reason=%s\n", $error->kind_name, $error->field, $error->reason;
}
```

```text
kind=invalid_input field=width reason=must be finite and greater than 0
```

## Functions

Each function returns one value and throws an exception object when it fails. Arguments are positional. Each function has an `_f32` twin. The twin rounds its inputs to C `float` and computes in single precision. The examples below need no more than the `use` line that each one shows.

| Function | Use |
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
| [`torsion_circle`](#torsion_circle) | Tells you how well a solid round bar resists twisting. |
| [`torsion_ellipse`](#torsion_ellipse) | Tells you how well a solid oval bar resists twisting. |
| [`torsion_equilateral_triangle`](#torsion_equilateral_triangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`torsion_hollow_circle`](#torsion_hollow_circle) | Tells you how well a round pipe resists twisting. |
| [`torsion_rectangle`](#torsion_rectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`torsion_thin_wall_closed`](#torsion_thin_wall_closed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) | Gives a close value for how well a thin open section resists twisting. |
| [`shift`](#shift) | Moves second moments from the centroid to a parallel axis. |
| [`rotate`](#rotate) | Turns the axes by an angle and gives the new second moments. |
| [`principal`](#principal) | Finds the largest and smallest second moments and the angle of the largest. |
| [`composite`](#composite) | Starts an empty composite section. |

Not in this language: `Shape::section`, `Angle::leg_x`, `Angle::leg_y`, `Angle::thickness`, `Angle::shear_centre`, `ZShape::depth`, `ZShape::flange_width`, `ZShape::flange_thickness`, `ZShape::web_thickness`, `ZShape::shear_centre`, `ZShape::warping_constant`, `Circle::diameter`, `HollowCircle::diameter`, `HollowCircle::thickness`, `Rectangle::width`, `Rectangle::height`, `Channel::shear_centre_x`, `Channel::warping_constant`, `Tee::shear_centre_y`, `CircularSector::annular`, `CircularSector::inner_radius`, `CircularSector::radius`, `CircularSector::half_angle`, `Semicircle::diameter`, `Composite::add`, `Composite::section`, `HollowRectangle::rounded`, `IShape::shear_centre_y`, `IShape::warping_constant`, `IShape::symmetric_filleted`, `IShape::root_radius`, `IShape::depth`, `IShape::top_width`, `IShape::top_thickness`, `IShape::bottom_width`, `IShape::bottom_thickness`, `IShape::web_thickness`, `CircularSegment::radius`, `CircularSegment::half_angle`, `polygon_batch`, `rectangle_batch`, `batch_kernel`.

## Errors

Catch an exception with `eval`. Test its class with `->isa`. Every class inherits from `Math::RiceMath::Sections::Error`. A class name below is that prefix and the suffix in the first column.

| Suffix | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput` | A dimension or other input is not valid. | The input that `field` names. |
| `Error::TooFewVertices` | A polygon has fewer than 3 vertices. | Give at least 3 vertices. |
| `Error::ZeroArea` | A polygon has zero area, or a composite has no positive area. | Give a shape or parts with an area. |
| `Error::OutOfRange` | A result is outside the range of the number type. | Use other sizes. |
| `Error::NullPointer` | The C library got a null pointer. | Report a fault. |
| `Error::Panic` | The C library caught a panic. | Report a fault. |
| `Error::UnknownError` | The C library gave an error kind that the module does not know. | Update the module. |
| `Error::LibraryNotFound` | The module found no C library file. | Set `RICEMATH_SECTIONS_LIB`. |

A C error object has these methods:

- `status`: the C status code. It is `kind + 256 * (position + 1)` when a position is present.
- `kind`, `kind_name`: the error kind as a number and as a name.
- `position`: the zero-based place of the bad argument, or `undef`.
- `field`: the name of the bad input.
- `reason`: the text of the cause. Empty text means no text.
- `expected`, `found`, `index`, `expected_value`, `found_value`: details. Each is `undef` when the C library gives no value. A valid 0 is not `undef`.

An object turns into text with `message`. `new(%fields)` makes an object and `throw(%fields)` throws it. `LibraryNotFound` has `kind_name` and `reason` only. A wrong argument count can also give an ordinary Perl exception.

## Number types

All numbers are Perl numbers. A function without a suffix computes in `double` (64-bit). A function with the suffix `_f32` rounds its inputs to `float` (32-bit), computes in `float`, and returns Perl numbers. The library has no units: use one length unit for all inputs. Then areas are in unit^2, section moduli in unit^3, and second moments and torsion constants in unit^4. Angles are in radian.

A section is a hash ref with these 24 keys:

| Field | Meaning |
|---|---|
| `area` | Area, in unit^2. |
| `cx`, `cy` | Centroid, in the frame of the input, in length. |
| `ixx`, `iyy`, `ixy` | Second moments and product of inertia about the centroid, in unit^4. |
| `polar` | `ixx + iyy`, in unit^4. It is not the torsion constant. |
| `i1`, `i2`, `theta` | Principal second moments (`i1` is the larger) in unit^4, and the angle in radian from the x axis to the axis of `i1`. |
| `rx`, `ry`, `r1`, `r2` | Radii of gyration about the x axis, the y axis and the principal axes, in length. |
| `c_left`, `c_right`, `c_bottom`, `c_top` | Distance from the centroid to each side of the bounding box, in length. |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | Elastic section moduli, in unit^3. |
| `zpx`, `zpy` | Plastic section moduli, in unit^3. They are NaN when there is no closed form. Test with `POSIX::isnan`. |

A plastic result has `zpx`, `zpy`, `x_pna` and `y_pna`. A moments result has `ixx`, `iyy` and `ixy`. A principal result has `i1`, `i2` and `theta`. A torsion function returns one number, the torsion constant `J`. It is not `polar`.

`vertices` is an array ref of `[x, y]` pairs. The last point joins to the first. Either direction is accepted. A polygon needs at least 3 vertices and a nonzero area. The library does not check that edges cross. `segments` is an array ref of `[length, thickness]` pairs. `m` is a hash ref with `ixx`, `iyy` and `ixy`. `sides` is an integer of 3 or more. Half angles are in (0, pi]. A standard shape has its origin at the lower-left corner of its bounding box. A polygon or a composite keeps your frame.

Words used on this page:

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

## Accuracy

The tests compare every result field of every function with the Rust core. The Perl result must have the same bits as the Rust result, for `double` and for `float`, and the error codes and the detail fields must be the same. The largest difference from the Rust core is 0.

The Rust core, compared with its reference values (60-digit calculations), has a largest error of 0.1788 of the allowed limit for 64-bit numbers and 0.2115 of the limit for 32-bit numbers. The Perl results have the same errors, because they have the same bits.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

### 0.1.1 (not on CPAN)

- The Perl module `Math::RiceMath::Sections` has the version of the Rust crate. It is in this repository only, in no package registry. Build it from a checkout (see [Install](#install)).
- It gives every shape function, `polygon` and `polygon_plastic`, `composite`, `shift`, `rotate` and `principal`, and the torsion functions, each with an `_f32` form.
- The results have the same bits as the Rust library on the same inputs.
- The warping constants and the shear centres of the Rust crate have no Perl function.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

This part is for people who work on the module.

- FFI::Platypus calls the [C library](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md). The C library is built apart. It is not in the distribution tarball.
- A shape is given to the C library by its number. `params` holds up to six numbers in the table order of the shape.
- Each call owns its output and diagnostic buffers. A saved exception keeps its own diagnostics. The C library has no global error state.
- The gate runs `perl -c`, `podchecker`, `perlcritic` (severity 3), `perltidy` and `prove -I perl/lib -r perl/t`. It skips a step when its tool is missing.
- `perl/t/20-docs.t` checks the first example and its output. `perl/t/22-pages.t` runs every example of this page and compares its output with the text that follows it. `perl/t/21-dist.t` builds the distribution in a temporary folder.
- An exception for perlcritic is written `## no critic (Policy::Name) -- reason`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
