use strict;
use warnings;

sub slurp { my $p = shift; open my $f, '<', $p or die $p; local $/ = undef; return scalar <$f>; }
my $src = slurp('lib/Math/RiceMath/Sections.pm');
my ($tbl) = $src =~ /my \@TABLE = \((.*?)\n\);/s;
my @rows;
while ( $tbl =~ /\[([^\]]*)\]/g ) {
    my @f = $1 =~ /'(\w+)'/g;
    push @rows, \@f if @f;
}
my $doc = slurp('../docs/perl.md');

sub esc {
    my $t = shift;
    $t =~ s/</E<lt>/g;
    $t =~ s/>/E<gt>/g;
    $t =~ s/\|/E<verbar>/g;
    $t =~ s/`([^`]*)`/C<$1>/g;
    return $t;
}
my %kind = (
    section   => 'A hash ref with the 24 section fields (see L</NUMBER TYPES AND ACCURACY>).',
    scalar    => 'A number: the torsion constant C<J>.',
    moments   => 'A hash ref with C<ixx>, C<iyy> and C<ixy>.',
    principal => 'A hash ref with C<i1>, C<i2> and C<theta>.',
    plastic   => 'A hash ref with C<zpx>, C<zpy>, C<x_pna> and C<y_pna>.',
);
my %dom = (
    vertices => 'array ref of C<[x, y]> pairs; at least 3 pairs; each coordinate must be finite',
    segments => 'array ref of C<[length, thickness]> pairs',
    m        => 'hash ref with C<ixx>, C<iyy> and C<ixy>',
    sides    => 'integer, 3 or more',
    parts    => 'array ref of part hash refs (see the composite notes below)',
);
my $out = q{};
for my $r (@rows) {
    my ( $n, $shape, @a ) = @{$r};
    my ($sec) = $doc =~ /^### `\Q$n\E`\n(.*?)(?=^##)/ms or die $n;
    my ($plain) = $sec =~ /\*\*In plain words:\*\* (.*?)\n/ or die "plain $n";
    my %lim;
    my %mean;
    while ( $sec =~ /^\s*\| `(\w+)` \| [^|]* \| [^|]* \| ([^|]*) \| ([^|]*) \|/mg ) {
        my ( $k, $m, $v ) = ( $1, $2, $3 );
        s/^\s+|\s+$//g for $m, $v;
        $lim{$k}  = $v;
        $mean{$k} = $m;
    }
    my ($err) = $sec =~ /\*\*Errors:\*\* (.*?)\n/ or die "err $n";
    $err =~ s/ The function throws.*//;
    my $args = join ', ', map { "\$$_" } @a;
    my $call = "$n($args)";
    my $pod  = "=head2 $n\n\n" . esc($plain) . "\n\nCall form: C<$call>. Single precision: C<${n}_f32>.\n\n";
    if (@a) {
        $pod .= "Inputs:\n\n=over 4\n\n";
        for my $x (@a) {
            my $d
                = $dom{$x}
                // esc( 'number; ' . ( $lim{$x} && $lim{$x} ne 'see meaning' ? $lim{$x} : $mean{$x} // q{} ) );
            $pod .= "=item C<$x> of C<$n>\n\n$d\n\n";
        }
        $pod .= "=back\n\n";
    }
    else { $pod .= "Inputs: none.\n\n"; }
    $pod .= "Returns: $kind{$shape}\n\nErrors: " . esc($err)
        . ( $err =~ /does not check/ ? q{} : " The error class is listed under L</ERRORS>." ) . "\n\n";
    $pod .= "Example:\n\n    my \$result = $call;\n\n";
    $out .= $pod;
    $out .= "=head2 ${n}_f32\n\nSingle precision twin of C<$n>. It rounds its inputs to C<float> and computes in C<float>. "
        . "Call form: C<${n}_f32($args)>. Inputs, results and errors are the same as for C<$n>.\n\n";
}
print $out;
