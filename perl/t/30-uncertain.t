package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Carp    ();
use FindBin ();
use File::Spec;
use Test2::V0;
use Math::RiceMath::Sections ();

BEGIN {
    my $have = eval { require FFI::Platypus; Math::RiceMath::Sections::library_path(); 1 };
    skip_all('the native library or FFI::Platypus is not available') if !$have;
}

my $S   = 'Math::RiceMath::Sections';
my $tsv = File::Spec->catfile(
    $FindBin::Bin,
    ( File::Spec->updir ) x 2,
    qw(tests data uncertain_reference.tsv)
);

skip_all('repository checkout required for tests/data/uncertain_reference.tsv') if !-e $tsv;

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * ( abs($want) > 1 ? abs($want) : 1 );
}

# Given tests/data/uncertain_reference.tsv, when each function runs with std_dev 0,
# then the value has the plain bits, std_dev is 0 and the gradient agrees.
sub read_lines {
    my ($path) = @_;
    open my $in, '<', $path;
    my @rows = <$in>;
    close $in;
    return @rows;
}
my @lines   = read_lines($tsv);
my $checked = 0;
for my $line (@lines) {
    chomp $line;
    next if $line eq q{} || $line =~ /\A \#/xms;
    my ( $fn, $output, $inputs, $gradient ) = split /\t/xms, $line;
    my @x = split /,/xms, $inputs;
    my @g = split /,/xms, $gradient;
    my $f = $S->can($fn) or Carp::croak("missing function $fn");
    my @plain_args
        = $fn eq 'shift'  ? ( { ixx => $x[0], iyy => $x[1], ixy => $x[2] }, @x[ 3 .. 5 ] )
        : $fn eq 'rotate' ? ( { ixx => $x[0], iyy => $x[1], ixy => $x[2] }, $x[3] )
        :                   @x;
    my $plain = $f->(@plain_args);
    my @exact = map { ref $_ || !defined $_ ? $_ : { value => $_, std_dev => 0 } } @plain_args;

    if ( $fn eq 'shift' || $fn eq 'rotate' ) {
        $exact[0]
            = { map { ( $_ => { value => $plain_args[0]{$_}, std_dev => 0 } ) } qw(ixx iyy ixy) };
    }
    my $got = $f->(@exact);
    my ( $rec, $want ) = ref $plain ? ( $got->{$output}, $plain->{$output} ) : ( $got, $plain );
    is( pack( 'd', $rec->{value} ), pack( 'd', $want ), "$fn $output value bits" );
    is( $rec->{std_dev},            0,                  "$fn $output exact" );
    ok( close_to( $rec->{gradient}[$_], $g[$_] ), "$fn $output gradient $_" ) for 0 .. $#g;
    $checked++;
}
ok( $checked > 20, 'reference rows checked' );

# Given one input with a standard deviation, then std_dev = |g| u and the plain call is unchanged.
my $r = $S->can('torsion_circle')->( { value => 10, std_dev => 0.1 } );
ok( close_to( $r->{std_dev}, 392.6990816987241548 * 0.1 ), 'std_dev = |g| u' );
ok( !ref $S->can('torsion_circle')->(10),                  'plain call returns a number' );

# Given a bad std_dev or an Uncertain object, then an error names the reason.
like( dies { $S->can('torsion_circle')->( { value => 10, std_dev => -1 } ) },
    qr/std_dev/xms, 'negative std_dev' );
my $object = bless {}, 'Math::RiceMath::Uncertain';
like( dies { $S->can('torsion_circle')->($object) }, qr/Uncertain/xms, 'Uncertain object' );

done_testing;

1;
