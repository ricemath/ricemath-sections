I will implement the requested Perl loader and standalone CPAN distribution.
I will preserve the packet scope, public API, and offline dependency limits.
I will first add failing discovery tests, then update metadata and tarball checks.
I will run focused Perl checks and the declared project gate before handoff.
Added smoke criteria first; the baseline fails strict-version checks and lacks platform discovery helpers. The existing loader is in FFI.pm, so it will delegate to Sections.pm.
Implemented lazy ordered discovery, strict versions, metadata, license/readme/changelog, repository skips and standalone gate step. Initial smoke passes; now running lint and the complete Perl replay suite.
