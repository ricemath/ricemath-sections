Review finding: perlcritic Modules::RequireEndWithOne failed on perl/t/22-pod.t (line 93).
Fix: add `1;` after `done_testing;`, as perl/t/21-dist.t does.
Checked: perlcritic on 22-pod.t is clean; prove 22-pod.t passes. Full gate.sh needs approval here, so it was not run.
