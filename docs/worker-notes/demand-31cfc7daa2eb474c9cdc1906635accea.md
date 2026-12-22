I will verify the two torsion example pages against their public bindings and the examples checker.
The merged pages already contain runnable examples; I will preserve their work and correct only demonstrated gaps.
The owner clarification calls for seven languages and an explicit sentence about missing Excel examples.
I will run the focused checker and the configured gate with local temporary and cache folders.
The binding signatures match the existing examples. I added the required Excel notice within each four-sentence introduction and shortened long descriptions; the full examples checker is running.
Both pages pass structural checks: seven ordered languages, 21 paired run/output blocks, the Excel notice, and descriptions within 25 words. The configured full gate is now running; the checker has not returned yet.
The gate passed its prerequisites, workflow checks, fixture integrity, page checks, and spec checks, and has reached Rust linting. Both documentation pages retain their original program outputs unchanged.
The full checker and gate are still running. No example mismatch or gate failure has appeared; Rust linting completed successfully, and runtime validation continues.
python3 -I tools/check_examples.py exited 0 with zero failures; all 42 blocks on the two torsion pages printed PASS. The gate has passed language lint checks and reached cargo test.
The gate passed cargo tests, 119 doctests, warnings-as-errors documentation, and the microcontroller no_std build. Only the two requested pages and the mandated worker notes differ from the initial merged head.
Host SIMD tests and forced-scalar tests passed. The gate is now building and testing the aarch64 target; the full examples checker remains green with unchanged recorded outputs.
Cross-target compilation is still in progress with no reported test failure. I am waiting for the required gate result and keeping the change limited to documentation and these required notes.
The emulated aarch64 SIMD tests are slower than host tests; f64 passed and f32 is still running. No new tests were added, and no failure has been reported.
All aarch64 tests passed, including both emulated SIMD arithmetic tests. The gate also passed C smoke/header/example checks and Java binding checks and has reached R package validation.
R and WebAssembly validation passed, including Node fixture replay and documented output checks. Go formatting and lint checks passed; the gate is now running Go race tests and benchmarks.
Go race tests passed. The gate is building Go bindings for its cross-platform target matrix; there are still no reported failures.
Go cross builds and isolated-module tests passed. All 23 Ada tests and 105 Python ctypes tests passed; the Python wheel build completed and its replay checks are next.
Python wheel validation and pyo3 formatting/lint/build checks passed. The gate is now checking Perl syntax, POD documentation, and lint rules.
Perl lint/tests and standalone packaging passed. MATLAB generated-file, style, gateway lint, and Octave tests passed; the gate is now validating Excel and XLL before its final examples check.
All 22 Excel Node tests passed, and the add-in built successfully. The XLL Windows library and cross build passed; XLL static analysis and its Wine harness are running next.
XLL static checks and the Wine harness passed with zero replay differences and zero failures. The checker self-test passed by rejecting intentionally wrong examples; the final full examples check is running.
The gate's final full examples check remains in progress without reported mismatches. The earlier direct run already passed every block, including all 42 torsion examples.
Finished: the configured gate exited 0 with GATE GREEN as its last line, and its examples check reported zero failures. Both pages retain all 42 passing examples, add the required Excel notice, and use shorter descriptions; only these pages and the required worker notes changed.
