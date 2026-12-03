package Math::RiceMath::Sections::Error;

use 5.020;
use strict;
use warnings;
use Carp ();

use overload
    q{""}    => \&message,
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value);
my @KINDS = qw(InvalidInput TooFewVertices ZeroArea OutOfRange NullPointer Panic
    UnknownError LibraryNotFound);

for my $name (@FIELDS) {
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- accessors are made from one list
    *{$name} = sub { return $_[0]->{$name} };
}
for my $kind (@KINDS) {
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- one class per C error kind
    @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__);
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    return Carp::croak( $class->new(%arg) );
}

sub message {
    my ($self) = @_;
    return join ': ', grep { defined && length } @{$self}{qw(kind_name field reason)};
}

1;

__END__

=head1 NAME

Math::RiceMath::Sections::Error - Exception classes of Math::RiceMath::Sections

=head1 SYNOPSIS

    my $ok = eval { torsion_circle(-1); 1 };
    print $@->kind_name, "\n" if !$ok;

=head1 DESCRIPTION

A function of L<Math::RiceMath::Sections> throws an object of one subclass of this
class when the C library returns a non-zero code. The object stringifies to its
message. The subclasses are C<InvalidInput>, C<TooFewVertices>, C<ZeroArea>,
C<OutOfRange>, C<NullPointer>, C<Panic> and C<UnknownError>. C<LibraryNotFound> is
thrown when the shared library is not found.

=head1 METHODS

=over 4

=item new, throw, message

C<new(%fields)> makes an object. C<throw(%fields)> dies with it. C<message> is the
string form.

=item status, kind, kind_name, field, reason, position

The C code (kind + 256 * (position + 1)), the kind number and its name, the core field
name, the reason text, and the zero-based argument position (undef when none).

=item expected, found, index, expected_value, found_value

The number fields that the C detail marks in its C<set> mask. Others are undef.

=back

=cut
