package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Cwd        qw(abs_path);
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use Test2::V0;
use Math::RiceMath::Sections ();

my $root = abs_path("$Bin/../..");

sub read_text {
    my ($path) = @_;
    open my $in, '<', $path;
    my $text = do { local $/ = undef; <$in> };
    close $in;
    return $text;
}

# Given the guide, when the example runs, then source and each output line agree.
my $doc = read_text("$root/docs/perl.md");
my ($source) = $doc =~ / ^ ```perl \n (.*?) ^ ``` $ /xmsg;
ok( defined $source, 'guide has a Perl source block' );
is( $source, read_text("$root/perl/examples/example.pl"), 'Perl block equals example.pl' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( undef, $after ) = split /\Q$marker\E/xms, $doc, 2;
my ($expected) = ( $after // q{} ) =~ / \A \n ```text \n (.*?) ^ ``` $ /xms;
ok( defined $expected, 'guide has the marked output block' );
open my $run, '-|', $^X, '-I', "$root/perl/lib", "$root/perl/examples/example.pl";
my @actual = <$run>;
close $run;
my @expected = split /(?<=\n)/xms, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );

for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'example output line ' . ( $i + 1 ) );
}

# Given each example block of the guide, when it runs, then its output equals the text block after it.
my $count = 0;
while ( $doc =~ / ^ ```perl \n (.*?) ^ ``` \n \n ```text \n (.*?) ^ ``` $ /xmsg ) {
    my ( $code, $want ) = ( $1, $2 );
    $count++;
    my ( $fh, $file ) = tempfile( 'example-XXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $code;
    close $fh;
    open my $out, '-|', $^X, '-I', "$root/perl/lib", $file;
    my $got = do { local $/ = undef; <$out> };
    close $out;
    is( $got, $want, "guide example $count output" );
}
cmp_ok( $count, '>=', 30, 'guide has an example for each function' );

# Given the export list, when the guide is read, then every public name appears.
for my $name (@Math::RiceMath::Sections::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/xms, "guide names $name" );
}
done_testing;
1;
