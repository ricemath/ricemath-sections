package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Cwd     qw(abs_path);
use FindBin qw($Bin);
use Test2::V0;

use Math::RiceMath::Sections ();

my @EXPORT_OK = @Math::RiceMath::Sections::EXPORT_OK;

# The expected bits are not typed here. The gate runs the Rust core over the generated
# fixtures (the fixture_results example) and writes one line per case with the input and the
# output bits; this test replays the first two successful cases of each function.
# The transform functions are not in the fixtures: their inputs are small whole numbers,
# so every result is exact and is the same as the Rust result.
my $results = $ENV{RICEMATH_SECTIONS_RESULTS};
skip_all('RICEMATH_SECTIONS_RESULTS is not set') if !$results || !-f $results;

sub bits_to_num { return unpack 'd>', pack 'H16', $_[0] }
sub num_to_bits { return unpack 'H16', pack 'd>', $_[0] }

sub pairs {
    my @flat = @_;
    my @out;
    push @out, [ splice @flat, 0, 2 ] while @flat;
    return \@out;
}

my %ARGS = (
    torsion_thin_wall_closed      => sub { return ( $_[0], pairs( @_[ 1 .. $#_ ] ) ) },
    torsion_thin_wall_open_approx => sub { return pairs(@_) },
    polygon_plastic               => sub { return pairs(@_) },
    polygon                       => sub { return pairs(@_) },
);
my %FIELDS = (
    polygon_plastic => [qw(zpx zpy x_pna y_pna)],
    polygon         => [
        qw(area cx cy ixx iyy ixy polar i1 i2 theta rx ry r1 r2
            c_left c_right c_bottom c_top zx_bottom zx_top zy_left zy_right zpx zpy)
    ],
);

open my $in, '<', $results;
my ( %seen, @case );
while ( my $line = <$in> ) {
    chomp $line;
    my ( $tag, $kind, $item, $name, $args, $status, $out ) = split /\t/xms, $line;
    next if ( $tag // q{} ) ne 'R' || $status != 0;
    next if $item !~ / \A (?: torsion_ | polygon ) /xms;
    next if ( $seen{"$kind $item"}++ ) >= 2;
    push @case, [ $kind, $item, $name, $args, $out ];
}
close $in;

for my $case (@case) {
    my ( $kind, $item, $name, $args, $out ) = @{$case};
    my $sub  = Math::RiceMath::Sections->can( $item . ( $kind eq 'f32' ? '_f32' : q{} ) );
    my @in   = map { bits_to_num($_) } split /,/xms, $args;
    my @call = $ARGS{$item} ? $ARGS{$item}->(@in) : @in;
    my $got  = $sub->(@call);
    my @want = split /,/xms, $out;
    my @have = ref $got ? map { num_to_bits( $got->{$_} ) } @{ $FIELDS{$item} } : num_to_bits($got);
    is( \@have, \@want, "$kind $item $name gives the bits of the Rust core" );
}
ok( @case >= 2, 'the results file holds cases' );

# transform: exact values.
my $moments = { ixx => 1, iyy => 2, ixy => 0 };
is( Math::RiceMath::Sections::shift( $moments, 3, 1, 2 ), { ixx => 13, iyy => 5, ixy => 6 }, 'shift' );
is( Math::RiceMath::Sections::shift( { ixx => 2, iyy => 2, ixy => 1 }, 2, 0, 1 ),
    { ixx => 4, iyy => 2, ixy => 1 }, 'shift, second input' );
is( Math::RiceMath::Sections::rotate( { ixx => 3, iyy => 1, ixy => 0 }, 0 ),
    { ixx => 3, iyy => 1, ixy => 0 }, 'rotate by zero' );
is( Math::RiceMath::Sections::rotate( { ixx => 5, iyy => 3, ixy => 1 }, 0 ),
    { ixx => 5, iyy => 3, ixy => 1 }, 'rotate by zero, second input' );
is( Math::RiceMath::Sections::principal( { ixx => 3, iyy => 1, ixy => 0 } ),
    { i1 => 3, i2 => 1, theta => 0 }, 'principal' );
is( Math::RiceMath::Sections::principal( { ixx => 7, iyy => 5, ixy => 0 } ),
    { i1 => 7, i2 => 5, theta => 0 }, 'principal, second input' );
is( Math::RiceMath::Sections::shift_f32( $moments, 3, 1, 2 ), { ixx => 13, iyy => 5, ixy => 6 }, 'shift_f32' );

# Errors: the transform functions check no input, so they have no error case.
my $err = dies { Math::RiceMath::Sections::torsion_circle(0) };
isa_ok( $err, 'Math::RiceMath::Sections::Error::InvalidInput' );
is( $err->kind,     1,          'kind of the C detail' );
is( $err->field,    'diameter', 'field of the C detail' );
is( $err->position, 0,          'position of the C argument' );
is( $err->status,   1 + 256,    'status is kind + 256 * (position + 1)' );
like( $err->kind_name, qr/invalid/xms, 'kind name from the C library' );
like( "$err",          qr/diameter/xms, 'stringifies to the message' );
isa_ok( dies { Math::RiceMath::Sections::polygon( [ [ 0, 0 ], [ 1, 0 ] ] ) },
    'Math::RiceMath::Sections::Error::TooFewVertices' );
isa_ok( dies { Math::RiceMath::Sections::polygon_plastic( [ [ 0, 0 ], [ 1, 0 ], [ 2, 0 ] ] ) },
    'Math::RiceMath::Sections::Error::ZeroArea' );

# POD for every exported name.
open my $pod, '<', abs_path("$Bin/../lib/Math/RiceMath/Sections.pm");
my $text = do { local $/ = undef; <$pod> };
close $pod;
is( scalar @EXPORT_OK, 24, 'twelve functions and their f32 twins are exported' );
for my $name (@EXPORT_OK) {
    like( $text, qr/^=head2 [^\n]*\b\Q$name\E\b/xms, "POD for $name" );
}

done_testing;

1;
