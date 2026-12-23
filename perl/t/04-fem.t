package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Sections ();

my $S     = 'Math::RiceMath::Sections';
my @NAMES = qw(torsion_constant_fem warping_constant_fem shear_centre_trefftz
    shear_areas_pilkey shear_areas_cowper);

# Given the Perl API, when FEM names are requested, then both widths are callable.
for my $suffix ( q{}, '_f32' ) {
    for my $name (@NAMES) {
        ok( $S->can( $name . $suffix ), "exports $name$suffix" );
    }
}
if ( !$S->can('torsion_constant_fem') ) {
    done_testing;
    exit 1;
}

sub rectangle_mesh {
    my ( $w, $h, $nx, $ny ) = @_;
    my ( @nodes, @triangles );
    for my $j ( 0 .. $ny ) {
        push @nodes, map { [ $w * $_ / $nx, $h * $j / $ny ] } 0 .. $nx;
    }
    for my $j ( 0 .. $ny - 1 ) {
        for my $i ( 0 .. $nx - 1 ) {
            my $a = $j * ( $nx + 1 ) + $i;
            my $b = $a + 1;
            my $c = $a + $nx + 1;
            my $d = $c + 1;
            push @triangles, [ $a, $b, $d ], [ $a, $d, $c ];
        }
    }
    return ( \@nodes, \@triangles );
}

sub near {
    my ( $got, $want, $tol, $label ) = @_;
    ok( abs( $got - $want ) <= $tol, $label ) or diag("got $got; expected $want +/- $tol");
    return;
}

sub check_rectangle_torsion {

    # Given the rectangle reference in tests/fem.rs, when meshed, then J agrees to 1%.
    my ( $nodes, $triangles ) = rectangle_mesh( 2, 1, 32, 16 );
    my $exact = Math::RiceMath::Sections::torsion_rectangle( 2, 1 );
    for my $suffix ( q{}, '_f32' ) {
        near(
            $S->can( 'torsion_constant_fem' . $suffix )->( $nodes, $triangles ),
            $exact,
            0.01 * $exact,
            "rectangle J$suffix matches the reference tolerance"
        );
    }
    return;
}

check_rectangle_torsion();

sub check_rectangle_shear {

    # Given the rectangle shear cases in tests/fem.rs, when solved, then coefficients agree to 1%.
    my ( $nodes, $triangles ) = rectangle_mesh( 2, 1, 14, 14 );
    for my $suffix ( q{}, '_f32' ) {
        for my $nu ( -0.5, 0, 0.3, 0.5 ) {
            my $want = 10 * ( 1 + $nu ) / ( 12 + 11 * $nu );
            my $got  = $S->can( 'shear_areas_cowper' . $suffix )->( $nodes, $triangles, $nu );
            near( $got->{$_},  $want,          0.01 * $want, "Cowper$suffix $nu $_" ) for qw(ky kz);
            near( $got->{asy}, 2 * $got->{ky}, 1e-6,         "Cowper$suffix asy units" );
            near( $got->{asz}, 2 * $got->{kz}, 1e-6,         "Cowper$suffix asz units" );
        }
        my $got = $S->can( 'shear_areas_pilkey' . $suffix )->( $nodes, $triangles, 0 );
        near( $got->{$_}, 5 / 6, 0.01 * 5 / 6, "Pilkey$suffix rectangle $_" ) for qw(ky kz);
    }
    return;
}

check_rectangle_shear();

sub check_tube_reference {

    # Given the tube case in tests/fem.rs, when solved, then J, Cw and centre agree.
    my ( @ring, @tris );
    my $around = 96;
    my $pi     = 4 * atan2( 1, 1 );
    for my $r ( 0 .. 6 ) {
        my $radius = 0.6 + 0.4 * $r / 6;
        push @ring, map {
            [ $radius * cos( 2 * $pi * $_ / $around ), $radius * sin( 2 * $pi * $_ / $around ) ]
        } 0 .. $around - 1;
    }
    for my $r ( 0 .. 5 ) {
        for my $k ( 0 .. $around - 1 ) {
            my $a = $r * $around + $k;
            my $b = $r * $around + ( $k + 1 ) % $around;
            push @tris, [ $a, $a + $around, $b + $around ], [ $a, $b + $around, $b ];
        }
    }
    for my $suffix ( q{}, '_f32' ) {
        my $want = $pi / 2 * ( 1 - 0.6**4 );
        near(
            $S->can( 'torsion_constant_fem' . $suffix )->( \@ring, \@tris ),
            $want,
            0.005 * $want,
            "tube J$suffix"
        );
        my $tol    = $suffix ? 1e-5 : 1e-9;
        my $centre = $S->can( 'shear_centre_trefftz' . $suffix )->( \@ring, \@tris );
        near( $_, 0, $tol, "tube centre$suffix" ) for @{$centre};
        my $cw = $S->can( 'warping_constant_fem' . $suffix )->( \@ring, \@tris );
        ok( $cw >= 0 && $cw < 1e-12, "tube Cw$suffix" );
    }
    return;
}

check_tube_reference();

sub check_warping_transform {

    # Given a nonzero warping field, when moved and scaled, then dimensions and orientation hold.
    my ( $nodes, $triangles ) = rectangle_mesh( 2, 1, 4, 4 );
    my @moved    = map { [ 2 * $_->[0] + 50, 2 * $_->[1] - 7 ] } @{$nodes};
    my @reversed = map { [ reverse @{$_} ] } @{$triangles};
    for my $suffix ( q{}, '_f32' ) {
        my $cw   = $S->can( 'warping_constant_fem' . $suffix );
        my $base = $cw->( $nodes, $triangles );
        ok( $base > 0, "rectangle Cw$suffix is nonzero" );
        near(
            $cw->( \@moved, \@reversed ),
            64 * $base,
            ( $suffix ? 1e-4 : 1e-9 ) * 64 * $base,
            "Cw$suffix scales with length^6"
        );
        my $centre = $S->can( 'shear_centre_trefftz' . $suffix )->( \@moved, \@reversed );
        near( $centre->[0], 52, 1e-5, "moved centre$suffix x" );
        near( $centre->[1], -6, 1e-5, "moved centre$suffix y" );
    }
    return;
}

check_warping_transform();

sub check_core_errors {

    # Given bad inputs, when any FEM operation runs, then the core kind and field survive.
    my ( $nodes, $triangles ) = rectangle_mesh( 2, 1, 4, 4 );
    for my $suffix ( q{}, '_f32' ) {
        for my $name (@NAMES) {
            my $fn    = $S->can( $name . $suffix );
            my @extra = $name =~ /shear_areas/xms ? (0.3) : ();
            for my $bad ( [], [ [ 0, 1, 2 ], [ 0, 2, 999 ] ] ) {
                my $error = dies { $fn->( $nodes, $bad, @extra ) };
                isa_ok( $error, "${S}::Error::InvalidInput" );
                is( [ $error->kind, $error->field, $error->position ],
                    [ 1,            'triangles',   2 ],
                    "$name$suffix triangle diagnostics"
                );
            }
            if (@extra) {
                for my $nu ( -1, -2, 0.500_001 ) {
                    my $error = dies { $fn->( $nodes, $triangles, $nu ) };
                    isa_ok( $error, "${S}::Error::InvalidInput" );
                    is( [ $error->kind, $error->field,   $error->position ],
                        [ 1,            'poisson_ratio', 4 ],
                        "$name$suffix ratio diagnostics"
                    );
                }
            }
        }
    }
    for my $suffix ( q{}, '_f32' ) {
        for my $name (@NAMES) {
            my $fn    = $S->can( $name . $suffix );
            my @extra = $name =~ /shear_areas/xms ? (0.3) : ();
            my $few   = dies { $fn->( [ [ 0, 0 ], [ 1, 0 ] ], $triangles, @extra ) };
            isa_ok( $few, "${S}::Error::TooFewVertices" );
            is( $few->found, 2, "$name$suffix node count" );
            my $zero = dies {
                $fn->(
                    [ [ 0, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] ],
                    [ [ 0, 1, 2 ], [ 0, 2, 3 ] ], @extra
                )
            };
            isa_ok( $zero, "${S}::Error::ZeroArea" );
        }
    }
    return;
}

check_core_errors();

sub check_index_validation {

    # Given unsafe index representations, when marshalled, then no unsigned wrapping occurs.
    my ( $nodes, $triangles ) = rectangle_mesh( 2, 1, 4, 4 );
    for my $index ( -1, 0.5, 2**80, 'NaN', 'Inf', 'not-an-index' ) {
        my $error = dies {
            Math::RiceMath::Sections::torsion_constant_fem( $nodes,
                [ [ 0, 1, 2 ], [ 0, 2, $index ] ] );
        };
        isa_ok( $error, "${S}::Error::InvalidInput" );
        is( $error->field, 'triangles', 'invalid index names triangles' );
    }
    my $malformed = dies {
        Math::RiceMath::Sections::torsion_constant_fem( $nodes, [ [ 0, 1 ], [ 0, 2, 3 ] ] );
    };
    like( "$malformed", qr/triangles/xms, 'short triple is refused before C reads it' );
    return;
}

check_index_validation();

sub check_precision_agreement {

    # Given the C test mesh, when converted to f32, then all fields agree with f64.
    my ( $nodes, $triangles ) = rectangle_mesh( 2, 1, 4, 4 );
    for my $name (@NAMES) {
        my @args = ( $nodes, $triangles );
        push @args, 0.3 if $name =~ /shear_areas/xms;
        my $wide   = $S->can($name)->(@args);
        my $narrow = $S->can( $name . '_f32' )->(@args);
        my @wide
            = ref $wide eq 'HASH'  ? @{$wide}{qw(asy asz ky kz)}
            : ref $wide eq 'ARRAY' ? @{$wide}
            :                        ($wide);
        my @narrow
            = ref $narrow eq 'HASH'  ? @{$narrow}{qw(asy asz ky kz)}
            : ref $narrow eq 'ARRAY' ? @{$narrow}
            :                          ($narrow);
        near( $narrow[$_], $wide[$_], 1e-4 * abs( $wide[$_] ), "$name f32 field $_" )
            for 0 .. $#wide;
    }

    return;
}

check_precision_agreement();

done_testing;
1;
