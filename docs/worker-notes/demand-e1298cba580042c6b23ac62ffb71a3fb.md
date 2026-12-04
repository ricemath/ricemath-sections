Implement MATLAB slice and buffer wrappers within the named files and preserve the existing gateway design.
Read the repository plan, provenance, C API contract, and existing generated code before changes.
Write or verify shape tests first, run focused MATLAB checks, then run the configured gate.
Keep generated wrappers consistent with the generator and record any unavailable validation tools.
The four requested wrappers already exist, but --list-skipped still reports composite; add its slice form within the named files to satisfy the empty-list criterion under the packet's narrow-scope extension allowance.
Added failing composite tests before implementation, then generated packed-part adapters and validated slice widths and shape conversions in the gateway; now rebuilding and checking Octave and lint.
