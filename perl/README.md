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
