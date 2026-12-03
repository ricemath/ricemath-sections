package Math::RiceMath::Sections::FFI;

use 5.020;
use strict;
use warnings;
use File::Basename ();
use File::Spec ();
use FFI::Platypus 2.00;
use Math::RiceMath::Sections::Error ();

our $VERSION = '0.1.0';

my $SECTION_FIELDS = [
    qw(area cx cy ixx iyy ixy polar i1 i2 theta rx ry r1 r2
        c_left c_right c_bottom c_top zx_bottom zx_top zy_left zy_right zpx zpy)
];
my %SHAPE = (
    section   => [ 'Section',   $SECTION_FIELDS ],
    plastic   => [ 'Plastic',   [qw(zpx zpy x_pna y_pna)] ],
    moments   => [ 'Moments',   [qw(ixx iyy ixy)] ],
    principal => [ 'Principal', [qw(i1 i2 theta)] ],
);
my $PKG = 'Math::RiceMath::Sections::FFI::';

## no critic (ProhibitMultiplePackages) -- one record package per C struct
{
    package Math::RiceMath::Sections::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        int32      => 'code',
        uint32     => 'set',
        uint64     => 'expected',
        uint64     => 'found',
        uint64     => 'index',
        double     => 'expected_value',
        double     => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}
{
    package Math::RiceMath::Sections::FFI::Section;
    use FFI::Platypus::Record;
    record_layout_1( map { ( double => $_ ) } @{ $SHAPE{section}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::SectionF32;
    use FFI::Platypus::Record;
    record_layout_1( map { ( float => $_ ) } @{ $SHAPE{section}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::Plastic;
    use FFI::Platypus::Record;
    record_layout_1( map { ( double => $_ ) } @{ $SHAPE{plastic}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::PlasticF32;
    use FFI::Platypus::Record;
    record_layout_1( map { ( float => $_ ) } @{ $SHAPE{plastic}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::Moments;
    use FFI::Platypus::Record;
    record_layout_1( map { ( double => $_ ) } @{ $SHAPE{moments}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::MomentsF32;
    use FFI::Platypus::Record;
    record_layout_1( map { ( float => $_ ) } @{ $SHAPE{moments}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::Principal;
    use FFI::Platypus::Record;
    record_layout_1( map { ( double => $_ ) } @{ $SHAPE{principal}[1] } );
}
{
    package Math::RiceMath::Sections::FFI::PrincipalF32;
    use FFI::Platypus::Record;
    record_layout_1( map { ( float => $_ ) } @{ $SHAPE{principal}[1] } );
}

my $FFI;
my %FUNCTION;

sub library_path {
    my $env  = $ENV{RICEMATH_SECTIONS_LIB};
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 5 );
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_sections_capi.$ext" );
    return $env if defined $env && length $env && -f $env;
    return $file if -f $file;
    Math::RiceMath::Sections::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => 'library not found; tried RICEMATH_SECTIONS_LIB='
            . ( $env // '(unset)' )
            . " and $file",
    );
}

sub ffi {
    return $FFI if $FFI;
    $FFI = FFI::Platypus->new( api => 2, lib => library_path() );
    return $FFI;
}

sub function {
    my ( $cname, $types ) = @_;
    my $key = join q{ }, $cname, @{$types};
    $FUNCTION{$key} //= ffi()->function( $cname => $types => 'int32' );
    return $FUNCTION{$key};
}

sub layout {
    my ( $shape, $f32 ) = @_;
    my ( $name, $fields ) = @{ $SHAPE{$shape} };
    return ( $PKG . $name . ( $f32 ? 'F32' : q{} ), $fields );
}

sub kind_name {
    my ($code) = @_;
    $FUNCTION{kind_name} //= ffi()->function( rm_sections_error_kind_name => ['int32'] => 'string' );
    return $FUNCTION{kind_name}->call($code);
}

sub detail_class { return $PKG . 'Detail' }

1;

__END__

=head1 NAME

Math::RiceMath::Sections::FFI - Internal FFI::Platypus plumbing for Math::RiceMath::Sections

=head1 DESCRIPTION

Internal. Finds the C library, makes the FFI::Platypus object and defines the record
classes of the result structs and of the error detail struct. The library is the file
in C<RICEMATH_SECTIONS_LIB>, else C<target/release/libricemath_sections_capi.so>
(C<.dylib> on macOS) under the repository root. When neither exists, it throws
C<Math::RiceMath::Sections::Error::LibraryNotFound> that names both places.

=head1 FUNCTIONS

=over 4

=item library_path, ffi, function, layout, kind_name, detail_class

Helpers for L<Math::RiceMath::Sections>. Do not call them from other code.

=back

=cut
