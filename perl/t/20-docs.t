package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Cwd     qw(abs_path);
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Sections ();

skip_all('repository checkout required') if !-e "$Bin/../../.git";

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

# Given the export list, when the guide is read, then every public name appears.
for my $name (@Math::RiceMath::Sections::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/xms, "guide names $name" );
}

# Given each FEM example, when executed, then its displayed output agrees exactly.
my $count          = 0;
my $example_source = qr/ ^ ```perl \n (.*?) ^ ``` $ /xms;
my $example_output = qr/ ^ ```text \n (.*?) ^ ``` $ /xms;
while (
    $doc =~ / <!--[ ]fem-example:[ ](\w+)[ ]--> \n
        $example_source \s* $example_output /xmsg
    )
{
    my ( $name, $code, $want ) = ( $1, $2, $3 );
    open my $example, '-|', $^X, '-I', "$root/perl/lib", '-e', $code;
    my $got = do { local $/ = undef; <$example> };
    close $example;
    is( $?,   0,     "$name example exits successfully" );
    is( $got, $want, "$name example output" );
    $count++;
}
is( $count, 5, 'all five FEM examples run' );
my $formed_count = 0;
while (
    $doc =~ / <!--[ ]formed-example:[ ](\w+)[ ]--> \n
        $example_source \s* $example_output /xmsg
    )
{
    my ( $name, $code, $want ) = ( $1, $2, $3 );
    open my $example, '-|', $^X, '-I', "$root/perl/lib", '-e', $code;
    my $got = do { local $/ = undef; <$example> };
    close $example;
    is( $got, $want, "$name example output" );
    $formed_count++;
}
is( $formed_count, 5, 'all root and taper examples run' );
done_testing;
1;
