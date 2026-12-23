package Math::RiceMath::Sections;
use 5.020;
use strict;
use warnings;
use Carp           ();
use File::Basename ();
use File::Spec     ();
use Config         qw(%Config);
use Scalar::Util   qw(looks_like_number blessed);
use Exporter 'import';
use Math::RiceMath::Sections::Error ();
use Math::RiceMath::Sections::FFI   ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = ();

my $LIBRARY_HERE = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );

# Discovery is lazy: loading the Perl API does not need an installed C library.
sub library_names {
    my ($os) = @_;
    return qw(ricemath_sections_capi.dll libricemath_sections_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_sections_capi.dylib'                            if $os eq 'darwin';
    return 'libricemath_sections_capi.so';
}

sub _find_library {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || !length $dir;
        for my $name ( @{$names} ) {
            my $file = File::Spec->catfile( $dir, $name );
            return $file if -f $file;
        }
    }
    return;
}

sub _library_missing {
    my ($reason) = @_;
    return Math::RiceMath::Sections::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => $reason
            . '; set RICEMATH_SECTIONS_LIB to '
            . join( ' or ', library_names($^O) )
            . '; get native archives at https://github.com/ricemath/ricemath-sections/releases',
    );
}

sub library_path {
    my $env = $ENV{RICEMATH_SECTIONS_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        return _library_missing("RICEMATH_SECTIONS_LIB=$env does not name a file");
    }
    my @names = library_names($^O);
    my @alien = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs };
    for my $file (@alien) {
        return $file if defined $file && -f $file;
    }
    my @share = map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Sections) ) }
        grep { !ref } @INC;
    my $file = _find_library( \@names, @share );
    return $file if defined $file;
    my $checked = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_sections_capi' );
    };
    return $checked if defined $checked && -f $checked;
    my @variables = $^O eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator = $Config{path_sep};
    my @dirs      = map { split /\Q$separator\E/xms, $ENV{$_} // q{} } @variables;
    $file = _find_library( \@names, @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
    return $file if defined $file;
    my $root = File::Spec->catdir( $LIBRARY_HERE, ( File::Spec->updir ) x 4 );
    $file = _find_library( \@names, File::Spec->catdir( $root, qw(target release) ) );
    return $file if defined $file;
    return _library_missing('native library not found');
}

# One line per C function: Rust name, result shape, argument names. "vertices" is an array
# ref of [x, y] pairs, "segments" an array ref of [length, thickness] pairs and "m" a hash
# ref with ixx, iyy and ixy. Every other argument is a number.
my @TABLE = (
    [ 'rectangle',        'section', 'width', 'height' ],
    [ 'circle',           'section', 'diameter' ],
    [ 'hollow_circle',    'section', 'diameter',     'thickness' ],
    [ 'hollow_rectangle', 'section', 'width',        'height', 'thickness' ],
    [ 'ellipse',          'section', 'width',        'height' ],
    [ 'hollow_ellipse',   'section', 'width',        'height',    'inner_width', 'inner_height' ],
    [ 'triangle',         'section', 'base',         'height',    'apex_offset' ],
    [ 'trapezoid',        'section', 'bottom_width', 'top_width', 'height' ],
    [ 'regular_polygon',  'section', 'sides',        'circumradius' ],
    [ 'circular_sector',  'section', 'radius',       'half_angle' ],
    [ 'circular_segment', 'section', 'radius',       'half_angle' ],
    [ 'semicircle',       'section', 'diameter' ],
    [   'i_shape',       'section',      'depth',            'top_width',
        'top_thickness', 'bottom_width', 'bottom_thickness', 'web_thickness'
    ],
    [   'i_shape_symmetric', 'section', 'depth', 'flange_width', 'flange_thickness',
        'web_thickness'
    ],
    [   'i_shape_symmetric_filleted', 'section',
        'depth',                      'flange_width',
        'flange_thickness',           'web_thickness',
        'root_radius'
    ],
    [ 'hollow_rectangle_rounded', 'section', 'width', 'height', 'thickness', 'outer_radius' ],
    [   'channel_filleted', 'section',       'depth', 'flange_width',
        'flange_thickness', 'web_thickness', 'root_radius'
    ],
    [   'tee_filleted',     'section',       'depth', 'flange_width',
        'flange_thickness', 'web_thickness', 'root_radius'
    ],
    [ 'angle_filleted', 'section', 'leg_x', 'leg_y', 'thickness', 'root_radius' ],
    [   'i_shape_symmetric_tapered', 'section',
        'depth',                     'flange_width',
        'flange_thickness',          'web_thickness',
        'slope'
    ],
    [   'channel_tapered',  'section',       'depth', 'flange_width',
        'flange_thickness', 'web_thickness', 'slope'
    ],
    [ 'channel',        'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'tee',            'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'angle',          'section', 'leg_x', 'leg_y',        'thickness' ],
    [ 'angle_equal',    'section', 'leg',   'thickness' ],
    [ 'z_shape',        'section', 'depth', 'flange_width', 'flange_thickness', 'web_thickness' ],
    [ 'composite',      'section', 'parts' ],
    [ 'torsion_circle', 'scalar',  'diameter' ],
    [ 'torsion_hollow_circle',         'scalar',      'diameter', 'thickness' ],
    [ 'torsion_ellipse',               'scalar',      'width',    'height' ],
    [ 'torsion_equilateral_triangle',  'scalar',      'side' ],
    [ 'torsion_rectangle',             'scalar',      'width',         'height' ],
    [ 'torsion_thin_wall_closed',      'scalar',      'enclosed_area', 'segments' ],
    [ 'torsion_thin_wall_open_approx', 'scalar',      'segments' ],
    [ 'shift',                         'moments',     'm', 'area', 'dx', 'dy' ],
    [ 'rotate',                        'moments',     'm', 'angle' ],
    [ 'principal',                     'principal',   'm' ],
    [ 'polygon_plastic',               'plastic',     'vertices' ],
    [ 'polygon',                       'section',     'vertices' ],
    [ 'torsion_constant_fem',          'scalar',      'nodes', 'triangles' ],
    [ 'warping_constant_fem',          'scalar',      'nodes', 'triangles' ],
    [ 'shear_centre_trefftz',          'centre',      'nodes', 'triangles' ],
    [ 'shear_areas_pilkey',            'shear_areas', 'nodes', 'triangles', 'poisson_ratio' ],
    [ 'shear_areas_cowper',            'shear_areas', 'nodes', 'triangles', 'poisson_ratio' ],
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
    return ( 'opaque', 'size_t' )
        if $name =~ / \A (?: vertices | segments | parts | nodes | triangles ) \z /xms;
    return ('uint32') if $name eq 'sides';
    return ($num) x 3 if $name eq 'm';
    return ($num);
}

sub _mesh_buffer {
    my ( $name, $value, $f32 ) = @_;
    my $width  = $name eq 'nodes' ? 2 : 3;
    my $size   = Math::RiceMath::Sections::FFI::ffi()->sizeof('size_t');
    my $format = $name eq 'nodes' ? ( $f32 ? 'f*' : 'd*' ) : ( $size == 8 ? 'Q*' : 'L*' );
    my @flat;
    for my $row ( @{$value} ) {
        Carp::croak("$name must contain arrays of $width values")
            if ref $row ne 'ARRAY' || @{$row} != $width;
        if ( $name eq 'triangles' ) {
            for my $index ( @{$row} ) {
                Math::RiceMath::Sections::Error::InvalidInput->throw(
                    kind      => 1,
                    kind_name => 'invalid_input',
                    field     => 'triangles',
                    position  => 2,
                    status    => 769,
                    reason    => 'a node index must be a nonnegative size_t integer',
                    )
                    if !defined $index
                    || !looks_like_number($index)
                    || $index < 0
                    || $index != $index
                    || $index >= 2**( 8 * $size )
                    || $index != int($index);
            }
        }
        push @flat, @{$row};
    }
    return pack( $format, @flat ) . ( "\0" x 8 );
}

sub _values {
    my ( $spec, $name, $value, $keep ) = @_;
    return map { $value->{$_} } qw(ixx iyy ixy) if $name eq 'm';
    if ( $name eq 'nodes' || $name eq 'triangles' ) {
        push @{$keep}, _mesh_buffer( $name, $value, $spec->{f32} );
        return ( _address( \$keep->[-1] ), scalar @{$value} );
    }
    if ( $name eq 'parts' ) {
        my $num   = $spec->{f32} ? 'float' : 'double';
        my $align = Math::RiceMath::Sections::FFI::ffi()->alignof($num);
        my $format
            = 'L'
            . ( 'x' x ( ( $align - 4 % $align ) % $align ) )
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

# Uncertain numbers: a record { value => ..., std_dev => ... } in place of a number.
# The plain call does not change. A record is looked for only in a function that has an
# uncertain form, and only when an argument is a reference.
my %TORSION_UNCERTAIN = map { $_ => 1 }
    qw(torsion_circle torsion_hollow_circle torsion_ellipse torsion_equilateral_triangle torsion_rectangle);
my %UNCERTAIN_NAMES = (
    shift  => [qw(ixx iyy ixy area dx dy)],
    rotate => [qw(ixx iyy ixy angle)],
);
my @MOMENT_KEYS = qw(ixx iyy ixy);

sub _uncertain_object {
    my ($x) = @_;
    return Scalar::Util::blessed($x) && $x->isa('Math::RiceMath::Uncertain');
}

sub _is_record {
    my ($x) = @_;
    return ref $x eq 'HASH' && exists $x->{value} && exists $x->{std_dev};
}

sub _wants_uncertain {
    my (@in) = @_;
    for my $x (@in) {
        next if !ref $x;
        Carp::croak( 'an Uncertain object of the RiceMath uncertain library is not accepted: '
                . 'its correlations would be lost; pass { value => ..., std_dev => ... } records' )
            if _uncertain_object($x);
        return 1 if _is_record($x);
        if ( ref $x eq 'HASH' ) {
            for my $k (@MOMENT_KEYS) {
                my $v = $x->{$k};
                next if !ref $v;
                Carp::croak(
                          'an Uncertain object of the RiceMath uncertain library is not accepted: '
                        . 'its correlations would be lost' )
                    if _uncertain_object($v);
                return 1 if _is_record($v);
            }
        }
    }
    return 0;
}

sub _measured {
    my ( $name, $x ) = @_;
    if ( _is_record($x) ) {
        my ( $v, $s ) = @{$x}{qw(value std_dev)};
        Carp::croak("$name: value must be a number")
            if !defined $v || !looks_like_number($v);
        Carp::croak("$name: std_dev must be a number")
            if !defined $s || !looks_like_number($s);
        return ( $v, $s );
    }
    Carp::croak("$name must be a number or a { value, std_dev } record")
        if ref $x || !defined $x || !looks_like_number($x);
    return ( $x, 0 );
}

sub _call_uncertain {
    my ( $spec, @in ) = @_;
    my $names = $spec->{unames};
    my ( @v, @s );
    my @flat_in = map { ref $_ eq 'HASH' && !_is_record($_) ? ( @{$_}{@MOMENT_KEYS} ) : $_ } @in;
    Carp::croak( "$spec->{name} needs " . scalar @{$names} . ' measured inputs' )
        if @flat_in != @{$names};
    for my $i ( 0 .. $#flat_in ) {
        my ( $v, $s ) = _measured( $names->[$i], $flat_in[$i] );
        push @v, $v;
        push @s, $s;
    }
    my $f32 = $spec->{f32};
    my $fmt = $f32 ? 'f*' : 'd*';
    my $w   = $f32 ? 4    : 8;
    my ( $n, $m ) = ( scalar @v, scalar @{ $spec->{outs} } );
    my $bv     = pack( $fmt, @v ) . ( "\0" x 8 );
    my $bs     = pack( $fmt, @s ) . ( "\0" x 8 );
    my $ov     = "\0" x ( $w * $m + 8 );
    my $os     = "\0" x ( $w * $m + 8 );
    my $on     = "\0" x ( 4 * $m + 8 );
    my $og     = "\0" x ( $w * $m * $n + 8 );
    my $detail = Math::RiceMath::Sections::FFI::detail_class()->new;
    my $fn     = Math::RiceMath::Sections::FFI::function( $spec->{pname},
        [ ('opaque') x 7, 'record(' . ref($detail) . ')*' ] );
    my $code = $fn->call(
        _address( \$bv ),
        _address( \$bs ),
        undef,
        _address( \$ov ),
        _address( \$os ),
        _address( \$on ),
        _address( \$og ),
        $detail
    );
    _throw( $code, $detail ) if $code != 0;
    my @value = unpack( $fmt, $ov );
    my @sd    = unpack( $fmt, $os );
    my @note  = unpack( 'l*', $on );
    my @grad  = unpack( $fmt, $og );
    my ( @warnings, %unavailable, %out );

    for my $k ( 0 .. $m - 1 ) {
        my $out  = $spec->{outs}[$k];
        my $kind = $note[$k] & 255;
        my $pos  = $note[$k] >> 8;
        my $rec  = {
            value    => $value[$k],
            std_dev  => $sd[$k],
            gradient => [ @grad[ $k * $n .. $k * $n + $n - 1 ] ]
        };
        if ( $kind == 2 ) {
            $rec->{value} = $rec->{std_dev} = undef;
            $unavailable{$out} = 'no correct std_dev: a formula seam is a jump here';
        }
        elsif ( $kind == 1 ) {
            my $input = $pos ? $names->[ $pos - 1 ] : 'an input';
            push @warnings,
                "near_limit: $input is within 2 standard deviations of its limit or of a formula seam ($out)";
        }
        $out{$out} = $rec;
    }
    Carp::carp($_) for @warnings;
    if ( $spec->{shape} eq 'scalar' ) {
        my $r = $out{ $spec->{outs}[0] };
        return { %{$r}, warnings => \@warnings, unavailable => \%unavailable };
    }
    return { %out, warnings => \@warnings, unavailable => \%unavailable };
}

sub _call {
    my ( $spec, @in ) = @_;
    return _call_uncertain( $spec, @in ) if $spec->{unames} && _wants_uncertain(@in);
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
    return [ $out->x, $out->y ]                     if $spec->{shape} eq 'centre';
    return { map { ( $_ => $out->$_ ) } @{$fields} };
}

for my $row (@TABLE) {
    my ( $name, $shape, @args ) = @{$row};
    for my $f32 ( 0, 1 ) {
        my $pub = $name . ( $f32 ? '_f32' : q{} );
        my %spec;
        my %native = (
            torsion_constant_fem => 'fem_torsion_constant',
            warping_constant_fem => 'fem_warping_constant',
            shear_centre_trefftz => 'fem_shear_centre',
            shear_areas_pilkey   => 'fem_shear_areas_pilkey',
            shear_areas_cowper   => 'fem_shear_areas_cowper',
        );
        my $cname = 'rm_sections_' . ( $native{$name} // $name ) . ( $f32 ? '_f32' : q{} );
        @spec{qw(name cname shape args f32)} = ( $pub, $cname, $shape, \@args, $f32 );
        if ( $TORSION_UNCERTAIN{$name} ) {
            @spec{qw(unames outs pname)} = ( \@args, ['j'], $cname . '_propagate' );
        }
        elsif ( $UNCERTAIN_NAMES{$name} ) {
            my $stem = $f32 ? $name . '_f32' : $name;
            @spec{qw(unames outs pname)}
                = ( $UNCERTAIN_NAMES{$name}, \@MOMENT_KEYS, "rm_sections_${stem}_propagate" );
        }
        no strict 'refs';    ## no critic (ProhibitNoStrict) -- subs are made from one table
        *{$pub} = sub { return _call( \%spec, @_ ) };
        push @EXPORT_OK, $pub;
    }
}
1;
__END__

=encoding utf8

=head1 NAME

Math::RiceMath::Sections - Area, centroid, second moments, section moduli and torsion constants of plane cross sections

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Sections qw(hollow_circle torsion_rectangle principal);

    my $pipe = hollow_circle( 100, 5 );
    printf "pipe: area=%.6f ixx=%.6f\n", @{$pipe}{qw(area ixx)};
    printf "torsion rectangle: j=%.6f\n", torsion_rectangle( 4, 6 );
    my $axes = principal( { ixx => 4, iyy => 1, ixy => 0.5 } );
    printf "principal: i1=%.6f i2=%.6f theta=%.6f\n", @{$axes}{qw(i1 i2 theta)};

=head1 DESCRIPTION

This module calculates the geometric properties of flat cross sections.
It gives the area, the centroid, the second moments, the section moduli and the torsion constants.
It has functions for standard shapes, for any polygon and for built-up composite sections.
It also moves and turns second moments, and finds the principal axes.

The module does not do the math itself.
It calls the verified Rust core through the C<ricemath-sections-capi> C shared library.
It uses L<FFI::Platypus> for the calls.
Prebuilt binaries are at L<https://github.com/ricemath/ricemath-sections/releases>.
You can also set C<RICEMATH_SECTIONS_LIB> to the full path of the library file.

Each function has an C<_f32> twin that uses C<float>.
The library has no units.
Use one length unit for all inputs.

=head1 INSTALLATION

Install the prebuilt C<ricemath-sections-capi> shared library from L<https://github.com/ricemath/ricemath-sections/releases>.
Then set C<RICEMATH_SECTIONS_LIB> to its full path, or put it in a system library folder.
Then install the module:

    cpanm Math::RiceMath::Sections

The module needs Perl 5.20 or later and L<FFI::Platypus> 2.00 or later.
If the module finds no library file, it throws C<Math::RiceMath::Sections::Error::LibraryNotFound>.

=head1 EXPORTS

The module exports nothing by default.
Every function is in C<@EXPORT_OK>.
Name the functions that you want in the C<use> line:

    use Math::RiceMath::Sections qw(rectangle polygon);

You can also call a function by its full name, for example C<Math::RiceMath::Sections::rectangle(2, 3)>.

=head1 FUNCTIONS

Each function returns one value and throws an exception object when it fails.
Arguments are positional.
A section is a hash ref with 24 keys.
See L</NUMBER TYPES AND ACCURACY>.

=head2 rectangle

Makes a solid rectangle. Use it for a plank, a bar or a slab.

Call form: C<rectangle($width, $height)>. Single precision: C<rectangle_f32>.

Inputs:

=over 4

=item C<width> of C<rectangle>

number; It must be a finite number greater than 0.

=item C<height> of C<rectangle>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: width, height). The error class is listed under L</ERRORS>.

Example:

    my $result = rectangle($width, $height);

=head2 rectangle_f32

Single precision twin of C<rectangle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<rectangle_f32($width, $height)>. Inputs, results and errors are the same as for C<rectangle>.

=head2 circle

Makes a solid round bar. Use it for a rod or a shaft.

Call form: C<circle($diameter)>. Single precision: C<circle_f32>.

Inputs:

=over 4

=item C<diameter> of C<circle>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: diameter). The error class is listed under L</ERRORS>.

Example:

    my $result = circle($diameter);

=head2 circle_f32

Single precision twin of C<circle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<circle_f32($diameter)>. Inputs, results and errors are the same as for C<circle>.

=head2 hollow_circle

Makes a round pipe. Use it when you know the outer diameter and the wall.

Call form: C<hollow_circle($diameter, $thickness)>. Single precision: C<hollow_circle_f32>.

Inputs:

=over 4

=item C<diameter> of C<hollow_circle>

number;

=item C<thickness> of C<hollow_circle>

number;

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: diameter, thickness). Also fails when C<thickness> is not less than half of C<diameter>. The error class is listed under L</ERRORS>.

Example:

    my $result = hollow_circle($diameter, $thickness);

=head2 hollow_circle_f32

Single precision twin of C<hollow_circle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<hollow_circle_f32($diameter, $thickness)>. Inputs, results and errors are the same as for C<hollow_circle>.

=head2 hollow_rectangle

Makes a rectangular tube with sharp corners. Use it for a box beam.

Call form: C<hollow_rectangle($width, $height, $thickness)>. Single precision: C<hollow_rectangle_f32>.

Inputs:

=over 4

=item C<width> of C<hollow_rectangle>

number;

=item C<height> of C<hollow_rectangle>

number;

=item C<thickness> of C<hollow_rectangle>

number;

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. The error class is listed under L</ERRORS>.

Example:

    my $result = hollow_rectangle($width, $height, $thickness);

=head2 hollow_rectangle_f32

Single precision twin of C<hollow_rectangle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<hollow_rectangle_f32($width, $height, $thickness)>. Inputs, results and errors are the same as for C<hollow_rectangle>.

=head2 ellipse

Makes a solid oval. Use it for an oval bar.

Call form: C<ellipse($width, $height)>. Single precision: C<ellipse_f32>.

Inputs:

=over 4

=item C<width> of C<ellipse>

number; It must be a finite number greater than 0.

=item C<height> of C<ellipse>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: width, height). The error class is listed under L</ERRORS>.

Example:

    my $result = ellipse($width, $height);

=head2 ellipse_f32

Single precision twin of C<ellipse>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<ellipse_f32($width, $height)>. Inputs, results and errors are the same as for C<ellipse>.

=head2 hollow_ellipse

Makes an oval tube. Use it when you know the outer and the inner oval sizes.

Call form: C<hollow_ellipse($width, $height, $inner_width, $inner_height)>. Single precision: C<hollow_ellipse_f32>.

Inputs:

=over 4

=item C<width> of C<hollow_ellipse>

number; It must be a finite number greater than 0.

=item C<height> of C<hollow_ellipse>

number; It must be a finite number greater than 0.

=item C<inner_width> of C<hollow_ellipse>

number; It must be a finite number greater than 0.

=item C<inner_height> of C<hollow_ellipse>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. The error class is listed under L</ERRORS>.

Example:

    my $result = hollow_ellipse($width, $height, $inner_width, $inner_height);

=head2 hollow_ellipse_f32

Single precision twin of C<hollow_ellipse>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<hollow_ellipse_f32($width, $height, $inner_width, $inner_height)>. Inputs, results and errors are the same as for C<hollow_ellipse>.

=head2 triangle

Makes a triangle. Use it for a gusset or a wedge.

Call form: C<triangle($base, $height, $apex_offset)>. Single precision: C<triangle_f32>.

Inputs:

=over 4

=item C<base> of C<triangle>

number; It must be a finite number greater than 0.

=item C<height> of C<triangle>

number; It must be a finite number greater than 0.

=item C<apex_offset> of C<triangle>

number; any finite number.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: base, height). Also fails when C<apex_offset> is NaN or infinite. The error class is listed under L</ERRORS>.

Example:

    my $result = triangle($base, $height, $apex_offset);

=head2 triangle_f32

Single precision twin of C<triangle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<triangle_f32($base, $height, $apex_offset)>. Inputs, results and errors are the same as for C<triangle>.

=head2 trapezoid

Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

Call form: C<trapezoid($bottom_width, $top_width, $height)>. Single precision: C<trapezoid_f32>.

Inputs:

=over 4

=item C<bottom_width> of C<trapezoid>

number; It must be a finite number greater than 0.

=item C<top_width> of C<trapezoid>

number; It must be a finite number greater than 0.

=item C<height> of C<trapezoid>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: bottom_width, top_width, height). The error class is listed under L</ERRORS>.

Example:

    my $result = trapezoid($bottom_width, $top_width, $height);

=head2 trapezoid_f32

Single precision twin of C<trapezoid>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<trapezoid_f32($bottom_width, $top_width, $height)>. Inputs, results and errors are the same as for C<trapezoid>.

=head2 regular_polygon

Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

Call form: C<regular_polygon($sides, $circumradius)>. Single precision: C<regular_polygon_f32>.

Inputs:

=over 4

=item C<sides> of C<regular_polygon>

integer, 3 or more

=item C<circumradius> of C<regular_polygon>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: sides, circumradius). Also fails when C<sides> is less than 3. The error class is listed under L</ERRORS>.

Example:

    my $result = regular_polygon($sides, $circumradius);

=head2 regular_polygon_f32

Single precision twin of C<regular_polygon>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<regular_polygon_f32($sides, $circumradius)>. Inputs, results and errors are the same as for C<regular_polygon>.

=head2 circular_sector

Makes a pie slice of a disc. Use it for a wedge of a round part.

Call form: C<circular_sector($radius, $half_angle)>. Single precision: C<circular_sector_f32>.

Inputs:

=over 4

=item C<radius> of C<circular_sector>

number; It must be a finite number greater than 0.

=item C<half_angle> of C<circular_sector>

number; greater than 0 and not more than pi.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: radius, half_angle). Also fails when C<half_angle> is not greater than 0 or is greater than pi. The error class is listed under L</ERRORS>.

Example:

    my $result = circular_sector($radius, $half_angle);

=head2 circular_sector_f32

Single precision twin of C<circular_sector>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<circular_sector_f32($radius, $half_angle)>. Inputs, results and errors are the same as for C<circular_sector>.

=head2 circular_segment

Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

Call form: C<circular_segment($radius, $half_angle)>. Single precision: C<circular_segment_f32>.

Inputs:

=over 4

=item C<radius> of C<circular_segment>

number; It must be a finite number greater than 0.

=item C<half_angle> of C<circular_segment>

number; greater than 0 and not more than pi.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: radius, half_angle). Also fails when C<half_angle> is not greater than 0 or is greater than pi. The error class is listed under L</ERRORS>.

Example:

    my $result = circular_segment($radius, $half_angle);

=head2 circular_segment_f32

Single precision twin of C<circular_segment>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<circular_segment_f32($radius, $half_angle)>. Inputs, results and errors are the same as for C<circular_segment>.

=head2 semicircle

Makes a half disc. Use it for half of a round bar.

Call form: C<semicircle($diameter)>. Single precision: C<semicircle_f32>.

Inputs:

=over 4

=item C<diameter> of C<semicircle>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: diameter). The error class is listed under L</ERRORS>.

Example:

    my $result = semicircle($diameter);

=head2 semicircle_f32

Single precision twin of C<semicircle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<semicircle_f32($diameter)>. Inputs, results and errors are the same as for C<semicircle>.

=head2 i_shape

Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

Call form: C<i_shape($depth, $top_width, $top_thickness, $bottom_width, $bottom_thickness, $web_thickness)>. Single precision: C<i_shape_f32>.

Inputs:

=over 4

=item C<depth> of C<i_shape>

number;

=item C<top_width> of C<i_shape>

number;

=item C<top_thickness> of C<i_shape>

number;

=item C<bottom_width> of C<i_shape>

number;

=item C<bottom_thickness> of C<i_shape>

number;

=item C<web_thickness> of C<i_shape>

number;

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than C<depth>, or when C<web_thickness> is not less than a flange width. The error class is listed under L</ERRORS>.

Example:

    my $result = i_shape($depth, $top_width, $top_thickness, $bottom_width, $bottom_thickness, $web_thickness);

=head2 i_shape_f32

Single precision twin of C<i_shape>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<i_shape_f32($depth, $top_width, $top_thickness, $bottom_width, $bottom_thickness, $web_thickness)>. Inputs, results and errors are the same as for C<i_shape>.

=head2 i_shape_symmetric

Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

Call form: C<i_shape_symmetric($depth, $flange_width, $flange_thickness, $web_thickness)>. Single precision: C<i_shape_symmetric_f32>.

Inputs:

=over 4

=item C<depth> of C<i_shape_symmetric>

number; It must be a finite number greater than 0.

=item C<flange_width> of C<i_shape_symmetric>

number; It must be a finite number greater than 0.

=item C<flange_thickness> of C<i_shape_symmetric>

number; It must be a finite number greater than 0.

=item C<web_thickness> of C<i_shape_symmetric>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when C<flange_thickness> is not less than half of C<depth>, or when C<web_thickness> is not less than C<flange_width>. The error class is listed under L</ERRORS>.

Example:

    my $result = i_shape_symmetric($depth, $flange_width, $flange_thickness, $web_thickness);

=head2 i_shape_symmetric_f32

Single precision twin of C<i_shape_symmetric>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<i_shape_symmetric_f32($depth, $flange_width, $flange_thickness, $web_thickness)>. Inputs, results and errors are the same as for C<i_shape_symmetric>.

=head2 i_shape_symmetric_filleted

Makes an I beam with two equal flanges and four circular root fillets where the web meets each flange. Use it for a rolled I beam with root radii. The fillets do not change the bounding box.

Call form: C<i_shape_symmetric_filleted($depth, $flange_width, $flange_thickness, $web_thickness, $root_radius)>. Single precision: C<i_shape_symmetric_filleted_f32>.

Inputs:

=over 4

=item C<depth> of C<i_shape_symmetric_filleted>

number; It must be a finite number greater than 0.

=item C<flange_width> of C<i_shape_symmetric_filleted>

number; It must be a finite number greater than 0.

=item C<flange_thickness> of C<i_shape_symmetric_filleted>

number; It must be a finite number greater than 0.

=item C<web_thickness> of C<i_shape_symmetric_filleted>

number; It must be a finite number greater than 0.

=item C<root_radius> of C<i_shape_symmetric_filleted>

number; It must be a finite number greater than 0 and less than half of the web height and less than half of the gap between the flange and the web.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not valid as listed above (C<InvalidInput>). The symmetric I beam checks run first, then the root radius checks. The error class is listed under L</ERRORS>.

Example:

    my $result = i_shape_symmetric_filleted($depth, $flange_width, $flange_thickness, $web_thickness, $root_radius);

=head2 i_shape_symmetric_filleted_f32

Single precision twin of C<i_shape_symmetric_filleted>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<i_shape_symmetric_filleted_f32($depth, $flange_width, $flange_thickness, $web_thickness, $root_radius)>. Inputs, results and errors are the same as for C<i_shape_symmetric_filleted>.

=head2 hollow_rectangle_rounded

Makes a hollow rectangle with rounded outer corners. Use it for a rounded box tube.

Call form: C<hollow_rectangle_rounded($width, $height, $thickness, $outer_radius)>. Single precision: C<hollow_rectangle_rounded_f32>.

Inputs:

=over 4

=item C<width> of C<hollow_rectangle_rounded>

number; It must be a finite number greater than 0.

=item C<height> of C<hollow_rectangle_rounded>

number; It must be a finite number greater than 0.

=item C<thickness> of C<hollow_rectangle_rounded>

number; It must be a finite number greater than 0.

=item C<outer_radius> of C<hollow_rectangle_rounded>

number; It must be a finite number greater than the wall thickness and less than half of C<width> and half of C<height>.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not valid as listed above (C<InvalidInput>). The error class is listed under L</ERRORS>.

Example:

    my $result = hollow_rectangle_rounded($width, $height, $thickness, $outer_radius);

=head2 hollow_rectangle_rounded_f32

Single precision twin of C<hollow_rectangle_rounded>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<hollow_rectangle_rounded_f32($width, $height, $thickness, $outer_radius)>. Inputs, results and errors are the same as for C<hollow_rectangle_rounded>.

=head2 channel

Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

Call form: C<channel($depth, $flange_width, $flange_thickness, $web_thickness)>. Single precision: C<channel_f32>.

Inputs:

=over 4

=item C<depth> of C<channel>

number; It must be a finite number greater than 0.

=item C<flange_width> of C<channel>

number; It must be a finite number greater than 0.

=item C<flange_thickness> of C<channel>

number; It must be a finite number greater than 0.

=item C<web_thickness> of C<channel>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when C<flange_thickness> is not less than half of C<depth>, or when C<web_thickness> is not less than C<flange_width>. The error class is listed under L</ERRORS>.

Example:

    my $result = channel($depth, $flange_width, $flange_thickness, $web_thickness);

=head2 channel_f32

Single precision twin of C<channel>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<channel_f32($depth, $flange_width, $flange_thickness, $web_thickness)>. Inputs, results and errors are the same as for C<channel>.

=head2 tee

Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

Call form: C<tee($depth, $flange_width, $flange_thickness, $web_thickness)>. Single precision: C<tee_f32>.

Inputs:

=over 4

=item C<depth> of C<tee>

number; It must be a finite number greater than 0.

=item C<flange_width> of C<tee>

number; It must be a finite number greater than 0.

=item C<flange_thickness> of C<tee>

number; It must be a finite number greater than 0.

=item C<web_thickness> of C<tee>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when C<flange_thickness> is not less than C<depth>, or when C<web_thickness> is not less than C<flange_width>. The error class is listed under L</ERRORS>.

Example:

    my $result = tee($depth, $flange_width, $flange_thickness, $web_thickness);

=head2 tee_f32

Single precision twin of C<tee>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<tee_f32($depth, $flange_width, $flange_thickness, $web_thickness)>. Inputs, results and errors are the same as for C<tee>.

=head2 angle

Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

Call form: C<angle($leg_x, $leg_y, $thickness)>. Single precision: C<angle_f32>.

Inputs:

=over 4

=item C<leg_x> of C<angle>

number; It must be a finite number greater than 0.

=item C<leg_y> of C<angle>

number; It must be a finite number greater than 0.

=item C<thickness> of C<angle>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when C<thickness> is not less than C<leg_x> or C<leg_y>. The error class is listed under L</ERRORS>.

Example:

    my $result = angle($leg_x, $leg_y, $thickness);

=head2 angle_f32

Single precision twin of C<angle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<angle_f32($leg_x, $leg_y, $thickness)>. Inputs, results and errors are the same as for C<angle>.

=head2 angle_equal

Makes an L-shaped angle with two equal legs.

Call form: C<angle_equal($leg, $thickness)>. Single precision: C<angle_equal_f32>.

Inputs:

=over 4

=item C<leg> of C<angle_equal>

number; It must be a finite number greater than 0.

=item C<thickness> of C<angle_equal>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: leg, thickness). Also fails when C<thickness> is not less than C<leg>. The error class is listed under L</ERRORS>.

Example:

    my $result = angle_equal($leg, $thickness);

=head2 angle_equal_f32

Single precision twin of C<angle_equal>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<angle_equal_f32($leg, $thickness)>. Inputs, results and errors are the same as for C<angle_equal>.

=head2 z_shape

Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

Call form: C<z_shape($depth, $flange_width, $flange_thickness, $web_thickness)>. Single precision: C<z_shape_f32>.

Inputs:

=over 4

=item C<depth> of C<z_shape>

number; It must be a finite number greater than 0.

=item C<flange_width> of C<z_shape>

number; It must be a finite number greater than 0.

=item C<flange_thickness> of C<z_shape>

number; It must be a finite number greater than 0.

=item C<web_thickness> of C<z_shape>

number; It must be a finite number greater than 0.

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: An input is not a finite number greater than 0 (C<InvalidInput>; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when C<flange_thickness> is not less than half of C<depth>, or when C<web_thickness> is not less than C<flange_width>. The error class is listed under L</ERRORS>.

Example:

    my $result = z_shape($depth, $flange_width, $flange_thickness, $web_thickness);

=head2 z_shape_f32

Single precision twin of C<z_shape>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<z_shape_f32($depth, $flange_width, $flange_thickness, $web_thickness)>. Inputs, results and errors are the same as for C<z_shape>.

=head2 composite

Starts an empty composite section. Use it before you add the parts of a built-up shape.

Call form: C<composite($parts)>. Single precision: C<composite_f32>.

Inputs:

=over 4

=item C<parts> of C<composite>

array ref of part hash refs (see the composite notes below)

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: none. The function never fails. The error class is listed under L</ERRORS>.

Example:

    my $result = composite($parts);

=head2 composite_f32

Single precision twin of C<composite>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<composite_f32($parts)>. Inputs, results and errors are the same as for C<composite>.

=head2 torsion_circle

Tells you how well a solid round bar resists twisting.

Call form: C<torsion_circle($diameter)>. Single precision: C<torsion_circle_f32>.

Inputs:

=over 4

=item C<diameter> of C<torsion_circle>

number; It must be a finite number greater than 0.

=back

Returns: A number: the torsion constant C<J>.

Errors: C<diameter> is not a finite number greater than 0 (C<InvalidInput>), or the result is out of range (C<OutOfRange>). The error class is listed under L</ERRORS>.

Example:

    my $result = torsion_circle($diameter);

=head2 torsion_circle_f32

Single precision twin of C<torsion_circle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_circle_f32($diameter)>. Inputs, results and errors are the same as for C<torsion_circle>.

=head2 torsion_hollow_circle

Tells you how well a round pipe resists twisting.

Call form: C<torsion_hollow_circle($diameter, $thickness)>. Single precision: C<torsion_hollow_circle_f32>.

Inputs:

=over 4

=item C<diameter> of C<torsion_hollow_circle>

number; It must be a finite number greater than 0.

=item C<thickness> of C<torsion_hollow_circle>

number; It must be a finite number greater than 0.

=back

Returns: A number: the torsion constant C<J>.

Errors: An input is not a finite number greater than 0, or C<thickness> is not less than half of C<diameter> (C<InvalidInput>), or the result is out of range (C<OutOfRange>). The error class is listed under L</ERRORS>.

Example:

    my $result = torsion_hollow_circle($diameter, $thickness);

=head2 torsion_hollow_circle_f32

Single precision twin of C<torsion_hollow_circle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_hollow_circle_f32($diameter, $thickness)>. Inputs, results and errors are the same as for C<torsion_hollow_circle>.

=head2 torsion_ellipse

Tells you how well a solid oval bar resists twisting.

Call form: C<torsion_ellipse($width, $height)>. Single precision: C<torsion_ellipse_f32>.

Inputs:

=over 4

=item C<width> of C<torsion_ellipse>

number; It must be a finite number greater than 0.

=item C<height> of C<torsion_ellipse>

number; It must be a finite number greater than 0.

=back

Returns: A number: the torsion constant C<J>.

Errors: An input is not a finite number greater than 0 (C<InvalidInput>), or the result is out of range (C<OutOfRange>). The error class is listed under L</ERRORS>.

Example:

    my $result = torsion_ellipse($width, $height);

=head2 torsion_ellipse_f32

Single precision twin of C<torsion_ellipse>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_ellipse_f32($width, $height)>. Inputs, results and errors are the same as for C<torsion_ellipse>.

=head2 torsion_equilateral_triangle

Tells you how well a bar with an equal-sided triangle section resists twisting.

Call form: C<torsion_equilateral_triangle($side)>. Single precision: C<torsion_equilateral_triangle_f32>.

Inputs:

=over 4

=item C<side> of C<torsion_equilateral_triangle>

number; It must be a finite number greater than 0.

=back

Returns: A number: the torsion constant C<J>.

Errors: C<side> is not a finite number greater than 0 (C<InvalidInput>), or the result is out of range (C<OutOfRange>). The error class is listed under L</ERRORS>.

Example:

    my $result = torsion_equilateral_triangle($side);

=head2 torsion_equilateral_triangle_f32

Single precision twin of C<torsion_equilateral_triangle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_equilateral_triangle_f32($side)>. Inputs, results and errors are the same as for C<torsion_equilateral_triangle>.

=head2 torsion_rectangle

Tells you how well a solid rectangular bar resists twisting.

Call form: C<torsion_rectangle($width, $height)>. Single precision: C<torsion_rectangle_f32>.

Inputs:

=over 4

=item C<width> of C<torsion_rectangle>

number; It must be a finite number greater than 0.

=item C<height> of C<torsion_rectangle>

number; It must be a finite number greater than 0.

=back

Returns: A number: the torsion constant C<J>.

Errors: An input is not a finite number greater than 0 (C<InvalidInput>), or the result is out of range (C<OutOfRange>). The error class is listed under L</ERRORS>.

Example:

    my $result = torsion_rectangle($width, $height);

=head2 torsion_rectangle_f32

Single precision twin of C<torsion_rectangle>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_rectangle_f32($width, $height)>. Inputs, results and errors are the same as for C<torsion_rectangle>.

=head2 torsion_thin_wall_closed

Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

Call form: C<torsion_thin_wall_closed($enclosed_area, $segments)>. Single precision: C<torsion_thin_wall_closed_f32>.

Inputs:

=over 4

=item C<enclosed_area> of C<torsion_thin_wall_closed>

number; finite and greater than 0.

=item C<segments> of C<torsion_thin_wall_closed>

array ref of C<[length, thickness]> pairs

=back

Returns: A number: the torsion constant C<J>.

Errors: C<enclosed_area> is not finite and greater than 0, or C<segments> is empty or holds a bad number (C<InvalidInput>), or the result is not finite or is 0 (C<OutOfRange>). The library does not check that the wall is thin or closed.

Example:

    my $result = torsion_thin_wall_closed($enclosed_area, $segments);

=head2 torsion_thin_wall_closed_f32

Single precision twin of C<torsion_thin_wall_closed>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_thin_wall_closed_f32($enclosed_area, $segments)>. Inputs, results and errors are the same as for C<torsion_thin_wall_closed>.

=head2 torsion_thin_wall_open_approx

Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

Call form: C<torsion_thin_wall_open_approx($segments)>. Single precision: C<torsion_thin_wall_open_approx_f32>.

Inputs:

=over 4

=item C<segments> of C<torsion_thin_wall_open_approx>

array ref of C<[length, thickness]> pairs

=back

Returns: A number: the torsion constant C<J>.

Errors: C<segments> is empty or holds a bad number (C<InvalidInput>), or the result is not finite or is 0 (C<OutOfRange>). The library does not check that the strips are thin.

Example:

    my $result = torsion_thin_wall_open_approx($segments);

=head2 torsion_thin_wall_open_approx_f32

Single precision twin of C<torsion_thin_wall_open_approx>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<torsion_thin_wall_open_approx_f32($segments)>. Inputs, results and errors are the same as for C<torsion_thin_wall_open_approx>.

=head2 shift

Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

Call form: C<shift($m, $area, $dx, $dy)>. Single precision: C<shift_f32>.

Inputs:

=over 4

=item C<m> of C<shift>

hash ref with C<ixx>, C<iyy> and C<ixy>

=item C<area> of C<shift>

number;

=item C<dx> of C<shift>

number;

=item C<dy> of C<shift>

number;

=back

Returns: A hash ref with C<ixx>, C<iyy> and C<ixy>.

Errors: It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

Example:

    my $result = shift($m, $area, $dx, $dy);

=head2 shift_f32

Single precision twin of C<shift>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<shift_f32($m, $area, $dx, $dy)>. Inputs, results and errors are the same as for C<shift>.

=head2 rotate

Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

Call form: C<rotate($m, $angle)>. Single precision: C<rotate_f32>.

Inputs:

=over 4

=item C<m> of C<rotate>

hash ref with C<ixx>, C<iyy> and C<ixy>

=item C<angle> of C<rotate>

number; the turn of the axes, in radians, counterclockwise

=back

Returns: A hash ref with C<ixx>, C<iyy> and C<ixy>.

Errors: It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

Example:

    my $result = rotate($m, $angle);

=head2 rotate_f32

Single precision twin of C<rotate>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<rotate_f32($m, $angle)>. Inputs, results and errors are the same as for C<rotate>.

=head2 principal

Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

Call form: C<principal($m)>. Single precision: C<principal_f32>.

Inputs:

=over 4

=item C<m> of C<principal>

hash ref with C<ixx>, C<iyy> and C<ixy>

=back

Returns: A hash ref with C<i1>, C<i2> and C<theta>.

Errors: It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

Example:

    my $result = principal($m);

=head2 principal_f32

Single precision twin of C<principal>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<principal_f32($m)>. Inputs, results and errors are the same as for C<principal>.

=head2 polygon_plastic

Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

Call form: C<polygon_plastic($vertices)>. Single precision: C<polygon_plastic_f32>.

Inputs:

=over 4

=item C<vertices> of C<polygon_plastic>

array ref of C<[x, y]> pairs; at least 3 pairs; each coordinate must be finite

=back

Returns: A hash ref with C<zpx>, C<zpy>, C<x_pna> and C<y_pna>.

Errors: There are fewer than 3 points (C<TooFewVertices>), a coordinate is NaN or infinite (C<InvalidInput>), the area is 0 (C<ZeroArea>), or a result is out of range (C<OutOfRange>). The error class is listed under L</ERRORS>.

Example:

    my $result = polygon_plastic($vertices);

=head2 polygon_plastic_f32

Single precision twin of C<polygon_plastic>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<polygon_plastic_f32($vertices)>. Inputs, results and errors are the same as for C<polygon_plastic>.

=head2 polygon

Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

Call form: C<polygon($vertices)>. Single precision: C<polygon_f32>.

Inputs:

=over 4

=item C<vertices> of C<polygon>

array ref of C<[x, y]> pairs; at least 3 pairs; each coordinate must be finite

=back

Returns: A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).

Errors: There are fewer than 3 points (C<TooFewVertices>), a coordinate is NaN or infinite (C<InvalidInput>), the area is 0 (C<ZeroArea>), or a result is out of range (C<OutOfRange>). The library does not check that the edges cross.

Example:

    my $result = polygon($vertices);

=head2 polygon_f32

Single precision twin of C<polygon>. It rounds its inputs to C<float> and computes in C<float>. Call form: C<polygon_f32($vertices)>. Inputs, results and errors are the same as for C<polygon>.

=head2 Composite parts

For C<regular_polygon>, C<sides> is an unsigned 32-bit integer.
For C<composite>, C<parts> is an array ref of hash refs.
Each part has C<shape> (the C header's shape number), C<params> (up to six dimensions in the shape function's argument order), C<dx>, C<dy>, C<angle> and C<weight>.
Unused parameters are padded with zero.
The part's shape is turned about its origin, moved, then weighted.
Use a negative weight for a hole.

=head2 torsion_constant_fem

Estimates how well a meshed section resists twisting.

Call form: C<torsion_constant_fem($nodes, $triangles)>. Single precision: C<torsion_constant_fem_f32>.

Inputs: nodes is an array ref of finite [x, y] coordinates in one length unit. triangles is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked.

Returns: One number, the torsion constant J, in unit^4.

Errors: TooFewVertices for fewer than three nodes; ZeroArea for a flat or repeated-corner triangle; InvalidInput with field nodes for nonfinite coordinates or triangles for bad indices, unused nodes or separate pieces; OutOfRange when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception.

Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

Example (a coarse mesh):

    use strict;
    use warnings;
    use Math::RiceMath::Sections qw(torsion_constant_fem);
    my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
    my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
    my $result = torsion_constant_fem($nodes, $triangles);
    printf "%.6f\n", $result;

Output:

    0.733333

=head2 torsion_constant_fem_f32

Single precision twin of C<torsion_constant_fem>. Inputs, units, results and errors are the same.
It rounds coordinates and Poisson's ratio to C<float> and computes in C<float>.

=head2 warping_constant_fem

Estimates how much a meshed section warps when it twists.

Call form: C<warping_constant_fem($nodes, $triangles)>. Single precision: C<warping_constant_fem_f32>.

Inputs: nodes is an array ref of finite [x, y] coordinates in one length unit. triangles is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked.

Returns: One number, the warping constant Cw about the shear centre, in unit^6.

Errors: TooFewVertices for fewer than three nodes; ZeroArea for a flat or repeated-corner triangle; InvalidInput with field nodes for nonfinite coordinates or triangles for bad indices, unused nodes or separate pieces; OutOfRange when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception.

Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

Example (a coarse mesh):

    use strict;
    use warnings;
    use Math::RiceMath::Sections qw(warping_constant_fem);
    my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
    my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
    my $result = warping_constant_fem($nodes, $triangles);
    printf "%.6f\n", $result;

Output:

    0.004444

=head2 warping_constant_fem_f32

Single precision twin of C<warping_constant_fem>. Inputs, units, results and errors are the same.
It rounds coordinates and Poisson's ratio to C<float> and computes in C<float>.

=head2 shear_centre_trefftz

Finds the point where a sideways load causes no twist.

Call form: C<shear_centre_trefftz($nodes, $triangles)>. Single precision: C<shear_centre_trefftz_f32>.

Inputs: nodes is an array ref of finite [x, y] coordinates in one length unit. triangles is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked.

Returns: An array ref [x, y], the shear centre in the frame and length unit of the input.

Errors: TooFewVertices for fewer than three nodes; ZeroArea for a flat or repeated-corner triangle; InvalidInput with field nodes for nonfinite coordinates or triangles for bad indices, unused nodes or separate pieces; OutOfRange when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception.

Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

Example (a coarse mesh):

    use strict;
    use warnings;
    use Math::RiceMath::Sections qw(shear_centre_trefftz);
    my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
    my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
    my $result = shear_centre_trefftz($nodes, $triangles);
    printf "%.6f %.6f\n", @{$result};

Output:

    1.000000 0.500000

=head2 shear_centre_trefftz_f32

Single precision twin of C<shear_centre_trefftz>. Inputs, units, results and errors are the same.
It rounds coordinates and Poisson's ratio to C<float> and computes in C<float>.

=head2 shear_areas_pilkey

Finds shear areas from strain energy using the Pilkey method.

Call form: C<shear_areas_pilkey($nodes, $triangles, $poisson_ratio)>. Single precision: C<shear_areas_pilkey_f32>.

Inputs: nodes is an array ref of finite [x, y] coordinates in one length unit. triangles is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked. poisson_ratio is unitless, finite, and must satisfy -1 < poisson_ratio <= 0.5.

Returns: A hash ref with asy and asz in unit^2, and the unitless coefficients ky = asy / area and kz = asz / area.

Errors: TooFewVertices for fewer than three nodes; ZeroArea for a flat or repeated-corner triangle; InvalidInput with field nodes for nonfinite coordinates or triangles for bad indices, unused nodes or separate pieces; OutOfRange when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception. An invalid ratio gives InvalidInput with field poisson_ratio.

Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

Example (a coarse mesh):

    use strict;
    use warnings;
    use Math::RiceMath::Sections qw(shear_areas_pilkey);
    my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
    my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
    my $result = shear_areas_pilkey($nodes, $triangles, 0.3);
    printf "%.6f %.6f %.6f %.6f\n", @{$result}{qw(asy asz ky kz)};

Output:

    1.998670 1.708797 0.999335 0.854398

=head2 shear_areas_pilkey_f32

Single precision twin of C<shear_areas_pilkey>. Inputs, units, results and errors are the same.
It rounds coordinates and Poisson's ratio to C<float> and computes in C<float>.

=head2 shear_areas_cowper

Finds shear areas from the mean shear angle using the Cowper method.

Call form: C<shear_areas_cowper($nodes, $triangles, $poisson_ratio)>. Single precision: C<shear_areas_cowper_f32>.

Inputs: nodes is an array ref of finite [x, y] coordinates in one length unit. triangles is an array ref of three zero-based node indices per triangle. Use at least three nodes and two triangles. Every node must be used, and the mesh must be connected. Either triangle orientation is accepted. Triangles must not overlap; this is not checked. poisson_ratio is unitless, finite, and must satisfy -1 < poisson_ratio <= 0.5.

Returns: A hash ref with asy and asz in unit^2, and the unitless coefficients ky = asy / area and kz = asz / area.

Errors: TooFewVertices for fewer than three nodes; ZeroArea for a flat or repeated-corner triangle; InvalidInput with field nodes for nonfinite coordinates or triangles for bad indices, unused nodes or separate pieces; OutOfRange when the solver or result is outside its limits. A malformed pair or triple gives an ordinary Perl exception. An invalid ratio gives InvalidInput with field poisson_ratio.

Linear triangular finite elements. The binding allocates the workspace through the C library. Refine the mesh until the result is stable. Use double precision for thin walls.

Example (a coarse mesh):

    use strict;
    use warnings;
    use Math::RiceMath::Sections qw(shear_areas_cowper);
    my $nodes = [ [ 0, 0 ], [ 2, 0 ], [ 0, 1 ], [ 2, 1 ] ];
    my $triangles = [ [ 0, 1, 3 ], [ 0, 3, 2 ] ];
    my $result = shear_areas_cowper($nodes, $triangles, 0.3);
    printf "%.6f %.6f %.6f %.6f\n", @{$result}{qw(asy asz ky kz)};

Output:

    2.000000 2.000000 1.000000 1.000000

=head2 shear_areas_cowper_f32

Single precision twin of C<shear_areas_cowper>. Inputs, units, results and errors are the same.
It rounds coordinates and Poisson's ratio to C<float> and computes in C<float>.

=head2 channel_filleted

Call form: C<channel_filleted($depth, $flange_width, $flange_thickness, $web_thickness, $root_radius)>.

All dimensions use one length unit. Radius or slope may be zero; slope is dimensionless.
Returns a section hash reference. Area uses unit^2, distances unit, moments unit^4,
moduli unit^3 and angles radians. Positive radius or slope has undef plastic moduli.

Invalid dimensions, roots that do not fit, or overlapping tapered flanges throw
C<InvalidInput>. Results outside the number range throw C<OutOfRange>.

Example:

    my $section = channel_filleted(10, 6, 1, 0.5, 0.25);

=head2 channel_filleted_f32

Single precision twin of C<channel_filleted>. Inputs round to float; results and errors
follow C<channel_filleted>.

=head2 tee_filleted

Call form: C<tee_filleted($depth, $flange_width, $flange_thickness, $web_thickness, $root_radius)>.

All dimensions use one length unit. Radius or slope may be zero; slope is dimensionless.
Returns a section hash reference. Area uses unit^2, distances unit, moments unit^4,
moduli unit^3 and angles radians. Positive radius or slope has undef plastic moduli.

Invalid dimensions, roots that do not fit, or overlapping tapered flanges throw
C<InvalidInput>. Results outside the number range throw C<OutOfRange>.

Example:

    my $section = tee_filleted(10, 6, 1, 0.5, 0.25);

=head2 tee_filleted_f32

Single precision twin of C<tee_filleted>. Inputs round to float; results and errors
follow C<tee_filleted>.

=head2 angle_filleted

Call form: C<angle_filleted($leg_x, $leg_y, $thickness, $root_radius)>.

All dimensions use one length unit. Radius or slope may be zero; slope is dimensionless.
Returns a section hash reference. Area uses unit^2, distances unit, moments unit^4,
moduli unit^3 and angles radians. Positive radius or slope has undef plastic moduli.

Invalid dimensions, roots that do not fit, or overlapping tapered flanges throw
C<InvalidInput>. Results outside the number range throw C<OutOfRange>.

Example:

    my $section = angle_filleted(6, 10, 1, 0.25);

=head2 angle_filleted_f32

Single precision twin of C<angle_filleted>. Inputs round to float; results and errors
follow C<angle_filleted>.

=head2 i_shape_symmetric_tapered

Call form: C<i_shape_symmetric_tapered($depth, $flange_width, $flange_thickness, $web_thickness, $slope)>.

All dimensions use one length unit. Radius or slope may be zero; slope is dimensionless.
Returns a section hash reference. Area uses unit^2, distances unit, moments unit^4,
moduli unit^3 and angles radians. Positive radius or slope has undef plastic moduli.

Invalid dimensions, roots that do not fit, or overlapping tapered flanges throw
C<InvalidInput>. Results outside the number range throw C<OutOfRange>.

Example:

    my $section = i_shape_symmetric_tapered(10, 6, 1, 0.5, 0.1);

=head2 i_shape_symmetric_tapered_f32

Single precision twin of C<i_shape_symmetric_tapered>. Inputs round to float; results and errors
follow C<i_shape_symmetric_tapered>.

=head2 channel_tapered

Call form: C<channel_tapered($depth, $flange_width, $flange_thickness, $web_thickness, $slope)>.

All dimensions use one length unit. Radius or slope may be zero; slope is dimensionless.
Returns a section hash reference. Area uses unit^2, distances unit, moments unit^4,
moduli unit^3 and angles radians. Positive radius or slope has undef plastic moduli.

Invalid dimensions, roots that do not fit, or overlapping tapered flanges throw
C<InvalidInput>. Results outside the number range throw C<OutOfRange>.

Example:

    my $section = channel_tapered(10, 6, 1, 0.5, 0.1);

=head2 channel_tapered_f32

Single precision twin of C<channel_tapered>. Inputs round to float; results and errors
follow C<channel_tapered>.

=head1 ERRORS

A non-zero C status throws an object of a class under C<Math::RiceMath::Sections::Error::>.
Every class inherits from L<Math::RiceMath::Sections::Error>.
Catch an exception with C<eval> and test its class with C<-E<gt>isa>.

=over 4

=item C<Math::RiceMath::Sections::Error::InvalidInput>

A dimension or other input is not valid.
The C<field> method names the input.

=item C<Math::RiceMath::Sections::Error::TooFewVertices>

A polygon has fewer than 3 vertices.

=item C<Math::RiceMath::Sections::Error::ZeroArea>

A polygon has zero area, or a composite has no positive area.

=item C<Math::RiceMath::Sections::Error::OutOfRange>

A result is outside the range of the number type.

=item C<Math::RiceMath::Sections::Error::NullPointer>

The C library got a null pointer.

=item C<Math::RiceMath::Sections::Error::Panic>

The C library caught a panic.

=item C<Math::RiceMath::Sections::Error::UnknownError>

The C library gave an error kind that the module does not know.

=item C<Math::RiceMath::Sections::Error::LibraryNotFound>

The module found no C library file.
Set C<RICEMATH_SECTIONS_LIB>.
This error has C<kind_name> and C<reason> only.

=back

An error object has these methods:

=over 4

=item C<status>

The C status code.
It is C<kind + 256 * (position + 1)> when a position is present.

=item C<kind>, C<kind_name>

The error kind as a number and as a name.

=item C<position>

The zero-based place of the bad argument, or C<undef>.

=item C<field>, C<reason>

The name of the bad input, and the text of the cause.

=item C<expected>, C<found>, C<index>, C<expected_value>, C<found_value>

Details.
Each is C<undef> when the C library gives no value.
A valid 0 is not C<undef>.

=item C<message>

The text of the error.
An object turns into this text when you use it as a string.

=item C<new(%fields)>, C<throw(%fields)>

C<new> makes an object.
C<throw> throws it.

=back

A wrong argument count gives an ordinary Perl exception.

=head1 NUMBER TYPES AND ACCURACY

All numbers are Perl numbers.
A function without a suffix computes in C<double> (64-bit).
A function with the suffix C<_f32> rounds its inputs to C<float> (32-bit), computes in C<float>, and returns Perl numbers.
Use one length unit for all inputs.
Then areas are in unit^2, section moduli in unit^3, and second moments and torsion constants in unit^4.
Angles are in radians.

A section is a hash ref with these 24 keys: C<area>, C<cx>, C<cy>, C<ixx>, C<iyy>, C<ixy>, C<polar>, C<i1>, C<i2>, C<theta>, C<rx>, C<ry>, C<r1>, C<r2>, C<c_left>, C<c_right>, C<c_bottom>, C<c_top>, C<zx_bottom>, C<zx_top>, C<zy_left>, C<zy_right>, C<zpx> and C<zpy>.
C<polar> is C<ixx + iyy>.
It is not the torsion constant.
C<zpx> and C<zpy> are NaN when there is no closed form.
Test them with C<POSIX::isnan>.

A plastic result has C<zpx>, C<zpy>, C<x_pna> and C<y_pna>.
A moments result has C<ixx>, C<iyy> and C<ixy>.
A principal result has C<i1>, C<i2> and C<theta>.
A torsion function returns one number, the torsion constant C<J>.

C<vertices> is an array ref of C<[x, y]> pairs.
The last point joins to the first.
Either direction is accepted.
A polygon needs at least 3 vertices and a nonzero area.
The library does not check that edges cross.
C<segments> is an array ref of C<[length, thickness]> pairs.
C<m> is a hash ref with C<ixx>, C<iyy> and C<ixy>.
C<sides> is an integer of 3 or more.
Half angles are in (0, pi].
A standard shape has its origin at the lower-left corner of its bounding box.
A polygon or a composite keeps your frame.

The tests compare every result field of every function with the Rust core.
The Perl result has the same bits as the Rust result, for C<double> and for C<float>.
The error codes and the detail fields are the same.
The largest difference from the Rust core is 0.

=head1 SEE ALSO

L<Math::RiceMath::Sections::Error>, L<Math::RiceMath::Sections::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-sections/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>

=head1 SUPPORT

Report bugs and ask questions at L<https://github.com/ricemath/ricemath-sections/issues>.
Read this documentation at L<https://metacpan.org/pod/Math::RiceMath::Sections>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice.
This library is licensed under MIT OR Apache-2.0.
See L<https://justanyone.com>.

=cut
