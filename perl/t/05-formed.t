package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Sections ();

skip_all('independent reference data needs a repository checkout')
    if !-f "$Bin/../../tests/data/fillets.tsv";

my $count = 0;
for my $file (qw(fillets tapered)) {
    open my $input, '<', "$Bin/../../tests/data/$file.tsv";
    my @lines = <$input>;
    close $input;
    for my $line (@lines) {
        next if $line =~ /\A\#/xms || $line !~ /\S/xms;
        my @f = split /\s+/xms, $line;
        my @p = @f[ 3 .. 7 ];
        my $name;
        if ( $file eq 'fillets' ) {
            $name = $f[1] . '_filleted';
            @p    = @p[ 1, 0, 2, 4 ] if $f[1] eq 'angle';
        }
        else {
            $name = $f[1] eq 'i' ? 'i_shape_symmetric_tapered' : 'channel_tapered';
        }
        $name .= '_f32' if $f[0] eq 'f32';
        my $fn = Math::RiceMath::Sections->can($name);
        ok( $fn, "$name available" );
        my $s       = $fn->(@p);
        my @names   = qw(area cx cy ixx iyy ixy);
        my $epsilon = $f[0] eq 'f32' ? 2**-23 : 2**-52;
        for my $i ( 0 .. 5 ) {
            my $expected = $f[ 8 + $i ];
            my $scale    = $i == 5 ? $s->{ixx} + $s->{iyy} : abs $expected;
            ok( abs( $s->{ $names[$i] } - $expected ) <= 128 * $epsilon * $scale,
                "$name $f[2] $names[$i]" );
        }
        $p[-1] = -1;
        my $valid = eval { $fn->(@p); 1 };
        ok( !$valid && $@, "$name rejects negative root or slope" );
        $count++;
    }
}
is( $count, 70, 'all independent reference rows' );
done_testing;
1;
