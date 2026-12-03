package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Replay ();
use Math::RiceMath::Sections ();

# Given the native stream, when replayed, then all public results and errors agree.
my ( $rows, $end ) = Replay::read_records();
my ( @differences, %seen, %counts );
for my $row ( @{$rows} ) {
    my ( $kind, $item, $case ) = @{$row};
    $seen{"$kind:$item"}++;
    $counts{$kind}++;
    my $ok = eval { Replay::replay($row); 1 };
    push @differences, "$kind $item $case: $@" if !$ok;
}
note($_) for @differences[ 0 .. ( $#differences < 9 ? $#differences : 9 ) ];
note( scalar @{$rows} . " replayed lines; f64=$counts{f64}, f32=$counts{f32}; "
        . scalar @differences . 
