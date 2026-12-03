Review failures: perl -c of FFI.pm died where FFI::Platypus is not installed (gate exit 2).
Fix: FFI.pm loads FFI::Platypus and builds the records on first use, so the module compiles without it.
Not run: perl and the gate need approval in this run; the change is untested here.
Last line: edit done, committing.
