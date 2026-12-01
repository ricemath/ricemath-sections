Implement the WebAssembly gate step with native fixture bits and Node replay.
Read the ABI and wrapper before adding the three test programs.
Verify both deliberate faults, restore sources, and run the full gate.
CodeGraph has no indexed Rust or JavaScript symbols; reading the named files directly. Node and the wasm target are installed.
Both Node commands initially failed because their scripts were absent. Added native fixture emission, declaration checks, replay, and the gate step; now running focused checks.
