package Math::RiceMath::Sections;
use 5.020;
use strict;
use warnings;
use Carp ();
use Exporter 'import';
use Math::RiceMath::Sections::Error ();
use Math::RiceMath::Sections::FFI   ();
our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line per C function: Rust name, result shape, argument names. "vertices" is an array
# ref of [x, y] pairs, "segments" an array ref of [length, thickness] pairs and "m" a hash
# ref with ixx, iyy and ixy. Every other argument is a number.
my @TABLE = (
    [ 'rectangle', 'section', 'width', 'height' ],
    [ 'circle', 'section', 'diameter' ],
    [ 'hollow_circle', 'section', 'diameter', 'thickness' ],
    [ 'hollow_rectangle', 'section', 'width', 'height', 'thickness' ],
    [ 'ellipse', 'section', 'width', 'height' ],
    [ 'hollow_ellipse', 'section', 'width', 'height', 'inner_width', 'inner_height' ],
    [ 'triangle', 'section', 'base', 'height', 'apex_offset' ],
    [ 'trapezoid', 'section', 'bottom_width', 'top_width', 'height' ],
    [ 'regular_polygon', 'section', 'sides', 'circumradius' ],
    [ 'circular_sector', 'section', 'radius', 'half_angle' ],
    [ 'circular_segment', 'section', 'radius', 'half_angle' ],
    [ 'semicircle', 'section', 'diameter' ],
    [ 'i_shape', 'section', 'depth', 'top_width', 'top_thickness', 'bottom_width', 'bottom_thickness', 'web_thickness' ],
    [ 'i_shape_symmetric', 'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'channel', 'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'tee', 'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'angle', 'section', 'leg_x', 'leg_y', 'thickness' ],
    [ 'angle_equal', 'section', 'leg', 'thickness' ],
    [ 'z_shape', 'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'composite', 'section', 'parts' ],
    [ 'torsion_circle',                'scalar',    'diameter' ],
    [ 'torsion_hollow_circle',         'scalar',    'diameter', 'thickness' ],
    [ 'torsion_ellipse',               'scalar',    'width',    'height' ],
    [ 'torsion_equilateral_triangle',  'scalar',    'side' ],
    [ 'torsion_rectangle',             'scalar',    'width',         'height' ],
    [ 'torsion_thin_wall_closed',      'scalar',    'enclosed_area', 'segments' ],
    [ 'torsion_thin_wall_open_approx', 'scalar',    'segments' ],
    [ 'shift',                         'moments',   'm', 'area', 'dx', 'dy' ],
    [ 'rotate',                        'moments',   'm', 'angle' ],
    [ 'principal',                     'principal', 'm' ],
    [ 'polygon_plastic',               'plastic',   'vertices' ],
    [ 'polygon',                       'section',   'vertices' ],
);
my @KIND   = qw(InvalidInput TooFewVertices ZeroArea OutOfRange NullPointer Panic);
my @NUMBER = qw(expected found index expected_value found_value);                   # bit n of "set"
my $BYTE   = 255;
my $SHIFT  = 8;

sub _address {
    my ($buffer) = @_;
    require FFI::Platypus::Buffer;
    my ($address) = FFI::Platypus::Buffer::scalar_to_buffer( ${$buffer} );
    return $address;
}

sub _types {
    my ( $name, $num ) = @_;
    return ( 'opaque', 'size_t' ) if $name eq 'vertices' || $name eq 'segments' || $name eq 'parts';
    return ('uint32') if $name eq 'sides';
    return ($num) x 3             if $name eq 'm';
    return ($num);
}

sub _values {
    my ( $spec, $name, $value, $keep ) = @_;
    return map { $value->{$_} } qw(ixx iyy ixy) if $name eq 'm';
    if ( $name eq 'parts' ) {
        my $num = $spec->{f32} ? 'float' : 'double';
        my $align = Math::RiceMath::Sections::FFI::ffi()->alignof($num);
        my $format = 'L' . ( 'x' x ( ( $align - 4 % $align ) % $align ) )
            . ( $spec->{f32} ? 'f10' : 'd10' );
        my $buf = q{};
        for my $part ( @{$value} ) {
            my @params = @{ $part->{params} };
            Carp::croak('a composite part accepts at most six parameters') if @params > 6;
            push @params, 0 while @params < 6;
            $buf .= pack $format, $part->{shape}, @params, @{$part}{qw(dx dy angle weight)};
        }
        push @{$keep}, $buf . ( "\0" x 8 );
        return ( _address( \$keep->[-1] ), scalar @{$value} );
    }
    return $value if $name ne 'vertices' && $name ne 'segments';
    my $buf = pack( ( $spec->{f32} ? 'f*' : 'd*' ), map { @{$_} } @{$value} ) . ( "\0" x 8 );
    push @{$keep}, $buf;
    return ( _address( \$keep->[-1] ), scalar @{$value} );
}

sub _throw {
    my ( $code, $detail ) = @_;
    my $kind = $code & $BYTE;
    my $pos  = $code >> $SHIFT;
    my %field;
    for my $i ( 0 .. $#NUMBER ) {
        my $key = $NUMBER[$i];
        $field{$key} = $detail->$key if $detail->set & ( 1 << $i );
    }
    my ( $text, $reason ) = ( $detail->field, $detail->reason );
    s/ \0 .* //xms for $text, $reason;
    my $class = 'Math::RiceMath::Sections::Error::' . ( $KIND[ $kind - 1 ] // 'UnknownError' );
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
    Carp::croak( "$spec->{name} needs " . @{ $spec->{args} } . ' arguments' )
        if @in != @{ $spec->{args} };
    my ( @flat, @keep );
    push @flat, _values( $spec, $spec->{args}[$_], $in[$_], \@keep ) for 0 .. $#in;
    my $num   = $spec->{f32} ? 'float' : 'double';
    my @types = map { _types( $_, $num ) } @{ $spec->{args} };
    my ( $class, $fields ) = Math::RiceMath::Sections::FFI::layout( $spec->{shape}, $spec->{f32} );
    my $scalar = $spec->{shape} eq 'scalar';
    my $out    = $scalar ? "\0" x 8 : $class->new;
    my $detail = Math::RiceMath::Sections::FFI::detail_class()->new;
    my $fn     = Math::RiceMath::Sections::FFI::function( $spec->{cname},
        [ @types, ( $scalar ? 'opaque' : "record($class)*" ), 'record(' . ref($detail) . ')*' ] );
    my $code = $fn->call( @flat, $scalar ? _address( \$out ) : $out, $detail );
    _throw( $code, $detail )                        if $code != 0;
    return unpack( $spec->{f32} ? 'f' : 'd', $out ) if $scalar;
    return { map { ( $_ => $out->$_ ) } @{$fields} };
}

for my $row (@TABLE) {
    my ( $name, $shape, @args ) = @{$row};
    for my $f32 ( 0, 1 ) {
        my $pub = $name . ( $f32 ? '_f32' : q{} );
        my %spec;
        @spec{qw(name cname shape args f32)} = ( $pub, "rm_sections_$pub", $shape, \@args, $f32 );
        no strict 'refs';    ## no critic (ProhibitNoStrict) -- subs are made from one table
        *{$pub} = sub { return _call( \%spec, @_ ) };
        push @EXPORT_OK, $pub;
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Sections - Geometric properties of plane cross sections

=head1 DESCRIPTION

FFI::Platypus binding to the RiceMath Sections C library. Each function has an
C<_f32> twin using C<float>. Results are numbers or hash refs. C<vertices> and
C<segments> are array refs of C<[x, y]> and C<[length, thickness]> pairs respectively;
C<m> is a hash ref with C<ixx>, C<iyy>, C<ixy>. Computes geometry only.

=head1 FUNCTIONS

=head2 torsion_circle, torsion_hollow_circle, torsion_ellipse, torsion_equilateral_triangle, torsion_rectangle, torsion_thin_wall_closed, torsion_thin_wall_open_approx and their _f32 twins

Each returns a torsion constant (a number): C<torsion_circle(diameter)>,
C<torsion_hollow_circle(diameter, thickness)>, C<torsion_ellipse(width, height)>,
C<torsion_equilateral_triangle(side)>, C<torsion_rectangle(width, height)>,
C<torsion_thin_wall_closed(enclosed_area, segments)> and
C<torsion_thin_wall_open_approx(segments)>.

=head2 shift, rotate, principal and their _f32 twins

C<shift(m, area, dx, dy)> applies the parallel-axis rule; C<rotate(m, angle)> turns axes
by radians. Both return C<ixx>, C<iyy>, C<ixy>. C<principal(m)> returns C<i1>, C<i2>, C<theta>.

=head2 polygon_plastic, polygon and their _f32 twins

C<polygon_plastic(vertices)> returns a hash ref with C<zpx>, C<zpy>, C<x_pna> and
C<y_pna>. C<polygon(vertices)> returns a hash ref with the 24 fields of the section struct.

=head2 rectangle and its _f32 twin

C<rectangle(width, height)> returns a section hash ref.

=head2 circle and its _f32 twin

C<circle(diameter)> returns a section hash ref.

=head2 hollow_circle and its _f32 twin

C<hollow_circle(diameter, thickness)> returns a section hash ref.

=head2 hollow_rectangle and its _f32 twin

C<hollow_rectangle(width, height, thickness)> returns a section hash ref.

=head2 ellipse and its _f32 twin

C<ellipse(width, height)> returns a section hash ref.

=head2 hollow_ellipse and its _f32 twin

C<hollow_ellipse(width, height, inner_width, inner_height)> returns a section hash ref.

=head2 triangle and its _f32 twin

C<triangle(base, height, apex_offset)> returns a section hash ref.

=head2 trapezoid and its _f32 twin

C<trapezoid(bottom_width, top_width, height)> returns a section hash ref.

=head2 regular_polygon and its _f32 twin

C<regular_polygon(sides, circumradius)> returns a section hash ref.

=head2 circular_sector and its _f32 twin

C<circular_sector(radius, half_angle)> returns a section hash ref.

=head2 circular_segment and its _f32 twin

C<circular_segment(radius, half_angle)> returns a section hash ref.

=head2 semicircle and its _f32 twin

C<semicircle(diameter)> returns a section hash ref.

=head2 i_shape and its _f32 twin

C<i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)> returns a section hash ref.

=head2 i_shape_symmetric and its _f32 twin

C<i_shape_symmetric(depth, flange_width, flange_thickness, web_thickness)> returns a section hash ref.

=head2 channel and its _f32 twin

C<channel(depth, flange_width, flange_thickness, web_thickness)> returns a section hash ref.

=head2 tee and its _f32 twin

C<tee(depth, flange_width, flange_thickness, web_thickness)> returns a section hash ref.

=head2 angle and its _f32 twin

C<angle(leg_x, leg_y, thickness)> returns a section hash ref.

=head2 angle_equal and its _f32 twin

C<angle_equal(leg, thickness)> returns a section hash ref.

=head2 z_shape and its _f32 twin

C<z_shape(depth, flange_width, flange_thickness, web_thickness)> returns a section hash ref.

=head2 composite and its _f32 twin

C<composite(parts)> returns a section hash ref.

For C<regular_polygon>, C<sides> is an unsigned 32-bit integer. For C<composite>,
C<parts> is an array ref of hash refs with C<shape> (the C header's shape number),
C<params> (up to six dimensions in the shape function's argument order), C<dx>,
C<dy>, C<angle> and C<weight>. Unused parameters are padded with zero.
The part's shape is turned about its origin, moved, then weighted (negative for a hole).

=head1 ERRORS

A non-zero C status throws L<Math::RiceMath::Sections::Error> with the C detail fields.
Missing libraries throw C<Math::RiceMath::Sections::Error::LibraryNotFound>.

=cut
