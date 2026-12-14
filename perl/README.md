# Math::RiceMath::Sections

Calculate section areas, centroids, second moments and plastic moduli.
Calculate torsion constants for supported shapes.
Use one length unit for all inputs.
The module uses FFI::Platypus to call the RiceMath C library.
It needs Perl 5.20 or later.

Get a native C archive from [GitHub Releases](https://github.com/ricemath/ricemath-sections/releases).
Extract the archive for your platform.
Set `RICEMATH_SECTIONS_LIB` to the full path of its shared library.
Use `.so` on Linux, `.dylib` on macOS or `.dll` on Windows.

After the CPAN release is available, install the module with:

```sh
cpanm Math::RiceMath::Sections
```

```perl
use strict;
use warnings;
use Math::RiceMath::Sections qw(rectangle);
my $section = rectangle(4, 6);
printf "area=%g\n", $section->{area};
```

An explicit `RICEMATH_SECTIONS_LIB` takes priority.
A missing explicit path throws `LibraryNotFound`.
Without it, the loader checks optional Alien::RiceMath, installed share directories,
optional FFI::CheckLib, system library paths and the repository build directory.

See the [Perl guide](https://github.com/ricemath/ricemath-sections/blob/HEAD/docs/perl.md).
The license is MIT OR Apache-2.0.
