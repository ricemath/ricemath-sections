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

for my $name (@FIELDS) {
    my $code = sub { return $_[0]->{$name} };
    {
        no strict 'refs';    ## no critic (ProhibitNoStrict) -- accessors are made from one list
        *{$name} = $code;
    }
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
    my @part = grep { defined && length } $self->{kind_name}, $self->{field}, $self->{reason};
    return join ': ', @part;
}

## no critic (ProhibitMultiplePackages) -- one small class per C error kind
{
    package Math::RiceMath::Sections::Error::InvalidInput;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::TooFewVertices;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::ZeroArea;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::OutOfRange;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::NullPointer;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::Panic;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::UnknownError;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}
{
    package Math::RiceMath::Sections::Error::LibraryNotFound;
    use parent -norequire, 'Math::RiceMath::Sections::Error';
}

1;

__END__

=head1 NAME

Math::RiceMath::Sections::Error - Exception classes of Math::RiceMath::Sections

=head1 SYNOPSIS

    use Math::RiceMath::Sections qw(torsion_circle);
    my $ok = eval { torsion_circle(-1); 1 };
    print $@->kind_name, "\n" if !$ok;

=head1 DESCRIPTION

A function of L<Math::RiceMath::Sections> throws an object of one subclass of this
class when the C library returns a non-zero code. The object stringifies to its
message. Each subclass names one C error kind: C<InvalidInput>, C<TooFewVertices>,
C<ZeroArea>, C<OutOfRange>, C<NullPointer>, C<Panic> and C<UnknownError>.
C<LibraryNotFound> is thrown when the shared library is not found.

=head1 METHODS

=over 4

=item new, throw

C<new(%fields)> makes an object. C<throw(%fields)> dies with it.

=item status

The code of the C library: kind + 256 * (position + 1).

=item kind, kind_name

The kind number (1 to 7) and its name from the C library.

=item field, reason

The core name of the field and the text of the C detail.

=item position

The zero-based C argument position, or undef when there is none.

=item expected, found, index, expected_value, found_value

The number fields that the C detail marks in its C<set> mask. Others are undef.

=item message

The text that the object gives as a string.

=back

=cut
