Implement the four MATLAB slice and buffer wrappers within the named task paths.
Read the plan, C API contract, and existing generator before changing bindings.
Start with shape tests, verify their failure, then regenerate wrappers and run focused checks and the project gate.
Keep generated code reproducible and record validation results here.
The checkout already contains slice adapters and shape tests; reviewing remaining generator diagnostics and running the existing focused tests before making corrections.
