package main;
use 5.020;
use strict;
use warnings;
use autodie    qw(open close);
use File::Path qw(make_path);
use File::Spec ();
use File::Temp qw(tempdir);
use Test2::V0;
use version                  ();
use Math::RiceMath::Sections ();

my $S = 'Math::RiceMath::Sections';

# Given the release modules, when parsed, then each version is strict and equal.
for my $module ( $S, "${S}::FFI", "${S}::Error" ) {
    is( $module->VERSION, 'v0.1.1', "$module release version" );
    ok( version::is_strict( $module->VERSION ), "$module strict version" );
}

# Given each platform, when names are selected, then its native suffix is used.
is( [ Math::RiceMath::Sections::library_names('MSWin32') ],
    [qw(ricemath_sections_capi.dll libricemath_sections_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Sections::library_names('darwin') ],
    ['libricemath_sections_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Sections::library_names('linux') ],
    ['libricemath_sections_capi.so'],
    'Linux name'
);

my $temp = tempdir( TMPDIR => 1, CLEANUP => 1 );
{
    local $ENV{RICEMATH_SECTIONS_LIB} = "$temp/missing";
    my $error = dies { Math::RiceMath::Sections::FFI::library_path() };
    isa_ok( $error, "${S}::Error::LibraryNotFound" );
    like( "$error", qr/RICEMATH_SECTIONS_LIB/xms, 'missing override is fatal' );
    my ($filename) = Math::RiceMath::Sections::library_names($^O);
    like( "$error", qr/\Q$filename\E/xms, 'error names the platform library' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-sections/releases}xms,
        'error gives the archive URL'
    );
}

sub touch_file {
    my ($path) = @_;
    open my $out, '>', $path;
    close $out;
    return $path;
}

# Given competing existing files, when discovered, then override and share order hold.
my ($name) = Math::RiceMath::Sections::library_names($^O);
my $share = "$temp/auto/share/dist/Math-RiceMath-Sections";
make_path($share);
my $shared   = touch_file("$share/$name");
my $override = touch_file("$temp/override");
{
    local $ENV{RICEMATH_SECTIONS_LIB} = $override;
    is( Math::RiceMath::Sections::FFI::library_path(), $override, 'override wins' );
}
{
    local $ENV{RICEMATH_SECTIONS_LIB}    = q{};
    local @INC                           = ( $temp, @INC );
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return () };
    is( Math::RiceMath::Sections::FFI::library_path(), $shared, 'installed share directory' );
    local *Alien::RiceMath::dynamic_libs = sub { return $override };
    is( Math::RiceMath::Sections::FFI::library_path(), $override, 'Alien precedes share' );
}

# Given optional providers, when a file is absent, then discovery continues.
{
    local $ENV{RICEMATH_SECTIONS_LIB}    = q{};
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local $INC{'FFI/CheckLib.pm'}        = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return "$temp/missing" };
    local *FFI::CheckLib::find_lib       = sub { return $override };
    is( Math::RiceMath::Sections::FFI::library_path(), $override, 'CheckLib existing file' );
    local *FFI::CheckLib::find_lib = sub { return "$temp/missing" };
    my $system = touch_file("$temp/$name");
    local $ENV{LD_LIBRARY_PATH}   = $temp;
    local $ENV{DYLD_LIBRARY_PATH} = $temp;
    local $ENV{PATH}              = $temp;
    is( Math::RiceMath::Sections::FFI::library_path(), $system, 'core system path scan' );
}

# Given a native library, when core calls run, then exact elementary results agree.
my $library = eval { Math::RiceMath::Sections::FFI::library_path() };
SKIP: {
    if ( !$library ) {
        diag("No native library installed: $@");
        skip 'native library is not installed', 3;
    }
    is( Math::RiceMath::Sections::rectangle( 4, 6 )->{area}, 24, 'rectangle area' );
    is( Math::RiceMath::Sections::shift( { ixx => 1, iyy => 2, ixy => 0 }, 3, 1, 2 ),
        { ixx => 13, iyy => 5, ixy => 6 },
        'parallel axes'
    );
    is( Math::RiceMath::Sections::principal( { ixx => 3, iyy => 1, ixy => 0 } ),
        { i1 => 3, i2 => 1, theta => 0 },
        'principal axes'
    );
}
done_testing;
1;
