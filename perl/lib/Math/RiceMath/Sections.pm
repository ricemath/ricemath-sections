package Math::RiceMath::Sections;

use 5.020;
use strict;
use warnings;

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Sections - Geometric properties of plane cross sections

=head1 SYNOPSIS

    use Math::RiceMath::Sections ();

=head1 DESCRIPTION

This distribution provides a Perl binding to the RiceMath Sections C library
using FFI::Platypus. This initial module declares the distribution version;
functions will be added in subsequent releases.

The library computes geometry only. It provides no units, material data,
shape database, or design code checks.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
