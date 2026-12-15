package main;

use 5.020;
use strict;
use warnings;
use autodie    qw(open close);
use Cwd        qw(abs_path);
use File::Find qw(find);
use FindBin    qw($Bin);
use Pod::Checker;
use Test2::V0;

my $dist = abs_path("$Bin/..");
my $lib  = "$dist/lib";
my $main = "$lib/Math/RiceMath/Sections.pm";

sub read_text {
    my ($path) = @_;
    open my $in, '<', $path;
    my $text = do { local $/ = undef; <$in> };
    close $in;
    return $text;
}

# Given every .pm file under lib/, when Pod::Checker runs, then it finds 0 errors and 0 warnings.
my @files;
find( { wanted => sub { push @files, $File::Find::name if /\.pm\z/xms }, no_chdir => 1 }, $lib );
ok( scalar @files, 'found modules under lib/' );
for my $file ( sort @files ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull;
    $checker->parse_from_file( $file, $null );
    close $null;
    is( $checker->num_errors,   0, "$file: 0 POD errors" );
    is( $checker->num_warnings, 0, "$file: 0 POD warnings" );
}

# Given the main module, when the heads are read, then all 13 sections are present in order.
my $text     = read_text($main);
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @heads = $text =~ /^=head1 [ ] (.+?) \s* $/xmsg;
is( \@heads, \@required, 'the 13 required =head1 sections are in order' );
like( $text, qr{https://justanyone[.]com}xms, 'the license section links justanyone.com' );

# Given the export list, when the POD is read, then every function has a non-empty =head2 entry.
require Math::RiceMath::Sections;
my @exports = @Math::RiceMath::Sections::EXPORT_OK;
ok( scalar @exports, 'EXPORT_OK is not empty' );
my %body;
while ( $text =~ /^=head2 [ ] (\S+) \s* \n (.*?) (?= ^=head | ^=cut | \z)/xmsg ) {
    $body{$1} = $2;
}
for my $name ( sort @exports ) {
    ok( defined $body{$name} && $body{$name} =~ /\S/xms, "=head2 $name has documentation" );
}

# Given the SYNOPSIS code block, when it runs, then it exits 0 and prints output.
my ($synopsis) = $text =~ /^=head1 [ ] SYNOPSIS \s* \n (.*?) ^=head1/xmsg;
ok( defined $synopsis, 'SYNOPSIS exists' );
my $code = join "\n", map {s/\A [ ]{4}//xmsr} grep {/\A [ ]{4} | \A \s* \z/xms} split /\n/xms,
    $synopsis // q{};
like( $code, qr/\buse \s+ Math::RiceMath::Sections \s+ qw/xms, 'SYNOPSIS imports functions' );
like( $code, qr/\bprintf?\b/xms,                               'SYNOPSIS prints results' );
unlike(
    $code,
    qr/\$(?:Math::RiceMath::Sections::)?VERSION/xms,
    'SYNOPSIS does not just print VERSION'
);

my $have_lib = eval { Math::RiceMath::Sections::library_path(); 1 };
SKIP: {
    skip( 'no native library on this machine', 3 ) if !$have_lib;
    my $tmp = File::Spec->catfile( File::Spec->tmpdir, "ricemath-synopsis-$$.pl" );
    open my $fh, '>', $tmp;
    print {$fh} $code, "\n";
    close $fh;
    open my $run, '-|', $^X, "-I$lib", $tmp;
    my @lines = <$run>;
    my $ok    = close $run;
    unlink $tmp;
    ok( $ok, 'SYNOPSIS exits 0' );
    is( $?, 0, 'SYNOPSIS exit status is 0' );
    ok( scalar( grep {/\S/xms} @lines ), 'SYNOPSIS prints non-empty output' );
}

# Given Changes, when it is read, then it mentions the current version.
my $version = $Math::RiceMath::Sections::VERSION;
$version =~ s/\A v//xms;
ok( -f "$dist/Changes", 'Changes exists' );
like( read_text("$dist/Changes"),
    qr/\bv?\Q$version\E\b/xms, 'Changes mentions the current version' );

done_testing;
1;
