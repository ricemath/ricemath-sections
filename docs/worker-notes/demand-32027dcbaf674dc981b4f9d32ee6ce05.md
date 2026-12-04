Implement the four MATLAB slice and buffer wrappers within the named task paths.
Read the plan, C API contract, and existing generator before changing bindings.
Start with shape tests, verify their failure, then regenerate wrappers and run focused checks and the project gate.
Keep generated code reproducible and record validation results here.
The checkout already contains slice adapters and shape tests; reviewing remaining generator diagnostics and running the existing focused tests before making corrections.
Strengthened the skipped-function test to require truly empty output; it exposes the unbound composite export, outside the four named functions. Asked the owner to resolve that scope conflict while building the C library for validation.
Built the MEX gateway and ran test_shapes: 21/22 pass, including Rust bits in both precisions and every slice error case. The sole failure is the exact empty skipped-list criterion because composite is still unbound; the full gate is running.
Recorded the precise four-function versus empty-skipped-list scope conflict in NEEDS_OWNER.json with two options. Generated-file consistency and whitespace checks pass; waiting for the full gate to report its remaining checks.
