package main;

use 5.020;
use strict;
use warnings;
use autodie    qw(open close);
use Cwd        qw(abs_path);
use File::Find qw(find);
use FindBin    qw($Bin);
use Test2::V0;

use Math::RiceMath::Sections ();

my $dist = abs_path("$Bin/..");
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = substr $File::Find::name, length($dist) + 1;
            return if $relative =~ /\AMETA\.(?:yml|json)\z/xms;
            return if $relative =~ /\AMYMETA\.[^\/]+\z/xms;
            return if $relative =~ /\AMakefile(?:\.old)?\z/xms;
            return if $relative eq 'pm_to_blib';
            return if $relative =~ m{\Ablib/}xms;
            push @files, substr $File::Find::name, length($dist) + 1;
        },
    },
    $dist
);

open my $manifest, '<', "$dist/MANIFEST";
my @listed = <$manifest>;
close $manifest;
chomp @listed;
s/\s+.*\z//xms for @listed;
@listed = grep { !/\A(?:META\.(?:yml|json)|MYMETA\.[^\/]+)\z/xms } @listed;
is( [ sort @listed ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
}

if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo, '<', "$dist/../Cargo.toml";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo;
    ok( defined $version, 'Cargo.toml declares a version' );
    my $perl_version = Math::RiceMath::Sections->VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'Perl and Cargo versions agree' );
}
ok( Math::RiceMath::Sections->can('VERSION'), 'module loads' );

sub read_text {
    my ($path) = @_;
    open my $in, '<', $path;
    my $text = do { local $/ = undef; <$in> };
    close $in;
    return $text;
}

SKIP: {
    skip 'repository checkout required', 12 if !-e "$dist/../.git";

    # Given the CPAN workflow, when read, then it triggers on tags and dispatch only.
    my $wf          = read_text("$dist/../.github/workflows/cpan.yml");
    my $tag_trigger = qr/tags:\s*\[\s*"v\*",\s*"perl-v\*"\s*\]/xms;
    like( $wf, $tag_trigger,                  'workflow triggers on v* and perl-v* tags' );
    like( $wf, qr/^\s*workflow_dispatch:/xms, 'workflow has workflow_dispatch' );

    # Given the CPAN workflow, when read, then it uploads only from the cpan environment.
    like( $wf, qr/environment:\s*cpan\b/xms, 'publish job uses environment cpan' );
    my ($test_job)    = $wf =~ /^[ ]{2}test:\n(.*?)^[ ]{2}publish:/xms;
    my ($publish_job) = $wf =~ /^[ ]{2}publish:\n(.*)\z/xms;
    ok( defined $test_job && defined $publish_job, 'workflow has test and publish jobs' );
    unlike( $test_job // q{}, qr/cpan-upload/xms, 'test job never uploads' );
    my $upload_command = qr/cpan-upload\s+-u\s+"\$PAUSE_USER"/xms;
    like( $publish_job // q{}, $upload_command, 'publish job runs cpan-upload' );
    my $tag_push = qr/if:\s*github\.event_name\s*==\s*'push'/xms;
    like( $publish_job // q{}, $tag_push,                 'publish job requires a tag push event' );
    like( $publish_job // q{}, qr/refs\/tags\/v/xms,      'publish job requires a v tag' );
    like( $publish_job // q{}, qr/refs\/tags\/perl-v/xms, 'publish job requires a perl-v tag' );

    # Given the CPAN workflow, when read, then it checks MetaCPAN for a duplicate release.
    my $metacpan_release = qr{fastapi\.metacpan\.org/v1/release/Math-RiceMath-Sections-}xms;
    like( $wf, $metacpan_release, 'workflow checks MetaCPAN for duplicates' );

    # Given the CPAN workflow, when read, then it tests the unpacked tarball against the C library.
    like( $wf, qr/export\s+RICEMATH_SECTIONS_LIB=/xms, 'workflow sets RICEMATH_SECTIONS_LIB' );
    like( $wf, qr/tar\s+-xzf/xms,                      'workflow unpacks the tarball' );
    like( $wf, qr/cargo\s+build/xms,                   'workflow builds the C library' );
    like(
        $wf,
        qr/--locked\s+--release\s+-p\s+ricemath-sections-capi/xms,
        'workflow builds the C API package in release mode'
    );
}

done_testing;

1;
