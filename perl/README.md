# Math::RiceMath::Sections

Calculate section areas, centroids, second moments, plastic moduli and torsion constants.
Perl 5.20 and FFI::Platypus are required.

Get the C library from [GitHub Releases](https://github.com/ricemath/ricemath-sections/releases).
Extract the archive for your platform.
Set `RICEMATH_SECTIONS_LIB` to its shared library path (`.so`, `.dylib` or `.dll`).
After the CPAN release, install with `cpanm Math::RiceMath::Sections`.

```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(rectangle);
my $section = rectangle(4, 6);
printf "area=%g\n", $section->{area};
```

See the [Perl guide](https://github.com/ricemath/ricemath-sections/blob/HEAD/docs/perl.md).

Finite-element functions (each also has an `_f32` twin):

- `torsion_constant_fem(nodes, triangles)`: Estimates how well a meshed section resists twisting.
- `warping_constant_fem(nodes, triangles)`: Estimates how much a meshed section warps when it twists.
- `shear_centre_trefftz(nodes, triangles)`: Finds the point where a sideways load causes no twist.
- `shear_areas_pilkey(nodes, triangles, poisson_ratio)`: Finds shear areas from strain energy using the Pilkey method.
- `shear_areas_cowper(nodes, triangles, poisson_ratio)`: Finds shear areas from the mean shear angle using the Cowper method.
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


