use strict;
use warnings;

sub slurp { my $p = shift; open my $f, '<', $p or die $p; local $/ = undef; return scalar <$f>; }
my $pm   = 'lib/Math/RiceMath/Sections.pm';
my $text = slurp($pm);
$text =~ s/__END__\n.*\z//s or die 'no __END__';
my $g = '../docs/worker-notes/gen';
open my $out, '>', $pm or die;
print {$out} $text, "__END__\n\n", slurp("$g/head.pod"), slurp("$g/funcs.pod"), slurp("$g/tail.pod");
close $out;
