# Math::RiceMath::Sections, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

The Perl module `Math::RiceMath::Sections` calls the C library of this repository through FFI::Platypus. The C library calls the Rust core, so the formulas are the same.

## Install

The module needs the C library, `libricemath_sections_capi`. Download a prebuilt library from [the releases page](https://github.com/ricemath/ricemath-sections/releases) and set `RICEMATH_SECTIONS_LIB` to its full path. You can also install the C library in a system folder. The module then finds it without `RICEMATH_SECTIONS_LIB`.

Install the Perl module from CPAN with this command:

```sh
cpanm Math::RiceMath::Sections
```

See the module on MetaCPAN: [https://metacpan.org/pod/Math::RiceMath::Sections](https://metacpan.org/pod/Math::RiceMath::Sections).

To build the C library and the module from source, use the steps below. They need a checkout of this repository. The Perl module is in the `perl/` folder.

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
| [`hollow_rectangle_rounded`](#hollow_rectangle_rounded) | Makes a hollow rectangle with rounded outer corners. |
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
| [`i_shape_symmetric_filleted`](#i_shape_symmetric_filleted) | Makes an I beam with four circular root fillets. |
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
| [`torsion_constant_fem`](#torsion_constant_fem) | Estimates how well a meshed section resists twisting. |
| [`warping_constant_fem`](#warping_constant_fem) | Estimates how much a meshed section warps when it twists. |
| [`shear_centre_trefftz`](#shear_centre_trefftz) | Finds the point where a sideways load causes no twist. |
| [`shear_areas_pilkey`](#shear_areas_pilkey) | Finds shear areas from strain energy using the Pilkey method. |
| [`shear_areas_cowper`](#shear_areas_cowper) | Finds shear areas from the mean shear angle using the Cowper method. |
| [`composite`](#composite) | Starts an empty composite section. |

Not in this language: `Shape::section`, `Angle::leg_x`, `Angle::leg_y`, `Angle::thickness`, `Angle::shear_centre`, `ZShape::depth`, `ZShape::flange_width`, `ZShape::flange_thickness`, `ZShape::web_thickness`, `ZShape::shear_centre`, `ZShape::warping_constant`, `Circle::diameter`, `HollowCircle::diameter`, `HollowCircle::thickness`, `Rectangle::width`, `Rectangle::height`, `Channel::shear_centre_x`, `Channel::warping_constant`, `Tee::shear_centre_y`, `CircularSector::annular`, `CircularSector::inner_radius`, `CircularSector::radius`, `CircularSector::half_angle`, `Semicircle::diameter`, `Composite::add`, `Composite::section`, `HollowRectangle::rounded`, `IShape::shear_centre_y`, `IShape::warping_constant`, `IShape::symmetric_filleted`, `IShape::root_radius`, `IShape::depth`, `IShape::top_width`, `IShape::top_thickness`, `IShape::bottom_width`, `IShape::bottom_thickness`, `IShape::web_thickness`, `CircularSegment::radius`, `CircularSegment::half_angle`, `polygon_batch`, `rectangle_batch`, `batch_kernel`.

### `rectangle`

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `Math::RiceMath::Sections::rectangle($width, $height)`. Single precision: `rectangle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length unit | the size along x; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the size along y; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height). The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `circle`

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `Math::RiceMath::Sections::circle($diameter)`. Single precision: `circle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length unit | the width of the circle; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter). The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the input and stores it.

### `hollow_circle`

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `Math::RiceMath::Sections::hollow_circle($diameter, $thickness, $thickness)`. Single precision: `hollow_circle_f32`.
- **Inputs:** none.
- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `hollow_rectangle`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `Math::RiceMath::Sections::hollow_rectangle($width, $height, $thickness, $thickness)`. Single precision: `hollow_rectangle_f32`.
- **Inputs:** none.
- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `hollow_rectangle_rounded`

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:** `Math::RiceMath::Sections::hollow_rectangle_rounded($width, $height, $thickness, $outer_radius)`. Single precision: `hollow_rectangle_rounded_f32`.
- **Inputs:** `width`, `height`, and `thickness` are lengths. `outer_radius` must be greater than the wall thickness and less than half the width and half the height. All inputs must be finite and positive.
- **Units:** lengths L, area L², moments L⁴, moduli L³.
- **Result:** A shape value with the section fields.
- **Errors:** `InvalidInput` for invalid dimensions or radius.
- **Example:** `hollow_rectangle_rounded(6, 4, 0.5, 1)`.

### `ellipse`

**In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `Math::RiceMath::Sections::ellipse($width, $height)`. Single precision: `ellipse_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length unit | the full size along x; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the full size along y; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height). The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `hollow_ellipse`

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `Math::RiceMath::Sections::hollow_ellipse($width, $height, $inner_width, $inner_height)`. Single precision: `hollow_ellipse_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length unit | the outer size along x; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the outer size along y; a length | It must be a finite number greater than 0. |
  | `inner_width` | number | length unit | the inner size along x; less than `width`; a length | It must be a finite number greater than 0. |
  | `inner_height` | number | length unit | the inner size along y; less than `height`; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

## Straight-edged shapes

### `triangle`

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `Math::RiceMath::Sections::triangle($base, $height, $apex_offset)`. Single precision: `triangle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | number | length unit | the bottom edge; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the height; a length | It must be a finite number greater than 0. |
  | `apex_offset` | number | none | the sideways position of the top point | any finite number. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `trapezoid`

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `Math::RiceMath::Sections::trapezoid($bottom_width, $top_width, $height)`. Single precision: `trapezoid_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bottom_width` | number | length unit | the bottom edge; a length | It must be a finite number greater than 0. |
  | `top_width` | number | length unit | the top edge; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the height; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height). The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `regular_polygon`

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `Math::RiceMath::Sections::regular_polygon($sides, $circumradius)`. Single precision: `regular_polygon_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sides` | number | none | the number of sides, a whole number of 3 or more | see meaning |
  | `circumradius` | number | length unit | the distance from the middle to a corner; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

## Circular parts

### `circular_sector`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `Math::RiceMath::Sections::circular_sector($radius, $half_angle)`. Single precision: `circular_sector_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | length unit | the radius; a length | It must be a finite number greater than 0. |
  | `half_angle` | number | radian | half of the opening angle, in radians | greater than 0 and not more than pi. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `semicircle`

**In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `Math::RiceMath::Sections::semicircle($diameter)`. Single precision: `semicircle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length unit | the width of the full circle; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter). The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the input and stores it.

### `circular_segment`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `Math::RiceMath::Sections::circular_segment($radius, $half_angle)`. Single precision: `circular_segment_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | length unit | the radius; a length | It must be a finite number greater than 0. |
  | `half_angle` | number | radian | half of the angle that the cut spans, in radians | greater than 0 and not more than pi. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `i_shape`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `Math::RiceMath::Sections::i_shape($depth, $top_width, $top_thickness, $bottom_width, $bottom_thickness, $web_thickness)`. Single precision: `i_shape_f32`.
- **Inputs:** none.
- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric`

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `Math::RiceMath::Sections::i_shape_symmetric($depth, $flange_width, $flange_thickness, $web_thickness)`. Single precision: `i_shape_symmetric_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | number | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length unit | the thickness of a flange; less than half of `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | number | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `i_shape_symmetric_filleted`

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:** `Math::RiceMath::Sections::i_shape_symmetric_filleted($depth, $flange_width, $flange_thickness, $web_thickness, $root_radius)`. Single precision: `i_shape_symmetric_filleted_f32`.
- **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, and `root_radius` are lengths. Each must be finite and greater than 0. The radius must also be less than half the clear web height and half the flange overhang.
- **Units:** lengths L, area L², moments L⁴, moduli L³.
- **Result:** A shape value with the section fields.
- **Errors:** `InvalidInput` for invalid dimensions or radius.
- **Example:** `i_shape_symmetric_filleted(10, 6, 1, 0.5, 0.75)`.

### `channel`

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `Math::RiceMath::Sections::channel($depth, $flange_width, $flange_thickness, $web_thickness)`. Single precision: `channel_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | number | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length unit | the thickness of a flange; less than half of `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | number | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `tee`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `Math::RiceMath::Sections::tee($depth, $flange_width, $flange_thickness, $web_thickness)`. Single precision: `tee_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | number | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length unit | the thickness of a flange; less than `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | number | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `angle`

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `Math::RiceMath::Sections::angle($leg_x, $leg_y, $thickness)`. Single precision: `angle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg_x` | number | length unit | the length of the leg along x, with the corner; a length | It must be a finite number greater than 0. |
  | `leg_y` | number | length unit | the length of the leg along y, with the corner; a length | It must be a finite number greater than 0. |
  | `thickness` | number | length unit | the thickness of both legs; less than both legs; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `angle_equal`

**In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `Math::RiceMath::Sections::angle_equal($leg, $thickness)`. Single precision: `angle_equal_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | number | length unit | the length of each leg, with the corner; a length | It must be a finite number greater than 0. |
  | `thickness` | number | length unit | the thickness; less than `leg`; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `z_shape`

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `Math::RiceMath::Sections::z_shape($depth, $flange_width, $flange_thickness, $web_thickness)`. Single precision: `z_shape_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | number | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | number | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | number | length unit | the thickness of a flange; less than half of `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | number | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** A shape value. Call `Shape::section` on it to get the numbers. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. The function throws `Math::RiceMath::Sections::Error::InvalidInput`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It checks the inputs and stores them.

### `polygon`

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `Math::RiceMath::Sections::polygon($vertices)`. Single precision: `polygon_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref | length unit | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross. The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::TooFewVertices` or `Math::RiceMath::Sections::Error::ZeroArea` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It applies Green's theorem to the edges.

### `polygon_plastic`

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `Math::RiceMath::Sections::polygon_plastic($vertices)`. Single precision: `polygon_plastic_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref | length unit | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit). Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::TooFewVertices` or `Math::RiceMath::Sections::Error::ZeroArea` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `torsion_circle`

**In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `Math::RiceMath::Sections::torsion_circle($diameter)`. Single precision: `torsion_circle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length unit | the width of the bar; a length | It must be a finite number greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It uses the exact formula for a circle.

### `torsion_ellipse`

**In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `Math::RiceMath::Sections::torsion_ellipse($width, $height)`. Single precision: `torsion_ellipse_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length unit | the full size along x; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the full size along y; a length | It must be a finite number greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It uses the exact formula for an ellipse.

### `torsion_equilateral_triangle`

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `Math::RiceMath::Sections::torsion_equilateral_triangle($side)`. Single precision: `torsion_equilateral_triangle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | number | length unit | the length of one side; a length | It must be a finite number greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It uses the exact formula for an equilateral triangle.

### `torsion_hollow_circle`

**In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `Math::RiceMath::Sections::torsion_hollow_circle($diameter, $thickness)`. Single precision: `torsion_hollow_circle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | length unit | the outer width; a length | It must be a finite number greater than 0. |
  | `thickness` | number | length unit | the wall; less than half of `diameter`; a length | It must be a finite number greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`). The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It uses the exact formula for a ring.

### `torsion_rectangle`

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `Math::RiceMath::Sections::torsion_rectangle($width, $height)`. Single precision: `torsion_rectangle_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length unit | one side; a length | It must be a finite number greater than 0. |
  | `height` | number | length unit | the other side; a length | It must be a finite number greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It sums an exact series.

### `torsion_thin_wall_closed`

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `Math::RiceMath::Sections::torsion_thin_wall_closed($enclosed_area, $segments)`. Single precision: `torsion_thin_wall_closed_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosed_area` | number | none | the area inside the wall midline, in unit^2 | finite and greater than 0. |
  | `segments` | array ref | length unit | a list of `[length, thickness]` pairs for the wall pieces, in your length unit | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed. The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `torsion_thin_wall_open_approx`

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `Math::RiceMath::Sections::torsion_thin_wall_open_approx($segments)`. Single precision: `torsion_thin_wall_open_approx_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | array ref | length unit | a list of `[length, thickness]` pairs for the strips, in your length unit | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** The the torsion constant, in unit^4. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin. The function throws `Math::RiceMath::Sections::Error::InvalidInput` or `Math::RiceMath::Sections::Error::OutOfRange`. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

## Batch

### `shift`

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `Math::RiceMath::Sections::shift($m, $area, $dx)`. Single precision: `shift_f32`.
- **Inputs:** none.
- **Result:** A `Moments` record about the new axes. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The function throws an error object. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `rotate`

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `Math::RiceMath::Sections::rotate($m, $angle)`. Single precision: `rotate_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | hash ref | none | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4 | Use finite numbers. |
  | `angle` | number | radian | the turn of the axes, in radians, counterclockwise | see meaning |

- **Result:** A `Moments` record about the turned axes. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The function throws an error object. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It applies the tensor rotation formulas.

### `principal`

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `Math::RiceMath::Sections::principal($m)`. Single precision: `principal_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | hash ref | none | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4 | Use finite numbers. |

- **Result:** A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2]. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. The function throws an error object. Catch it with `eval` and read `$@->field` and `$@->reason`. Correct the input that `field` names.
- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

## Torsion constants

### `composite`

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

- **Call:** `Math::RiceMath::Sections::composite()`. Single precision: `composite_f32`.
- **Inputs:** none.
- **Result:** An empty `Composite`. Perl gives a number or a hash ref. Fields use the lower case names of the Rust result.
- **Errors:** none. The function never fails.
- **Method:** It sets all sums to 0.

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

## Finite-element sections

### torsion_constant_fem

**In plain words:** Estimates how well a meshed section resists twisting.

Call `torsion_constant_fem($nodes, $triangles)`. Single precision: `torsion_constant_fem_f32`.

**Inputs:** `nodes` is an array ref of finite `[x, y]` coordinates in one length unit. `triangles` is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked.

**Result:** One number, the torsion constant J, in unit^4.

**It fails when:** `TooFewVertices` for fewer than three nodes; `ZeroArea` for a flat or repeated-corner triangle; `InvalidInput` with field `nodes` for nonfinite coordinates or `triangles` for bad indices, unused nodes or separate pieces; `OutOfRange` when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception.

**Method:** Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

This small mesh shows the call. It needs refinement for engineering use.

<!-- fem-example: torsion_constant_fem -->
```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_constant_fem);
my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
my $result = torsion_constant_fem($nodes, $triangles);
printf "%.6f\n", $result;
```

```text
0.733333
```

### warping_constant_fem

**In plain words:** Estimates how much a meshed section warps when it twists.

Call `warping_constant_fem($nodes, $triangles)`. Single precision: `warping_constant_fem_f32`.

**Inputs:** `nodes` is an array ref of finite `[x, y]` coordinates in one length unit. `triangles` is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked.

**Result:** One number, the warping constant Cw about the shear centre, in unit^6.

**It fails when:** `TooFewVertices` for fewer than three nodes; `ZeroArea` for a flat or repeated-corner triangle; `InvalidInput` with field `nodes` for nonfinite coordinates or `triangles` for bad indices, unused nodes or separate pieces; `OutOfRange` when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception.

**Method:** Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

This small mesh shows the call. It needs refinement for engineering use.

<!-- fem-example: warping_constant_fem -->
```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(warping_constant_fem);
my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
my $result = warping_constant_fem($nodes, $triangles);
printf "%.6f\n", $result;
```

```text
0.004444
```

### shear_centre_trefftz

**In plain words:** Finds the point where a sideways load causes no twist.

Call `shear_centre_trefftz($nodes, $triangles)`. Single precision: `shear_centre_trefftz_f32`.

**Inputs:** `nodes` is an array ref of finite `[x, y]` coordinates in one length unit. `triangles` is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked.

**Result:** An array ref `[x, y]`, the shear centre in the frame and length unit of the input.

**It fails when:** `TooFewVertices` for fewer than three nodes; `ZeroArea` for a flat or repeated-corner triangle; `InvalidInput` with field `nodes` for nonfinite coordinates or `triangles` for bad indices, unused nodes or separate pieces; `OutOfRange` when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception.

**Method:** Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

This small mesh shows the call. It needs refinement for engineering use.

<!-- fem-example: shear_centre_trefftz -->
```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(shear_centre_trefftz);
my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
my $result = shear_centre_trefftz($nodes, $triangles);
printf "%.6f %.6f\n", @{$result};
```

```text
1.000000 0.500000
```

### shear_areas_pilkey

**In plain words:** Finds shear areas from strain energy using the Pilkey method.

Call `shear_areas_pilkey($nodes, $triangles, $poisson_ratio)`. Single precision: `shear_areas_pilkey_f32`.

**Inputs:** `nodes` is an array ref of finite `[x, y]` coordinates in one length unit. `triangles` is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked. `poisson_ratio` is unitless, finite, and must satisfy `-1 < poisson_ratio <= 0.5`.

**Result:** A hash ref with `asy` and `asz` in unit^2, and the unitless coefficients `ky = asy / area` and `kz = asz / area`. `asy` acts along the first coordinate, `asz` along the second.

**It fails when:** `TooFewVertices` for fewer than three nodes; `ZeroArea` for a flat or repeated-corner triangle; `InvalidInput` with field `nodes` for nonfinite coordinates or `triangles` for bad indices, unused nodes or separate pieces; `OutOfRange` when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception. An invalid ratio gives `InvalidInput` with field `poisson_ratio`.

**Method:** Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

This small mesh shows the call. It needs refinement for engineering use.

<!-- fem-example: shear_areas_pilkey -->
```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(shear_areas_pilkey);
my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
my $result = shear_areas_pilkey($nodes, $triangles, 0.3);
printf "%.6f %.6f %.6f %.6f\n", @{$result}{qw(asy asz ky kz)};
```

```text
1.998670 1.708797 0.999335 0.854398
```

### shear_areas_cowper

**In plain words:** Finds shear areas from the mean shear angle using the Cowper method.

Call `shear_areas_cowper($nodes, $triangles, $poisson_ratio)`. Single precision: `shear_areas_cowper_f32`.

**Inputs:** `nodes` is an array ref of finite `[x, y]` coordinates in one length unit. `triangles` is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked. `poisson_ratio` is unitless, finite, and must satisfy `-1 < poisson_ratio <= 0.5`.

**Result:** A hash ref with `asy` and `asz` in unit^2, and the unitless coefficients `ky = asy / area` and `kz = asz / area`. `asy` acts along the first coordinate, `asz` along the second.

**It fails when:** `TooFewVertices` for fewer than three nodes; `ZeroArea` for a flat or repeated-corner triangle; `InvalidInput` with field `nodes` for nonfinite coordinates or `triangles` for bad indices, unused nodes or separate pieces; `OutOfRange` when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception. An invalid ratio gives `InvalidInput` with field `poisson_ratio`.

**Method:** Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

This small mesh shows the call. It needs refinement for engineering use.

<!-- fem-example: shear_areas_cowper -->
```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(shear_areas_cowper);
my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
my $result = shear_areas_cowper($nodes, $triangles, 0.3);
printf "%.6f %.6f %.6f %.6f\n", @{$result}{qw(asy asz ky kz)};
```

```text
2.000000 2.000000 1.000000 1.000000
```

## Accuracy

The FEM tests compare mesh results with closed forms and check both precisions at the discretisation tolerances. The other tests compare every result field with the Rust core. The Perl result must have the same bits as the Rust result, for `double` and for `float`, and the error codes and the detail fields must be the same. The largest difference from the Rust core is 0.

The Rust core, compared with its reference values (60-digit calculations), has a largest error of 0.1788 of the allowed limit for 64-bit numbers and 0.2115 of the limit for 32-bit numbers. The Perl results have the same errors, because they have the same bits.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md).

### 0.1.2 (not on CPAN)

- The Perl module `Math::RiceMath::Sections` has the version of the Rust crate. It is in this repository only, in no package registry. Build it from a checkout (see [Install](#install)).
- It gives every shape function, `polygon` and `polygon_plastic`, `composite`, `shift`, `rotate` and `principal`, and the torsion functions, each with an `_f32` form.
- The results have the same bits as the Rust library on the same inputs.
- The warping constants and the shear centres of the Rust crate have no Perl function.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Root fillets and tapered flanges

### `channel_filleted`

**In plain words:** Makes a channel with two rounded inside corners.

**Call:** `my $s = channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25);` Use `channel_filleted_f32` for single precision.

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A hash reference. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are undef.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Errors are typed Perl exceptions.

<!-- formed-example: channel_filleted -->
```perl
use Math::RiceMath::Sections qw(channel_filleted);
my $s = channel_filleted(10.0, 6.0, 1.0, 0.5, 0.25);
printf "area: %.10g\n", $s->{area};
```
```text
area: 16.02682523
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `tee_filleted`

**In plain words:** Makes a tee with two rounded corners below the flange.

**Call:** `my $s = tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25);` Use `tee_filleted_f32` for single precision.

**Inputs:** `depth flange_width flange_thickness web_thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A hash reference. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are undef.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Errors are typed Perl exceptions.

<!-- formed-example: tee_filleted -->
```perl
use Math::RiceMath::Sections qw(tee_filleted);
my $s = tee_filleted(10.0, 6.0, 1.0, 0.5, 0.25);
printf "area: %.10g\n", $s->{area};
```
```text
area: 10.52682523
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `angle_filleted`

**In plain words:** Makes an angle with one rounded inside corner.

**Call:** `my $s = angle_filleted(6.0, 10.0, 1.0, 0.25);` Use `angle_filleted_f32` for single precision.

**Inputs:** `leg_x leg_y thickness root_radius`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A hash reference. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are undef.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Errors are typed Perl exceptions.

<!-- formed-example: angle_filleted -->
```perl
use Math::RiceMath::Sections qw(angle_filleted);
my $s = angle_filleted(6.0, 10.0, 1.0, 0.25);
printf "area: %.10g\n", $s->{area};
```
```text
area: 15.01341261
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `i_shape_symmetric_tapered`

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Call:** `my $s = i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1);` Use `i_shape_symmetric_tapered_f32` for single precision.

**Inputs:** `depth flange_width flange_thickness web_thickness slope`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A hash reference. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are undef.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Errors are typed Perl exceptions.

<!-- formed-example: i_shape_symmetric_tapered -->
```perl
use Math::RiceMath::Sections qw(i_shape_symmetric_tapered);
my $s = i_shape_symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1);
printf "area: %.10g\n", $s->{area};
```
```text
area: 17.5125
```

**Method:** Exact integration of added root pieces or of the straight outline.

### `channel_tapered`

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Call:** `my $s = channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1);` Use `channel_tapered_f32` for single precision.

**Inputs:** `depth flange_width flange_thickness web_thickness slope`. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge.

**Result:** A hash reference. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section. Missing plastic moduli are undef.

**It fails when:** Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Errors are typed Perl exceptions.

<!-- formed-example: channel_tapered -->
```perl
use Math::RiceMath::Sections qw(channel_tapered);
my $s = channel_tapered(10.0, 6.0, 1.0, 0.5, 0.1);
printf "area: %.10g\n", $s->{area};
```
```text
area: 19.025
```

**Method:** Exact integration of added root pieces or of the straight outline.


## Technical notes

This part is for people who work on the module.

- FFI::Platypus calls the [C library](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md). The C library is built apart. It is not in the distribution tarball.
- A shape is given to the C library by its number. `params` holds up to six numbers in the table order of the shape.
- Each call owns its output and diagnostic buffers. A saved exception keeps its own diagnostics. The C library has no global error state.
- The gate runs `perl -c`, `podchecker`, `perlcritic` (severity 3), `perltidy` and `prove -I perl/lib -r perl/t`. It skips a step when its tool is missing.
- `perl/t/20-docs.t` checks the first example and its output. `perl/t/22-pages.t` runs every example of this page and compares its output with the text that follows it. `perl/t/21-dist.t` builds the distribution in a temporary folder.
- An exception for perlcritic is written `## no critic (Policy::Name) -- reason`.

### Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change. Use this part only when you have a measured number with a standard deviation.

A plain call and an uncertain call, side by side. The uncertain call takes one `{ value => ..., std_dev => ... }` hash for each input, in the same order. A plain number and a hash can be mixed. The result has the same value bits, `std_dev`, `gradient`, `warnings` and `unavailable`.

```perl
my $plain    = torsion_circle(10);
my $measured = torsion_circle( { value => 10, std_dev => 0.1 } );
# $measured->{value} == $plain; $measured->{std_dev} is 39.2699...; $measured->{gradient}[0] is 392.699...
```

The inputs count as independent. If they are linked, use `gradient` with your own correlation matrix: variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. A `std_dev` of 0 is an exact input. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

When an input is within 2 standard deviations of its limit, the result is complete, `warnings` names the input and the module calls `carp`. An output with no correct `std_dev` is `undef`, and `unavailable` maps its name to the reason. An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
