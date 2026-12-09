# Perl binding

## Status

`Math::RiceMath::Sections` in `perl/` is version 0.1.1 and is not on CPAN.
It computes geometry only: no units, material properties, shape database or design code checks.
Use one length unit throughout. Areas have unit^2, section moduli unit^3, and second
moments and torsion constants unit^4. Angles are in radians.

## Why this route

FFI::Platypus calls the [C library](c-api.md), which calls the Rust core without
reimplementing the formulas. The Perl distribution has one runtime dependency,
FFI::Platypus 2.00 or later. It requires Perl 5.20 or later; tests use Test2::V0.
The C library is built separately and is not included in the distribution tarball.
The fixture replay checks every result field against the Rust core with equal bits,
including f32 results, and checks error codes and detail fields.

## Setup

From the repository root, build the shared library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-sections-capi
export RICEMATH_SECTIONS_LIB="$PWD/target/release/libricemath_sections_capi.so"
perl -I perl/lib perl/examples/example.pl
```

Install FFI::Platypus and Test2::V0 in your Perl environment first. On macOS, use
`libricemath_sections_capi.dylib`. The loader uses an existing file named by
`RICEMATH_SECTIONS_LIB`, then tries the repository's `target/release/` shared library.
If neither file exists, it throws `Math::RiceMath::Sections::Error::LibraryNotFound`
with the attempted paths. The operating system must also be able to load the library.

To install the Perl modules locally, from `perl/` run:

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make install
```

Use the installed library directory in `PERL5LIB` as appropriate for your Perl.
Keep `RICEMATH_SECTIONS_LIB` set to the absolute path of the separately built C library.
No publication or CPAN upload is needed.

## API

Nothing is exported by default. Import the functions you need with
`use Math::RiceMath::Sections qw(rectangle polygon);`, or call them by their full names.
Each table row names both exports. The unsuffixed function uses C `double` (f64);
the `_f32` function rounds inputs and computes in C `float`, returning Perl numbers.
Arguments are positional, in the order shown. Each function returns one scalar,
usually a hash reference; it throws on a nonzero C status.

| Functions | Arguments | Result |
|---|---|---|
| `rectangle`, `rectangle_f32` | `width, height` | section |
| `circle`, `circle_f32` | `diameter` | section |
| `hollow_circle`, `hollow_circle_f32` | `diameter, thickness` | section |
| `hollow_rectangle`, `hollow_rectangle_f32` | `width, height, thickness` | section |
| `ellipse`, `ellipse_f32` | `width, height` | section |
| `hollow_ellipse`, `hollow_ellipse_f32` | `width, height, inner_width, inner_height` | section |
| `triangle`, `triangle_f32` | `base, height, apex_offset` | section |
| `trapezoid`, `trapezoid_f32` | `bottom_width, top_width, height` | section |
| `regular_polygon`, `regular_polygon_f32` | `sides, circumradius` | section |
| `circular_sector`, `circular_sector_f32` | `radius, half_angle` | section |
| `circular_segment`, `circular_segment_f32` | `radius, half_angle` | section |
| `semicircle`, `semicircle_f32` | `diameter` | section |
| `i_shape`, `i_shape_f32` | `depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness` | section |
| `i_shape_symmetric`, `i_shape_symmetric_f32` | `depth, flange_width, flange_thickness, web_thickness` | section |
| `channel`, `channel_f32` | `depth, flange_width, flange_thickness, web_thickness` | section |
| `tee`, `tee_f32` | `depth, flange_width, flange_thickness, web_thickness` | section |
| `angle`, `angle_f32` | `leg_x, leg_y, thickness` | section |
| `angle_equal`, `angle_equal_f32` | `leg, thickness` | section |
| `z_shape`, `z_shape_f32` | `depth, flange_width, flange_thickness, web_thickness` | section |
| `composite`, `composite_f32` | `parts` | section |
| `torsion_circle`, `torsion_circle_f32` | `diameter` | scalar |
| `torsion_hollow_circle`, `torsion_hollow_circle_f32` | `diameter, thickness` | scalar |
| `torsion_ellipse`, `torsion_ellipse_f32` | `width, height` | scalar |
| `torsion_equilateral_triangle`, `torsion_equilateral_triangle_f32` | `side` | scalar |
| `torsion_rectangle`, `torsion_rectangle_f32` | `width, height` | scalar |
| `torsion_thin_wall_closed`, `torsion_thin_wall_closed_f32` | `enclosed_area, segments` | scalar |
| `torsion_thin_wall_open_approx`, `torsion_thin_wall_open_approx_f32` | `segments` | scalar |
| `shift`, `shift_f32` | `m, area, dx, dy` | moments |
| `rotate`, `rotate_f32` | `m, angle` | moments |
| `principal`, `principal_f32` | `m` | principal |
| `polygon_plastic`, `polygon_plastic_f32` | `vertices` | plastic |
| `polygon`, `polygon_f32` | `vertices` | section |

A **section** is a hash reference with these 24 numeric keys:

| Keys | Meaning |
|---|---|
| `area` | Area |
| `cx`, `cy` | Centroid in the input frame |
| `ixx`, `iyy`, `ixy` | Centroidal second moments and product of inertia |
| `polar` | `ixx + iyy` |
| `i1`, `i2`, `theta` | Principal second moments, `i1 >= i2`, and angle of the `i1` axis |
| `rx`, `ry`, `r1`, `r2` | Radii of gyration about the coordinate and principal axes |
| `c_left`, `c_right`, `c_bottom`, `c_top` | Distances from centroid to bounding box edges |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | Elastic section moduli |
| `zpx`, `zpy` | Plastic section moduli, NaN when unavailable |

Test an unavailable plastic modulus with `POSIX::isnan($section->{zpx})`.
`polygon` does not supply plastic moduli; call `polygon_plastic` separately.
A **plastic** result has keys `zpx`, `zpy`, `x_pna`, `y_pna` (plastic neutral axes).
A **moments** result has `ixx`, `iyy`, `ixy`; a **principal** result has `i1`, `i2`,
`theta`. A **scalar** result is the torsion constant J, distinct from `polar`.

`vertices` is an array reference of `[x, y]` pairs. The closing edge is implied;
either boundary order is accepted. A polygon needs at least three vertices and
nonzero area; self-intersection is not checked. `segments` is an array reference
of `[length, thickness]` pairs. For closed thin walls, `enclosed_area` is the area
inside the wall's median line. `m` is a hash reference with `ixx`, `iyy`, `ixy`.
`shift` applies the parallel-axis rule. `rotate` turns the axes; use a negative
angle to turn the area in fixed axes. These transforms do not validate inputs.

`parts` is an array reference of hash references, each with `shape`, `params`,
`dx`, `dy`, `angle`, `weight`. `shape` is the numeric C shape identifier in the
[C shapes table](c-api.md#shapes-and-parts) (for example, 0 for rectangle).
`params` holds up to six arguments in that shape's table order; unused slots are
padded with zero. Every part needs the four transform and weight keys explicitly.
A part turns about its own origin, moves by `(dx, dy)`, then contributes with its
weight. A negative weight cuts a hole; a nonzero modular ratio weights a material.
The total weighted area must be positive.

Standard shapes use the lower-left corner of the bounding box as origin;
polygons and composites retain the caller's frame. Dimensions must be finite
and positive; inner dimensions must fit within the outer ones and walls must
leave a positive opening. Offsets and angles must be finite. `sides` is an
unsigned 32-bit integer of at least three; half angles lie in `(0, pi]`.

## Errors

Catch an object with `eval` and check its class with `->isa`, as in the example.
Every class below inherits from `Math::RiceMath::Sections::Error`:

| Class suffix | Meaning |
|---|---|
| `InvalidInput` | A dimension or other geometry input violates a constraint |
| `TooFewVertices` | Fewer than three polygon vertices |
| `ZeroArea` | Zero polygon area or nonpositive composite area |
| `OutOfRange` | A result is outside the floating point range |
| `NullPointer` | The C boundary received a null pointer |
| `Panic` | A panic was caught at the C boundary |
| `UnknownError` | An unrecognized C error kind |
| `LibraryNotFound` | No shared library file was found |

C errors expose `status` (the encoded C code), `kind`, `kind_name`, `position`
(zero-based C argument position or `undef`), `field` (the core field name), and
`reason`. `status` is `kind + 256 * (position + 1)` when a position is present.
The optional numeric accessors `expected`, `found`, `index`, `expected_value`,
`found_value` return `undef` unless the C detail marks them as valid. Thus a valid
zero count is distinguishable from an absent count. Empty text means no text.
Objects stringify through `message`; `new(%fields)` constructs an object and
`throw(%fields)` throws it. `LibraryNotFound` supplies `kind_name` and `reason`,
without C diagnostics. Perl argument count and marshalling failures can also
raise ordinary Perl exceptions.

Each call owns its output and diagnostic buffers. Saved exceptions retain their
own diagnostics; the C library has no global error state.

## Lint and tests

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

## Example

The script makes five typical calls from different core modules, including one
f32 call, and catches an invalid rectangle. Run the command in Setup. The output
uses 17 significant digits for f64 and nine for f32.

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
