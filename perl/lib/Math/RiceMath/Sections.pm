package Math::RiceMath::Sections;

use 5.020;
use strict;
use warnings;
use Carp ();
use Exporter 'import';
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Sections::Error ();
use Math::RiceMath::Sections::FFI ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line per C function: Rust name, result shape, argument names. "vertices" is an array
# ref of [x, y] pairs, "segments" an array ref of [length, thickness] pairs and "m" a hash
# ref with ixx, iyy and ixy. Every other argument is a number.
my @TABLE = (
    [ 'torsion_circle',                'scalar',    'diameter' ],
    [ 'torsion_hollow_circle',         'scalar',    'diameter', 'thickness' ],
    [ 'torsion_ellipse',               'scalar',    'width',    'height' ],
    [ 'torsion_equilateral_triangle',  'scalar',    'side' ],
    [ 'torsion_rectangle',             'scalar',    'width',    'height' ],
    [ 'torsion_thin_wall_closed',      'scalar',    'enclosed_area', 'segments' ],
    [ 'torsion_thin_wall_open_approx', 'scalar',    'segments' ],
    [ 'shift',                         'moments',   'm', 'area', 'dx', 'dy' ],
    [ 'rotate',                        'moments',   'm', 'angle' ],
    [ 'principal',                     'principal', 'm' ],
    [ 'polygon_plastic',               'plastic',   'vertices' ],
    [ 'polygon',                       'section',   'vertices' ],
);

my %KIND_CLASS = map { ( $_->[0] => 'Math::RiceMath::Sections::Error::' . $_->[1] ) } (
    [ 1, 'InvalidInput' ],
    [ 2, 'TooFewVertices' ],
    [ 3, 'ZeroArea' ],
    [ 4, 'OutOfRange' ],
    [ 5, 'NullPointer' ],
    [ 6, 'Panic' ],
);
my @NUMBER_BIT = (
    [ expected       => 1 ],
    [ found          => 2 ],
    [ index          => 4 ],
    [ expected_value => 8 ],
    [ found_value    => 16 ],
);
my $BYTE = 255;
my $SHIFT = 8;

sub _types {
    my ( $name, $num ) = @_;
    return ( 'opaque', 'size_t' ) if $name eq 'vertices' || $name eq 'segments';
    return ( $num ) x 3 if $name eq 'm';
    return ($num);
}

sub _values {
    my ( $spec, $name, $value, $keep ) = @_;
    if ( $name eq 'm' ) {
        return map { $value->{$_} } qw(ixx iyy ixy);
    }
    if ( $name eq 'vertices' || $name eq 'segments' ) {
        my @flat = map { @{$_} } @{$value};
        my $buf = pack( ( $spec->{f32} ? 'f*' : 'd*' ), @flat ) . ( "\0" x 8 );
        push @{$keep}, $buf;
        my ($ptr) = scalar_to_buffer($buf);
        return ( $ptr, scalar @{$value} );
    }
    return $value;
}

sub _throw {
    my ( $code, $detail ) = @_;
    my $kind = $code & $BYTE;
    my $pos  = $code >> $SHIFT;
    my %field;
    for my $bit (@NUMBER_BIT) {
        my ( $key, $mask ) = @{$bit};
        $field{$key} = $detail->$key if $detail->set & $mask;
    }
    my ( $text, $reason ) = ( $detail->field, $detail->reason );
    s/ \0 .* //xms for $text, $reason;
    my $class = $KIND_CLASS{$kind} // 'Math::RiceMath::Sections::Error::UnknownError';
    return $class->throw(
        %field,
        status    => $code,
        kind      => $kind,
        kind_name => Math::RiceMath::Sections::FFI::kind_name($code),
        field     => $text,
        reason    => $reason,
        position  => $pos ? $pos - 1 : undef,
    );
}

sub _call {
    my ( $spec, @in ) = @_;
    my $name = $spec->{name};
    Carp::croak("$name needs " . @{ $spec->{args} } . ' arguments') if @in != @{ $spec->{args} };
    my ( @flat, @keep, @types );
    for my $i ( 0 .. $#in ) {
        push @flat, _values( $spec, $spec->{args}[$i], $in[$i], \@keep );
    }
    my $num = $spec->{f32} ? 'float' : 'double';
    @types = map { _types( $_, $num ) } @{ $spec->{args} };
    my ( $class, $fields ) = Math::RiceMath::Sections::FFI::layout( $spec->{shape}, $spec->{f32} );
    my $scalar = $spec->{shape} eq 'scalar';
    my $out    = $scalar ? "\0" x 8 : $class->new;
    my $detail = Math::RiceMath::Sections::FFI::detail_class()->new;
    my $fn = Math::RiceMath::Sections::FFI::function(
        $spec->{cname},
        [ @types, ( $scalar ? 'opaque' : "record($class)*" ), 'record(' . ref($detail) . ')*' ]
    );
    my $code = $fn->call( @flat, $scalar ? ( scalar_to_buffer($out) )[0] : $out, $detail );
    _throw( $code, $detail ) if $code != 0;
    return unpack( $spec->{f32} ? 'f' : 'd', $out ) if $scalar;
    return { map { ( $_ => $out->$_ ) } @{$fields} };
}

for my $row (@TABLE) {
    my ( $name, $shape, @args ) = @{$row};
    for my $f32 ( 0, 1 ) {
        my $pub  = $name . ( $f32 ? '_f32' : q{} );
        my $spec = {
            name  => $pub,
            cname => "rm_sections_$pub",
            shape => $shape,
            args  => \@args,
            f32   => $f32,
        };
        {
            no strict 'refs';    ## no critic (ProhibitNoStrict) -- subs are made from one table
            *{$pub} = sub { return _call( $spec, @_ ) };
        }
        push @EXPORT_OK, $pub;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Sections - Geometric properties of plane cross sections

=head1 SYNOPSIS

    use Math::RiceMath::Sections qw(torsion_circle polygon);
    my $j       = torsion_circle(2.0);
    my $section = polygon( [ [ 0, 0 ], [ 1, 0 ], [ 1, 1 ], [ 0, 1 ] ] );

=head1 DESCRIPTION

This distribution provides a Perl binding to the RiceMath Sections C library
using FFI::Platypus. Each function has an C<_f32> twin that uses the C<float> form of
the C function. A result struct is a hash ref. The library computes geometry only. It
provides no units, material data, shape database, or design code checks.

A C<vertices> argument is an array ref of C<[x, y]> pairs. A C<segments> argument is an
array ref of C<[length, thickness]> pairs. An C<m> argument is a hash ref with the keys
C<ixx>, C<iyy> and C<ixy>.

=head1 FUNCTIONS

=head2 torsion_circle, torsion_circle_f32

C<torsion_circle(diameter)> returns the torsion constant of a solid circle.

=head2 torsion_hollow_circle, torsion_hollow_circle_f32

C<torsion_hollow_circle(diameter, thickness)> returns the torsion constant of a tube.

=head2 torsion_ellipse, torsion_ellipse_f32

C<torsion_ellipse(width, height)> returns the torsion constant of a solid ellipse.

=head2 torsion_equilateral_triangle, torsion_equilateral_triangle_f32

C<torsion_equilateral_triangle(side)> returns the torsion constant of the triangle.

=head2 torsion_rectangle, torsion_rectangle_f32

C<torsion_rectangle(width, height)> returns the torsion constant of a rectangle.

=head2 torsion_thin_wall_closed, torsion_thin_wall_closed_f32

C<torsion_thin_wall_closed(enclosed_area, segments)> returns the torsion constant of a
closed thin wall.

=head2 torsion_thin_wall_open_approx, torsion_thin_wall_open_approx_f32

C<torsion_thin_wall_open_approx(segments)> returns the approximate torsion constant of
an open thin wall.

=head2 shift, shift_f32

C<shift(m, area, dx, dy)> returns the moments moved by the parallel-axis rule.

=head2 rotate, rotate_f32

C<rotate(m, angle)> returns the moments about axes turned by the angle in radians.

=head2 principal, principal_f32

C<principal(m)> returns a hash ref with C<i1>, C<i2> and C<theta>.

=head2 polygon_plastic, polygon_plastic_f32

C<polygon_plastic(vertices)> returns a hash ref with C<zpx>, C<zpy>, C<x_pna>, C<y_pna>.

=head2 polygon, polygon_f32

C<polygon(vertices)> returns a hash ref with the 24 fields of the section struct.

=head1 ERRORS

A non-zero code of the C library makes a function throw an object of a subclass of
L<Math::RiceMath::Sections::Error>: C<InvalidInput>, C<TooFewVertices>, C<ZeroArea>,
C<OutOfRange>, C<NullPointer>, C<Panic> or C<UnknownError>. The object holds C<status>,
C<kind>, C<kind_name>, C<field>, C<reason>, C<position> and the number fields that the C
detail marks. When the library is missing, the first call throws
C<Math::RiceMath::Sections::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
