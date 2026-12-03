package Math::RiceMath::Sections::FFI;
use 5.020;
use strict;
use warnings;
use Carp           ();
use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use FFI::Platypus::Record           ();
use Math::RiceMath::Sections::Error ();
our $VERSION = '0.1.0';
my @SECTION = qw(area cx cy ixx iyy ixy polar i1 i2 theta rx ry r1 r2
    c_left c_right c_bottom c_top zx_bottom zx_top zy_left zy_right zpx zpy);
my %SHAPE = (
    section   => [ 'Section',   \@SECTION ],
    plastic   => [ 'Plastic',   [qw(zpx zpy x_pna y_pna)] ],
    moments   => [ 'Moments',   [qw(ixx iyy ixy)] ],
    principal => [ 'Principal', [qw(i1 i2 theta)] ],
);
my $PKG = 'Math::RiceMath::Sections::FFI::';

# One record class per C struct: the detail struct, and each result struct in two widths.
sub _record {
    my ( $name, @layout ) = @_;
    my $class = $PKG . $name;
    my $code  = "package $class; FFI::Platypus::Record::record_layout_1(\@layout); 1";
    ## no critic (ProhibitStringyEval) -- record_layout_1 acts on the calling package
    return eval($code) || Carp::croak($@);
}

my ( $FFI, %FUNCTION );

# FFI::Platypus loads on first use, so that the module compiles without it.
sub _records {
    require FFI::Platypus;
    FFI::Platypus->VERSION(2.00);
    require FFI::Platypus::Record;
    _record(
        'Detail',
        sint32 => 'code',
        uint32 => 'set',
        ( map { ( uint64 => $_ ) } qw(expected found index) ),
        ( map { ( double => $_ ) } qw(expected_value found_value) ),
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
    for my $shape ( values %SHAPE ) {
        my ( $name, $fields ) = @{$shape};
        _record( $name,         map { ( double => $_ ) } @{$fields} );
        _record( $name . 'F32', map { ( float  => $_ ) } @{$fields} );
    }
    return 1;
}

sub library_path {
    my $env  = $ENV{RICEMATH_SECTIONS_LIB};
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 5 );
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_sections_capi.$ext" );
    return $env  if defined $env && length $env && -f $env;
    return $file if -f $file;
    return Math::RiceMath::Sections::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => 'library not found; tried RICEMATH_SECTIONS_LIB='
            . ( $env // '(unset)' )
            . " and $file",
    );
}

sub ffi {
    return $FFI if $FFI;
    my $lib = library_path();
    _records();
    $FFI = FFI::Platypus->new( api => 2, lib => $lib );
    return $FFI;
}

sub function {
    my ( $cname, $types ) = @_;
    my $key = join q{ }, $cname, @{$types};
    $FUNCTION{$key} //= ffi()->function( $cname => $types => 'sint32' );
    return $FUNCTION{$key};
}

sub layout {
    my ( $shape, $f32 ) = @_;
    return () if $shape eq 'scalar';
    ffi();
    my ( $name, $fields ) = @{ $SHAPE{$shape} };
    return ( $PKG . $name . ( $f32 ? 'F32' : q{} ), $fields );
}

sub kind_name {
    my ($code) = @_;
    $FUNCTION{kind_name}
        //= ffi()->function( rm_sections_error_kind_name => ['sint32'] => 'string' );
    return $FUNCTION{kind_name}->call($code);
}

sub detail_class {
    ffi();
    return $PKG . 'Detail';
}
1;
__END__

=head1 NAME

Math::RiceMath::Sections::FFI - Internal FFI::Platypus plumbing for Math::RiceMath::Sections

=head1 DESCRIPTION

Internal library discovery, FFI function cache and C record layouts for
L<Math::RiceMath::Sections>. Uses C<RICEMATH_SECTIONS_LIB>, then the repository's
C<target/release/libricemath_sections_capi.so> (C<.dylib> on macOS).

=cut
