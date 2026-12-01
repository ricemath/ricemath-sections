Implement the WebAssembly gate step with native fixture bits and Node replay.
Read the ABI and wrapper before adding the three test programs.
Verify both deliberate faults, restore sources, and run the full gate.
CodeGraph has no indexed Rust or JavaScript symbols; reading the named files directly. Node and the wasm target are installed.
Both Node commands initially failed because their scripts were absent. Added native fixture emission, declaration checks, replay, and the gate step; now running focused checks.
Types check passes (3 exports, 10 declarations, 71 members). Corrected my mistaken include-path depth to the packet’s ../../tests/fixtures/; rerunning native output and replay.
Fault check: removing principal from Functions makes check-types exit 1 and report principal. Declaration restored.
Fault check: swapping torsion_rectangle arguments only on wasm32 makes replay exit 1 and name torsion_rectangle (16 differing rows). Source restored.
Warm WebAssembly gate step adds 0.415 seconds, including build, types check, native fixture output and Node replay.
Both gate skip branches pass with shell command stubs: missing Node and missing wasm target each print the required SKIPPED line and end GATE GREEN.
Documented the stream format, exact wrapper arguments and measured output. Starting the complete project gate.
Replay rejects missing/wrong/duplicate END, truncated rows, a changed result bit, extra results and a changed NaN payload; all seven trials exit 1 in less than one second each. Native output has 1332 R lines and END 1332.
Complete: nice -n 10 tools/gate.sh exits 0 and ends GATE GREEN; 1332 rows match bits, 17 wrapper checks pass, and types report 3 exports / 10 declarations / 71 members. No fixture, dependency, or permanent ABI/wrapper change was needed.
Commit-message evidence for the launcher: removing principal makes check-types exit 1; wasm-only torsion_rectangle argument exchange makes replay exit 1 with 16 named differences; both edits restored; warm added step measured 0.415 seconds. Git writes are left to the launcher as required.
